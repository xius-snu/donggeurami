//! Bridge Wars' second button, and the things that go on it (since
//! 2026-11-12; Hajun's `bridgewarsgameevent.txt`: "Utilities (these are
//! items that goes on your 2nd empty ui button ...)"): the fireball and the
//! Bridge Builder, which are aimed, and the three potions, which are drunk.
//! What each does is the rules' (`roundtown_net::bridge_wars`), carried out
//! by this device offline and by the server online (`arena::use_things`);
//! this is the button: what it shows, and what a finger on it does.
//! **In any fight** (since 2026-11-18): the buttons show whatever kit the
//! game being played puts in `arena::Outfit`, work wherever its venue is
//! (`arena::Fighting::venue`), and say what was used (`arena::Used`) for
//! that game to read, Bridge Race's sticks of dynamite as Bridge Wars'
//! own.
//!
//! **What it shows** ([`fill_slot`]): the picture of what is on it, tinted
//! as on its card in the shop (`market::look_of`), how many of it in its
//! corner, and, while a potion's effect lasts, the seconds it still has
//! over the button ("45s"). With none of it left and its effect still
//! lasting, the picture is faint and the time still counts; once that is
//! over the button is empty again (the rules empty it, `Outfits::tick`).
//!
//! **What is aimed** ([`aim`]; "rather than a push button, its a hold &
//! drag / letgo to shoot or cancel, and shows a long narrow rectangular hit
//! range indicator similar to Brock in brawlstars"): press the button and
//! drag, in any direction, and a narrow band lies on the ground from you
//! that way, as far as a fireball flies, or along the first of a builder's
//! bridge and as wide; let go and it is thrown, or sent, that way. Dragged
//! back to where the finger went down ([`AIM_DEAD`]), the band is gone,
//! and letting go there cancels. A quick tap that never dragged uses it
//! the way you face ([`QUICK_TAP`]; mine, as Brawl Stars fires at a tap:
//! a button that did nothing when tapped would seem broken). Up on the
//! screen is north, the camera being fixed over you. Q, on desktop, uses
//! it the way you face.
//!
//! **A tap of what is thrown to come down somewhere comes down on ground**
//! (since 2026-12-15, Hajun: "tap on sentry should land the sentry at
//! ground,never at void. but u can aim it and drag it then landing in void
//! is ok. so the goal is easy first press, deeper second one so tap
//! shouldnt punish by landing sentry in void, but drag should permit",
//! "same for trap", "ye ground slam and dynamite too"; the Graveyard too,
//! mine, being aimed as they are; [`grounded_tap`], [`TAPS_LAND_ON_GROUND`]):
//! the sentry, the trap, the dynamite, the Ground Slam and the Graveyard,
//! by a tap or by its key, go where a tap always threw them if there is
//! land or a bridge there, and otherwise to the nearest spot within their
//! reach that has, or not at all, with nothing spent. Dragged, each goes
//! where it is aimed, into the void too.
//!
//! **What is drunk** ([`drink`]; "push it once and it shows 1.6s timer
//! running to 0 in front of ur character while ur movement is slowed 50%
//! while drinking ... if attacked or press the joystick/other part of the
//! screen before finish, it cancels (pressing the same potion twice
//! doesn't cancel it)"): a press, or Q, begins it (`crate::Drinking` on
//! your body: half your pace, no punch, the hand at the mouth, the sword
//! put away, `gear`), with the time left written in front of you in
//! tenths ([`show_drink`]) and a ring on the ground round you that
//! shrinks to your feet as it runs out ([`show_ring`]); a press anywhere
//! else on the screen, the stick, the jump button, the sword, the world,
//! or any hit that takes health off you, or dying, stops it with nothing
//! drunk; left to run out, the potion is drunk (`arena::Used::Potion`).
//! Every potion is drunk this way (the healing one too, since the file of
//! 2026-11-12; the leap potion since 2026-11-14). **Its own button
//! pressed again does nothing** (since 2026-11-14, Hajun: "pressing the
//! potion button again shouldnt cancel it, only other part of screen like
//! joystick or jump or world"; until then that was what put it down, and
//! nothing else on the screen did): a thumb already on the stick as the
//! drink begins goes on walking you, at half your pace, and it is a
//! finger put down afresh that stops the drink. Whatever that finger
//! lands on has the press as well: the stick walks you, the jump button
//! jumps, the sword swings, another potion is drunk in its place.
//!
//! **While you are unseen**, "Invisible (12s)" is written over your head,
//! counting down ([`show_unseen`]; Hajun: "its also not noticeable when ur
//! effect runs out - so maybe add a 'Invisible (##s)' text above the
//! player while you are invisible"). Someone running fast or leaping
//! leaves sparks behind them (`trail`).
//!
//! All of it is this device's own: nobody else sees the band, the count
//! in front of you, or your hand at your mouth.
//!
//! **What is waited for** (since 2026-12-15, the Black Market's Lifeline,
//! the Life Grip until then and pressed; Hajun: "you teleport to your
//! teammate, after a shrinking timer effect like the potion effect";
//! `Handling::Waited`): a press, or its key, begins the potion's own wait,
//! all of it as a drink is (the same `crate::Drinking`: the 1.6 s counted
//! in front of you, the ring shrinking to your feet, half your pace, no
//! punch, the hand up, which is mine), stopped as a drink is with nothing
//! spent; left to run out, it is used (`arena::Used::Black`), and the game
//! carries you to your teammate. Not begun while there is nobody to be
//! carried to, your teammate dead or out, and put down if they go
//! meanwhile (`black::grip::Reach`; mine).
//!
//! **What is pressed** (since 2026-12-13, the Black Market's RC Bomb, EMP,
//! Knight and Lucky Box, and until 2026-12-15 the Life Grip;
//! `Utility::handling`): a press, or its
//! key, uses it at once (`arena::Used::Black`), putting down a potion at
//! your mouth as something aimed does. The Knight's button, while its
//! Knight lives, shows the seconds it has left, faint (Hajun's sheet:
//! "timer on the ui item icon like potion's timer"), and does nothing
//! (one at a time, mine, `ITEMS.md`).
//! Of the Black Market's that are aimed, the Ground Slam and
//! the Graveyard are thrown as a stick of dynamite is, along its arch to
//! a ring as wide as what they do there, and the Sleep Dart as a fireball
//! is, along a band as wide as it reaches; each in colours of its own out
//! of its block of the file (`black.<thing>.aim_fill`, `aim_outline`).
//! The Giant Potion is drunk as the other potions are.
//!
//! **There are five such buttons** (since 2026-11-13, Hajun's
//! `new4morebuttonlayout.jpg`: "4 more buttons that are hidden by default
//! until either u press the ... toggle button or u buy an item that fills
//! up another slot", and "it fills up the slots according to buy order so
//! u can buy more than 1 item and hold it at once"): the second button,
//! and four more on a ring round it and the others (`hud::utility_slot`),
//! each with one kind of thing on it, in the order the kinds were bought
//! (`Kit::slots`). Each works as the one button did: its own picture and
//! count, a potion's time over its own button, a press or a hold and a
//! drag by what is on it. **A button is there while something is on it,
//! and not otherwise** (since 2026-11-14, Hajun: "i dont think the UI ...
//! button is necessary. just remove it and keep the default as the only
//! option - only showing the button if the slot is filled and not showing
//! empty buttons"). Until then the second button was always there, an
//! empty outline with nothing on it, and three dots over the buttons
//! ([`MoreSlots`], `hud::MoreButton`) showed the four more empty as well
//! and put them away again; the dots are not put up any more
//! (`hud::DOTS`), and what they turned on and off stays off. One thing
//! at a time: while a finger
//! aims, no other button aims or drinks; with a potion at your mouth, a
//! press on its own button does nothing, one on another potion's puts it
//! down and takes that one up, and one on something aimed puts it down
//! and aims. Q is the second button on desktop, and 1 to 5 the five.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use roundtown_net::bridge_wars::black::{dart, graveyard, slam};
use roundtown_net::bridge_wars::{self as rules,
    DRINK_SECS, DYNAMITE_FURTHEST, DYNAMITE_HAND, DYNAMITE_NEAREST, DYNAMITE_RADIUS, DYNAMITE_TAP, FIREBALL_AHEAD, FIREBALL_REACH,
    FIREBALL_RANGE, Lob, SENTRY_RADIUS, SNARE_REACH, lob_track,
};
use roundtown_net::{Handling, Layout, Stack, UTILITY_SLOTS, Use, Utility};

use crate::arena::{ArenaSystems, FightTime, Fighting, Health, InArena, Outfit, ShotAtYou, Used};
use crate::black::grip::Reach;
use crate::bridge;
use crate::hud::{
    self, DialogUp, MoreButton, Pictures, UtilityArrow, UtilityCount, UtilityPicture, UtilitySlot, UtilityTick, UtilityTimer,
    UtilityTimerStand,
};
use crate::island::{Island, Islands, Venue};
use crate::market;
use crate::range;
use crate::ui::{UiChanged, fill, ui};
use crate::{Dead, Drinking, LAND_STEP_UP, PLAYER_RADIUS, Player, ThirdPersonCamera, camera_ahead};

/// How far the finger has to be dragged from where it went down for the
/// button to be aiming, as a share of the short side of the screen: about
/// a third of the button.
const AIM_DEAD: f32 = 4.0;
/// How short a press that never dragged is a tap, in seconds, which uses
/// the thing the way you face.
const QUICK_TAP: f32 = 0.3;
/// How long after using something aimed before the next can be, in
/// seconds: longer than the server takes to say one is gone, so that a
/// second is never asked for with none left.
const AIM_REST: f32 = 0.5;
/// The band a fireball's aim lays on the ground, in metres: as wide as it
/// reaches either side of its way (`FIREBALL_REACH`, since 2026-11-30; the
/// ball and a little until then), from where it sets out to where it
/// bursts: whoever has any of themselves in the band is met.
const FIREBALL_BAND: f32 = 2.0 * FIREBALL_REACH;
/// And a builder's: as wide as its bridge, and this long, which is off the
/// screen whichever way it points.
const BUILDER_BAND: f32 = 2.0 * bridge::HALF_WIDTH;
const BUILDER_BAND_LENGTH: f32 = 30.0;
/// How far the finger has to be dragged from where it went down to throw
/// a stick of dynamite as far as one can be thrown, as a share of the
/// short side of the screen: from [`AIM_DEAD`], where it is thrown as near
/// as one can be, the further the finger the further the throw ("with
/// ability to change the total distance with the magnitude of the
/// hold&drag&letgo"). About a button and a half.
const AIM_FULL: f32 = 22.0;
/// How wide the band a stick of dynamite is aimed with is, in metres:
/// about as wide as the two sticks; and how many stretches its arch is
/// drawn in.
const DYNAMITE_BAND: f32 = 0.6;
const DYNAMITE_BAND_PIECES: usize = 24;
/// The cross in the middle of the ring where a stick will come down: how
/// far each of its two strokes reaches from its middle, and how thick
/// they are, either side of their own middles, in metres. About a metre
/// across, a fiftieth of the screen's height under the camera over you
/// for each stroke's thickness: small, and still to be seen.
const LANDING_CROSS: (f32, f32) = (0.5, 0.085);
/// How far up from the ground you have to be to be in the air, in metres:
/// a builder is sent off from the ground.
const IN_THE_AIR: f32 = 0.3;
/// The time left of a drink, written in front of you: how big, in shares
/// of the short side, as the metres of bridge are written; and how far in
/// front of you, and over your feet, in metres, nearer you than those.
const DRINK_TEXT: f32 = 3.6;
const DRINK_AHEAD: f32 = 1.35;
const DRINK_OVER: f32 = 0.25;
/// How faint the picture on the button is with none of it left, its
/// effect still lasting: this share of its alpha.
const NONE_LEFT: f32 = 0.38;
/// **A shot puts no drink down** (since 2026-12-16; Hajun: "also any item
/// like potion drinking kind of thing should not be canceled by a sentry
/// attack or anchor laser attack"): health a sentry's shot or an anchor's
/// laser's took ([`ShotAtYou`]) stops neither a drink nor the Lifeline's
/// wait; any other blow does, as before. Off, any loss of health stops it,
/// as it did.
const SHOTS_PUT_NOTHING_DOWN: bool = true;
/// How long a shot at you may yet explain a loss of health, and how long a
/// loss no shot has explained yet waits for one before it stops the drink,
/// in seconds: online the server's word of a shot and the health it took
/// may come a frame or two apart, either first ([`drink`]). Mine.
const SHOT_KEPT: f32 = 0.5;
const SHOT_AWAITED: f32 = 0.2;
/// The ring round you while you drink ([`show_ring`]): how far out from
/// your middle it begins, and how near it has shrunk as the drink is
/// done, in metres, a little outside your own width; how far across the
/// one disc it is drawn with is built, which is made bigger and smaller
/// to be the ring; and how solid its outline and its fill are, each in
/// the colour of the potion at your mouth.
const DRINK_RING_FROM: f32 = 2.3;
const DRINK_RING_TO: f32 = 0.55;
const DRINK_RING_BUILT: f32 = 1.2;
const DRINK_RING_OUTLINE: f32 = 0.92;
const DRINK_RING_FILL: f32 = 0.2;
/// "Invisible (12s)", written over your head while you are unseen
/// ([`show_unseen`]): how big, in shares of the short side, a little over
/// the names over other heads; how high over your feet the point it is
/// written over is, in metres; and how far up the screen from that point
/// its foot is, in shares of the short side, clear of your own head and
/// of the ball of a shield round you.
const UNSEEN_TEXT: f32 = 2.8;
const UNSEEN_OVER: f32 = 1.0;
const UNSEEN_UP: f32 = 7.5;

/// The keys that use each button on desktop: Q the second button, as when
/// it was the only one, and 1 to 5 the five.
const SLOT_KEYS: [&[KeyCode]; UTILITY_SLOTS] = [
    &[KeyCode::KeyQ, KeyCode::Digit1],
    &[KeyCode::Digit2],
    &[KeyCode::Digit3],
    &[KeyCode::Digit4],
    &[KeyCode::Digit5],
];

/// One of the buttons was pressed: which (`Kit::slots`), by this finger
/// or the mouse.
#[derive(Message, Clone, Copy)]
struct SlotPressed(usize, PointerId);

/// Whether the four more buttons are shown though nothing is on them:
/// what the three dots turn on and off (`hud::MoreButton`). One with
/// something on it is shown either way.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct MoreSlots(pub(crate) bool);

/// What your hand is doing at the buttons.
#[derive(Resource, Default)]
struct Hand {
    /// The finger holding one down to aim, if one is.
    hold: Option<Hold>,
    /// How long until something aimed can be used again, in seconds.
    rest: f32,
    /// The potion at your mouth, and how much health you had when last
    /// looked at: any less, and you were hit.
    potion: Option<Utility>,
    health: f32,
    /// What shots at you have just taken, as a share of your health, that
    /// a loss of it may be put down to, until when; and how much you have
    /// lost that no shot has explained yet, since when
    /// ([`SHOTS_PUT_NOTHING_DOWN`], [`drink`]).
    shot: f32,
    shot_until: f32,
    owed: f32,
    owed_since: f32,
    /// Every press on a button this frame, which button and by what
    /// ([`buttons`]): a finger put down on the button of the potion at
    /// your mouth is the one press that does not stop the drink
    /// ([`drink`]).
    pressed: Vec<(usize, PointerId)>,
}

/// A finger, or the mouse, holding a button down to aim: which, and what
/// is on the button it holds; where it went down, once that is read, in
/// the window's own pixels; for how long; whether it has ever been
/// dragged out far enough to aim; which way it aims now, as a plank
/// heads, if it is out that far; and how far out it is dragged, from 0
/// where it begins to aim to 1 at its furthest, which is how far a stick
/// of dynamite is thrown.
#[derive(Clone, Copy, Debug)]
struct Hold {
    pointer: PointerId,
    utility: Utility,
    from: Option<Vec2>,
    age: f32,
    out: bool,
    aim: Option<f32>,
    reach: f32,
}

impl Hold {
    fn new(pointer: PointerId, utility: Utility) -> Self {
        Self {
            pointer,
            utility,
            from: None,
            age: 0.0,
            out: false,
            aim: None,
            reach: 0.0,
        }
    }

    /// The finger is `at` now, `dt` seconds on: aiming the way it has been
    /// dragged from where it went down, across a screen whose up is
    /// `ahead` on the ground, once it is `dead` or more from there; and
    /// reaching the further the further it is dragged, to its furthest at
    /// `full` from there.
    fn drag(&mut self, at: Vec2, dt: f32, dead: f32, full: f32, ahead: Vec3) {
        let drag = at - *self.from.get_or_insert(at);
        self.age += dt;
        self.aim = (drag.length() >= dead).then(|| heading_of_drag(drag, ahead));
        self.out |= self.aim.is_some();
        self.reach = ((drag.length() - dead) / (full - dead).max(1.0)).clamp(0.0, 1.0);
    }

    /// What letting go does, with you facing `facing`: the heading to use
    /// the thing along, the way it aimed, or, a quick tap that never
    /// dragged, the way you face; or nothing, cancelled.
    fn let_go(&self, facing: f32) -> Option<f32> {
        self.aim.or((!self.out && self.age <= QUICK_TAP).then_some(facing))
    }

    /// Where what is held goes as it is let go, by someone facing `facing`
    /// whose feet are at `feet` on `island` (`None` while it is not there
    /// to look at), on `venue`: the heading and how far, as it was aimed;
    /// or, a quick tap that never dragged, the way you face, and on ground
    /// if it is thrown to come down somewhere ([`landing`]); or nowhere,
    /// cancelled, or a tap with no ground within reach.
    fn thrown(&self, facing: f32, feet: Vec3, island: Option<&Island>, venue: Venue) -> Option<(f32, f32)> {
        let heading = self.let_go(facing)?;
        landing(self.utility, self.aim.is_none(), heading, self.far(), feet, island, venue)
    }

    /// How far a stick of dynamite let go of now is thrown, in metres:
    /// aimed, from as near as one can be to as far, by how far the finger
    /// is dragged; a quick tap that never dragged, a few metres
    /// ([`DYNAMITE_TAP`]).
    fn far(&self) -> f32 {
        if self.aim.is_some() {
            DYNAMITE_NEAREST + (DYNAMITE_FURTHEST - DYNAMITE_NEAREST) * self.reach
        } else {
            DYNAMITE_TAP
        }
    }
}

/// The heading, as a plank heads (radians from the game's -Z about the
/// upright, a turn to the left the greater), of a finger dragged `drag`
/// across the screen, in pixels, down the screen being the greater y,
/// when the top of the screen is `ahead` on the ground.
fn heading_of_drag(drag: Vec2, ahead: Vec3) -> f32 {
    let right = ahead.cross(Vec3::Y);
    let way = right * drag.x - ahead * drag.y;
    (-way.x).atan2(-way.z)
}

/// The heading a body turned `rotation` faces.
fn heading_of(rotation: Quat) -> f32 {
    let facing = rotation * Vec3::NEG_Z;
    (-facing.x).atan2(-facing.z)
}

/// The band on the ground that shows where what you aim will go, and
/// which of the things that are aimed it is drawn for.
#[derive(Component)]
struct AimBand;
#[derive(Component)]
struct BandFor(Utility);

/// The band a stick of dynamite is aimed with (since 2026-11-13; Hajun:
/// "instead of one straight rectangular hit range indicator its like an
/// long arched curved rectangular, with ability to change the total
/// distance with the magnitude of the hold&drag&letgo"): its three sheets,
/// built again as the throw changes, and the throw they were last built
/// for, how far it comes down, in metres, and which way it goes. **It is
/// the arch the stick will be seen to fly through** ([`lob_arch`]): from
/// your hand, up as high as the stick will go and up the screen with it,
/// and down again to the middle of the ring round where it will land,
/// where a cross marks the spot ([`LandingRing`]; Hajun, later that day:
/// "i want the dynamites hit indicator's curved part to be curved only in
/// the Y axis (up and down) not the sideways axis. its a arch projectile
/// not a boomarang. also i want there to be some indicator of where the
/// dynamite will land, maybe a x in the middle of the circle, and the
/// arched hit indicator rectangular part should be connected to the
/// middle of the circle"). For its first day it lay flat on the ground,
/// bent out to the thrower's right and back whichever way they threw,
/// and stopped at the ring's edge. The ring is mine, as Brawl Stars shows
/// where a thrower's shot lands.
#[derive(Resource)]
struct LobBand {
    sheets: [Handle<Mesh>; 3],
    built_for: (f32, f32),
    /// Whether there is any of it to draw.
    drawn: bool,
}

/// One of the three sheets of the dynamite's band, to put away should
/// there ever be none of it to draw.
#[derive(Component)]
struct LobSheet;

/// The ring at the end of the dynamite's band: where it comes down, as
/// far round that as its blast will reach, and the cross in its middle.
#[derive(Component)]
struct LandingRing;

/// The arch a stick of dynamite thrown to come down `far` from you, along
/// `heading`, will be seen to fly through, in the band's own space, which
/// is turned with the aim: straight ahead is -Z, and the ground the ring
/// lies on is no height at all (`range::HEIGHT` over your feet). From
/// where it leaves the hand to the middle of the ring, in so many
/// stretches: as high as the stick will be over the straight line of its
/// throw, and as far up the screen from that line as the stick is drawn
/// ([`lob_track`]), the top of the screen being to whichever side of the
/// aim north is.
fn lob_arch(far: f32, heading: f32) -> Vec<Vec3> {
    let lob = Lob::thrown(Vec3::ZERO, 0.0, far, 0.0);
    let (from, to) = (lob.from.xz(), lob.to.xz());
    // Up the map (north, -Z in the world), as the band turned with the
    // aim has it.
    let up = Vec2::new(heading.sin(), -heading.cos());
    let hand = (DYNAMITE_HAND - range::HEIGHT).max(0.0);
    let pieces = DYNAMITE_BAND_PIECES;
    (0..=pieces)
        .map(|piece| {
            let share = piece as f32 / pieces as f32;
            let across = lob_track(from, to, lob.apex(), up, share);
            Vec3::new(across.x, hand * (1.0 - share) + lob.rise(share), across.y)
        })
        .collect()
}
/// Its sheets' looks, to recolour as the file changes: the fill, the
/// outline just inside its edge, and the dark rim just outside it.
#[derive(Resource)]
struct BandLook {
    fill: Handle<StandardMaterial>,
    outline: Handle<StandardMaterial>,
    rim: Handle<StandardMaterial>,
    /// The Black Market's aimed three's own fill and outline (since
    /// 2026-12-13, [`black_aim`]), the rim being the rest's.
    black: Vec<(Utility, Handle<StandardMaterial>, Handle<StandardMaterial>)>,
}

/// The colours one of the Black Market's things that are aimed is aimed
/// in, fill and outline, out of its own block of the file (since
/// 2026-12-13): the Ground Slam, the Sleep Dart and the Graveyard.
fn black_aim(utility: Utility) -> Option<(Color, Color)> {
    let black = &ui().black;
    match utility {
        Utility::Slam => Some((black.slam.aim_fill, black.slam.aim_outline)),
        Utility::Dart => Some((black.dart.aim_fill, black.dart.aim_outline)),
        Utility::Graveyard => Some((black.graveyard.aim_fill, black.graveyard.aim_outline)),
        _ => None,
    }
}

/// What a press on a button with `utility` on it, the button numbered
/// `slot`, asks, for what is pressed (since 2026-12-13): the RC Bomb, the
/// EMP, the Knight and a Lucky Box (which button, each box being on one of
/// its own); and for the Lifeline, which is waited for first (since
/// 2026-12-15, [`drink`]; the Life Grip until then, pressed); nothing for
/// anything else.
fn pressed_use(utility: Utility, slot: usize) -> Option<Use> {
    Some(match utility {
        Utility::RcBomb => Use::Rc,
        Utility::Emp => Use::Emp,
        Utility::Knight => Use::Knight,
        Utility::LuckyBox => Use::LuckyBox { slot: u8::try_from(slot).ok()? },
        Utility::Grip => Use::Grip,
        _ => return None,
    })
}

/// Whether `utility` is thrown along an arch to come down somewhere, as a
/// stick of dynamite is: the trap and the sentry, and the Ground Slam and
/// the Graveyard (since 2026-12-13).
fn lobbed(utility: Utility) -> bool {
    matches!(utility, Utility::Dynamite | Utility::Snare | Utility::Sentry | Utility::Slam | Utility::Graveyard)
}

/// Whether a quick tap on the button of something thrown to come down
/// somewhere ([`lobbed`]), or its key, puts it down on ground, never in
/// the void nor in lava ([`grounded_tap`]; since 2026-12-15, Hajun's, of
/// the sentry, the trap, the Ground Slam and the dynamite, and the
/// Graveyard, mine). Off, a tap throws it [`DYNAMITE_TAP`] the way you
/// face wherever that comes down, as until then. A drag is as it was
/// either way.
const TAPS_LAND_ON_GROUND: bool = true;
/// How far round where a tap brings something down there has to be ground
/// too, each way, in metres ([`grounded_tap`]): more than a body's width
/// either side of the middle of a Ground Slam's landing, and slack for
/// where the server has you online, which is where you last said you
/// were, up to a fifteenth of a second ago. Mine.
const TAP_FOOTING: f32 = 0.5;
/// How finely the ground is looked for ([`grounded_tap`]): in metres along
/// a heading, and in turns round you, five degrees, which 10 m out is a
/// little under a metre. Mine.
const TAP_STEP: f32 = 0.25;
const TAP_TURN: f32 = std::f32::consts::PI / 36.0;
/// How far over the feet of whoever throws the ground it comes down on may
/// be, in metres: as a stick of dynamite's ground is found
/// (`dynamite::lobbed`), which leaves out the glass waiting room high over
/// the map, and the roofs of the shops' stands.
const TAP_ABOVE_FEET: f32 = 2.0;

/// Where a quick tap on the button of something thrown to come down
/// somewhere ([`lobbed`]) throws it, by someone whose feet are at `feet`,
/// across the ground, facing `facing`, where `ground` says whether a spot
/// has ground under it to come down on ([`firm_ground`]: land or a bridge,
/// not the void nor lava): the heading and how far, as [`throw`] takes
/// them. Where a tap has always thrown it, [`DYNAMITE_TAP`] the way you
/// face, if that has ground; and if not, the nearest spot that has, as
/// near and as far as one is thrown and no further ([`DYNAMITE_NEAREST`]
/// to [`DYNAMITE_FURTHEST`]), looked for in this order (mine): along the
/// way you face, back toward you first, from where it would have come
/// down to as near as one goes, and on from there as far as one goes;
/// then any other way round you, every five degrees, whatever spot is
/// nearest to where it would have come down, the least turned from the
/// way you face of two as near. Every spot is to have ground
/// [`TAP_FOOTING`] each way round it as well. With none, nothing: it is
/// not thrown, and none of it is spent.
fn grounded_tap(feet: Vec2, facing: f32, ground: impl Fn(Vec2) -> bool) -> Option<(f32, f32)> {
    let spot = |heading: f32, far: f32| feet + Vec2::new(-heading.sin(), -heading.cos()) * far;
    let firm = |at: Vec2| ground(at) && [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().all(|&way| ground(at + way * TAP_FOOTING));
    let missed = spot(facing, DYNAMITE_TAP);
    if firm(missed) {
        return Some((facing, DYNAMITE_TAP));
    }
    // From `from` to `to`, a step at a time, `from` itself left out.
    let steps = |from: f32, to: f32| {
        let count = ((to - from).abs() / TAP_STEP).round() as i32;
        (1..=count).map(move |step| if step == count { to } else { from + (to - from).signum() * TAP_STEP * step as f32 })
    };
    let mut along = steps(DYNAMITE_TAP, DYNAMITE_NEAREST).chain(steps(DYNAMITE_TAP, DYNAMITE_FURTHEST));
    if let Some(far) = along.find(|&far| firm(spot(facing, far))) {
        return Some((facing, far));
    }
    // Any other way round: the turns either way, to half way round.
    let half_round = (std::f32::consts::PI / TAP_TURN).round() as i32;
    let distances: Vec<f32> = std::iter::once(DYNAMITE_NEAREST).chain(steps(DYNAMITE_NEAREST, DYNAMITE_FURTHEST)).collect();
    let mut spots: Vec<(f32, i32, f32, f32)> = (1 - half_round..=half_round)
        .filter(|&turn| turn != 0)
        .flat_map(|turn| {
            let heading = facing + turn as f32 * TAP_TURN;
            distances.iter().map(move |&far| (heading, turn, far))
        })
        .map(|(heading, turn, far)| (spot(heading, far).distance_squared(missed), turn.abs(), heading, far))
        .collect();
    spots.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    spots.into_iter().find(|&(_, _, heading, far)| firm(spot(heading, far))).map(|(_, _, heading, far)| (heading, far))
}

/// Whether ground found at `at`, across the ground, `floor` high (or none,
/// the void), is ground for a tap to put something down on
/// ([`grounded_tap`]): any but the floor of the pool of lava of the map
/// `layout` is, under its top (since 2026-12-14, the volcano's: whatever
/// comes down there is gone, `rules::lava_under`).
fn firm_ground(floor: Option<f32>, layout: Option<&Layout>, at: Vec2) -> bool {
    let Some(floor) = floor else {
        return false;
    };
    let molten = layout.and_then(|layout| layout.lava.as_ref().filter(|_| roundtown_net::bridge_wars::lava_under(layout, at).is_some()));
    !molten.is_some_and(|lava| floor < lava.top)
}

/// The map of `venue`, if it is one of Bridge Wars': where its lava is.
fn layout_of(venue: Venue) -> Option<&'static Layout> {
    match venue {
        Venue::Arena(map) => Some(map.layout()),
        _ => None,
    }
}

/// Where what is aimed goes as it is let go, a quick `tap` or a drag, by
/// someone whose feet are at `feet` on `island` (`None` while it is not
/// there to look at), on `venue`: what was aimed, `heading` and `far`; but
/// a tap of what is thrown to come down somewhere comes down on ground
/// ([`grounded_tap`]), or is not thrown at all, `None`.
fn landing(utility: Utility, tap: bool, heading: f32, far: f32, feet: Vec3, island: Option<&Island>, venue: Venue) -> Option<(f32, f32)> {
    let Some(island) = island.filter(|_| TAPS_LAND_ON_GROUND && tap && lobbed(utility)) else {
        return Some((heading, far));
    };
    let layout = layout_of(venue);
    let found = grounded_tap(feet.xz(), heading, |at| firm_ground(island.floor(at, feet.y + TAP_ABOVE_FEET), layout, at));
    match found {
        Some((to, by)) if (to, by) != (heading, far) => {
            let turned = (to - heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            info!("a tap puts {utility:?} down {by:.2} m off, {:.0} degrees from the way you face, on ground", turned.to_degrees());
        }
        Some(_) => {}
        None => info!("a tap of {utility:?} finds no ground within reach: not thrown"),
    }
    found
}

/// The time left of your drink, written in front of you.
#[derive(Component)]
struct DrinkText;

/// The ring on the ground round you while you drink, which shrinks to
/// your feet as the drink runs out ([`show_ring`]).
#[derive(Component)]
struct DrinkRing;

/// The ring's own looks, its fill and its outline, which take the colour
/// of the potion at your mouth; and the potion they were last coloured
/// for.
#[derive(Resource)]
struct RingLook {
    fill: Handle<StandardMaterial>,
    outline: Handle<StandardMaterial>,
    tinted: Option<Utility>,
}

/// "Invisible (12s)", written over your head while you are unseen.
#[derive(Component)]
struct UnseenText;

pub(crate) fn plugin(app: &mut App) {
    app.add_message::<SlotPressed>()
        .init_resource::<Hand>()
        .init_resource::<MoreSlots>()
        .add_observer(press)
        .add_systems(Startup, spawn_band)
        .add_systems(
            Update,
            (
                // Ahead of the game's own reading of what was used, so
                // that it is used the frame it is let go.
                (buttons, aim, drink).chain().before(ArenaSystems),
                (fold_away, fill_slots).chain(),
                show_ticks,
                recolour,
                // The camera's place for this frame is set by then.
                (show_drink, show_ring, show_unseen).after(crate::follow_camera),
            ),
        );
}

/// A press on one of the buttons, as it goes down; or on the dots, which
/// show the four more buttons, empty as they may be, or put the empty
/// ones away again.
fn press(
    press: On<Pointer<Press>>,
    slots: Query<&UtilitySlot>,
    dots: Query<(), With<MoreButton>>,
    mut pressed: MessageWriter<SlotPressed>,
    mut more: ResMut<MoreSlots>,
) {
    if press.button != PointerButton::Primary {
        return;
    }
    if let Ok(slot) = slots.get(press.entity) {
        pressed.write(SlotPressed(slot.0, press.pointer_id));
    }
    if dots.contains(press.entity) {
        more.0 = !more.0;
        info!("the four more buttons are {}", if more.0 { "shown" } else { "put away" });
    }
}

/// Puts the empty buttons away again as a new game begins: the dots are
/// off at the start of each.
fn fold_away(fighting: Res<Fighting>, mut game: Local<u32>, mut more: ResMut<MoreSlots>) {
    if fighting.game != *game {
        *game = fighting.game;
        more.set_if_neq(MoreSlots(false));
    }
}

/// What is on the button numbered `slot` of `kit`, if anything is.
fn on_slot(kit: &roundtown_net::Kit, slot: usize) -> Option<Stack> {
    kit.slots.get(slot).copied().flatten()
}

/// Whether the button numbered `slot` of `kit` is marked as one held and
/// dragged, by the triangles outside its rim (`hud::aim_arrow`, since
/// 2026-12-15; the marks on its rim until then, `hud::slot_tick`): while
/// what is on it is aimed, held and dragged, and never while it is a
/// potion, pressed, or nothing; nor, since 2026-12-15, with none of it
/// left, as a Graveyard's button stays while its zombies stand (mine: it
/// is dragged nowhere then).
fn ticked(kit: &roundtown_net::Kit, slot: usize) -> bool {
    on_slot(kit, slot).is_some_and(|stack| stack.utility.aimed() && stack.count > 0)
}

/// Whether the time over the button numbered `slot` of `kit` is lifted
/// clear of the triangle on its top (`hud::timer_bottom`, since
/// 2026-12-15): while what is on it is aimed, the triangles shown or, with
/// none of it left, not, so that the time stays where it is as the last
/// is thrown (mine).
fn timer_lifted(kit: &roundtown_net::Kit, slot: usize) -> bool {
    hud::AIM_ARROWS && on_slot(kit, slot).is_some_and(|stack| stack.utility.aimed())
}

/// Shows the triangles outside the rim of each button with something aimed
/// on it (since 2026-12-15, `hud::AIM_ARROWS`), or the marks on its rim
/// (from 2026-12-13, `hud::AIM_TICKS`, off since then), and puts them away
/// from the rest (Hajun: a drag button told from a tap button at a look;
/// [`ticked`]); and gives them their colour, and the triangles their
/// picture, again as the file changes on desktop; and lifts the time over
/// a button clear of the triangle on its top ([`timer_lifted`], since
/// 2026-12-15). Only what has changed is written, and only as what is on
/// the buttons changes.
#[allow(clippy::type_complexity)]
fn show_ticks(
    outfit: Res<Outfit>,
    changed: Res<UiChanged>,
    added: Query<(), Or<(Added<UtilityTick>, Added<UtilityArrow>)>>,
    mut ticks: Query<(&UtilityTick, &mut Visibility, &mut BackgroundColor)>,
    mut arrows: Query<(&UtilityArrow, &mut Visibility, &mut ImageNode), Without<UtilityTick>>,
    mut stands: Query<(&UtilityTimerStand, &mut Node)>,
    mut pictures: ResMut<Pictures>,
    mut images: ResMut<Assets<Image>>,
) {
    if !outfit.is_changed() && added.is_empty() && !(changed.is_changed() && !changed.is_added()) {
        return;
    }
    let shown = |marks: bool, slot: usize| if marks && ticked(&outfit.kit, slot) { Visibility::Inherited } else { Visibility::Hidden };
    let colours = ui().colours.arena;
    let colour = BackgroundColor(colours.slot_tick);
    for (of, mut visibility, mut fill) in &mut ticks {
        visibility.set_if_neq(shown(hud::AIM_TICKS, of.0));
        fill.set_if_neq(colour);
    }
    let mut aim = None;
    for (of, mut visibility, mut arrow) in &mut arrows {
        visibility.set_if_neq(shown(hud::AIM_ARROWS, of.0));
        let picture: &Handle<Image> = aim.get_or_insert_with(|| pictures.of(&mut images, hud::Picture::Aim));
        if arrow.image != *picture {
            arrow.image = picture.clone();
        }
        if arrow.color != colours.slot_arrow {
            arrow.color = colours.slot_arrow;
        }
    }
    for (of, mut node) in &mut stands {
        let bottom = hud::timer_bottom(timer_lifted(&outfit.kit, of.0));
        if node.bottom != bottom {
            node.bottom = bottom;
        }
    }
}

/// Whether the second button is there with nothing on it, an empty
/// outline, as it was until 2026-11-14 and as the first sketch of the
/// buttons had it. Not since Hajun had the three dots taken out: "only
/// showing the button if the slot is filled and not showing empty
/// buttons". Whether that was meant of this one too is my reading of it:
/// this word puts its outline back.
const SECOND_ALWAYS: bool = false;

/// Whether the button numbered `slot` is to be seen: while something is
/// on it. (And with nothing on it while the three dots are on, which
/// there are none of to press since 2026-11-14, `hud::DOTS`; until then
/// the second button was there always.)
fn slot_shown(slot: usize, filled: bool, more: bool) -> bool {
    filled || more || (SECOND_ALWAYS && slot == 0)
}

/// Whether you are in a fight, alive, standing where it is, with nothing
/// in the way of using the button: any fight's venue (since 2026-11-18,
/// `arena::Fighting::venue`; Bridge Wars' map alone until then), whose
/// game fills the buttons (`arena::Outfit`) and reads what is used
/// (`arena::Used`).
fn in_play(fighting: &Fighting, dialog: &DialogUp, venue: Venue, dead: bool) -> bool {
    fighting.playing && !dialog.0 && fighting.venue == Some(venue) && !dead
}

/// Takes a press on one of the buttons, or its key: a potion is begun,
/// or, its button pressed again, put down; what is aimed is held to aim
/// from then, or, by the key, used the way you face. One thing at a
/// time: nothing while a finger aims, and no aiming with a potion at your
/// mouth.
#[allow(clippy::too_many_arguments)]
fn buttons(
    mut pressed: MessageReader<SlotPressed>,
    keyboard: Res<ButtonInput<KeyCode>>,
    dialog: Res<DialogUp>,
    (fighting, clock, reach): (Res<Fighting>, Res<FightTime>, Res<Reach>),
    outfit: Res<Outfit>,
    islands: Res<Islands>,
    mut me: Query<
        (Entity, &mut Transform, &Venue, Has<Dead>, Has<Drinking>, Option<&Health>, Has<crate::Squashed>, Has<crate::Frozen>),
        With<Player>,
    >,
    mut hand: ResMut<Hand>,
    mut used: MessageWriter<Used>,
    mut commands: Commands,
) {
    // Every press on a button this frame, for the drink to tell a finger
    // on its own potion's button from one anywhere else ([`drink`]).
    hand.pressed.clear();
    hand.pressed.extend(pressed.read().map(|pressed| (pressed.0, pressed.1)));
    let by_finger = hand.pressed.last().map(|&(slot, pointer)| (slot, Some(pointer)));
    let by_key = || SLOT_KEYS.iter().position(|keys| keyboard.any_just_pressed(keys.iter().copied()));
    let Some((slot, by_finger)) = by_finger.or_else(|| by_key().map(|slot| (slot, None))) else {
        return;
    };
    let Ok((you, mut body, &venue, dead, drinking, health, squashed, held)) = me.single_mut() else {
        return;
    };
    // (Flat on the road where a bus ran you over, you use nothing; nor
    // held where you stand by a game, `Frozen`, as you throw no punch
    // then: driving an RC Bomb's car, since 2026-12-13, whose buttons are
    // away but whose keys were not, `arena::black::rc`.)
    if !in_play(&fighting, &dialog, venue, dead || squashed || held) || hand.hold.is_some() {
        return;
    }
    let Some(utility) = on_slot(&outfit.kit, slot).filter(|stack| stack.count > 0).map(|stack| stack.utility) else {
        return;
    };
    // The Knight's button, while its Knight lives, does nothing (one at a
    // time, mine, `ITEMS.md`; Hajun's sheet: it "stays alive for 60s ...
    // or until it dies").
    if utility == Utility::Knight && outfit.kit.knighted(clock.0) {
        return;
    }
    // What is waited for (the Lifeline, since 2026-12-15) is begun as a
    // drink is, and not at all with nobody to be carried to: its button
    // does nothing then, as the Life Grip's did.
    if utility.waited() && !reach.0 {
        return;
    }
    if utility.drunk() || utility.waited() {
        // The button of the potion at your mouth, pressed again, does
        // nothing: it is drunk on. Another potion's puts that one down
        // and takes this one up, from the start.
        if !drinking || hand.potion != Some(utility) {
            commands.entity(you).insert(Drinking { left: DRINK_SECS });
            hand.potion = Some(utility);
            hand.health = health.map_or(1.0, Health::share);
            hand.shot = 0.0;
            hand.owed = 0.0;
            info!("drinking {utility:?}");
        }
        return;
    }
    // Aimed: not too soon after the last. With a potion at your mouth,
    // the potion is put down, as by a press anywhere but on its own
    // button, and this is aimed.
    if hand.rest > 0.0 {
        return;
    }
    if drinking {
        commands.entity(you).remove::<Drinking>();
        hand.potion = None;
        info!("put the potion down to aim");
    }
    // Pressed (since 2026-12-13): used at the press, by a finger or the
    // key alike, and not again until as long after as something aimed.
    if utility.handling() == Handling::Pressed {
        if let Some(asked) = pressed_use(utility, slot) {
            used.write(Used::Black(asked));
            hand.rest = AIM_REST;
            info!("pressed {utility:?}");
        }
        return;
    }
    match by_finger {
        Some(pointer) => hand.hold = Some(Hold::new(pointer, utility)),
        None => {
            // By its key, as by a quick tap: a stick of dynamite as far as
            // a tap throws one, and what comes down somewhere on ground
            // ([`landing`]).
            let heading = heading_of(body.rotation);
            if let Some((heading, far)) = landing(utility, true, heading, DYNAMITE_TAP, body.translation, islands.get(venue), venue)
                && throw(utility, heading, far, &mut body, venue, &islands, &mut used)
            {
                hand.rest = AIM_REST;
            }
        }
    }
}

/// Uses `utility`, which is aimed, along `heading`, from where your `body`
/// stands on `venue`, turning you to face that way: whether it was. A
/// builder is sent off only from the ground; a stick of dynamite is thrown
/// to come down `far` from you, and so is a trap (since 2026-12-06; Hajun,
/// 2026-12-05: "similar ux as dynamite where u throw the trap at a certain
/// place") and a sentry (since 2026-12-12; Hajun: "similar ux as trap,
/// where u throw and it lands").
fn throw(
    utility: Utility,
    heading: f32,
    far: f32,
    body: &mut Transform,
    venue: Venue,
    islands: &Islands,
    used: &mut MessageWriter<Used>,
) -> bool {
    match utility {
        Utility::Fireball => {
            used.write(Used::Fireball { heading });
            // Heard as it leaves your hand, in the frame you let go.
            crate::sound::effects::play(&crate::sound::effects::FIREBALL);
        }
        Utility::Dynamite => {
            used.write(Used::Dynamite { heading, far });
        }
        Utility::Snare => {
            used.write(Used::Snare { heading, far });
        }
        Utility::Sentry => {
            used.write(Used::Sentry { heading, far });
        }
        // The Black Market's that are aimed (since 2026-12-13): the
        // Ground Slam and the Graveyard thrown as a stick of dynamite is,
        // to come down `far` off, and the Sleep Dart as a fireball is.
        Utility::Slam => {
            used.write(Used::Black(Use::Slam { heading, far }));
        }
        Utility::Graveyard => {
            used.write(Used::Black(Use::Graveyard { heading, far }));
        }
        Utility::Dart => {
            used.write(Used::Black(Use::Dart { heading }));
        }
        Utility::Builder => {
            let feet = body.translation;
            let standing = islands
                .get(venue)
                .and_then(|island| island.floor(feet.xz(), feet.y + LAND_STEP_UP))
                .is_some_and(|ground| feet.y - ground <= IN_THE_AIR);
            if !standing {
                return false;
            }
            used.write(Used::Builder { heading });
        }
        _ => return false,
    }
    body.rotation = Quat::from_rotation_y(heading);
    true
}

/// Follows the finger holding the button: the band on the ground the way
/// it has been dragged, and, let go, the thing used that way, or the way
/// you face for a quick tap, or not at all ([`Hold::let_go`]).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn aim(
    time: Res<Time>,
    // (Together, to keep to the sixteen things a system may ask for.)
    (touches, mouse): (Res<Touches>, Res<ButtonInput<MouseButton>>),
    windows: Query<&Window>,
    cameras: Query<&Transform, (With<ThirdPersonCamera>, Without<Player>)>,
    dialog: Res<DialogUp>,
    fighting: Res<Fighting>,
    outfit: Res<Outfit>,
    islands: Res<Islands>,
    mut me: Query<(&mut Transform, &Venue, Has<Dead>, Has<crate::Squashed>), With<Player>>,
    mut hand: ResMut<Hand>,
    mut bands: Query<(&mut Transform, &mut Visibility), (With<AimBand>, Without<Player>, Without<ThirdPersonCamera>, Without<BandFor>)>,
    mut kinds: Query<(&BandFor, &mut Visibility), (Without<AimBand>, Without<Player>)>,
    (mut rings, mut lob_sheets): (
        Query<&mut Transform, (With<LandingRing>, Without<AimBand>, Without<Player>, Without<ThirdPersonCamera>)>,
        Query<&mut Visibility, (With<LobSheet>, Without<AimBand>, Without<BandFor>)>,
    ),
    mut lob: ResMut<LobBand>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut used: MessageWriter<Used>,
) {
    let dt = time.delta_secs();
    if hand.rest > 0.0 {
        hand.rest = (hand.rest - dt).max(0.0);
    }
    let Ok((mut band, mut shown)) = bands.single_mut() else {
        return;
    };
    let Some(mut hold) = hand.hold else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    let aimed = Some(hold.utility).filter(|utility| utility.aimed() && outfit.kit.held(*utility) > 0);
    let (Some(utility), Ok((mut body, &venue, dead, squashed)), Ok(window)) = (aimed, me.single_mut(), windows.single()) else {
        hand.hold = None;
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    if !in_play(&fighting, &dialog, venue, dead || squashed) {
        hand.hold = None;
        shown.set_if_neq(Visibility::Hidden);
        return;
    }
    let at = match hold.pointer {
        PointerId::Touch(id) => touches.get_pressed(id).map(|touch| touch.position()),
        PointerId::Mouse => mouse.pressed(MouseButton::Left).then(|| window.cursor_position()).flatten(),
        PointerId::Custom(_) => None,
    };
    let Some(at) = at else {
        // Let go: what was aimed goes where it was aimed, and a quick tap
        // of what comes down somewhere comes down on ground ([`landing`]).
        hand.hold = None;
        shown.set_if_neq(Visibility::Hidden);
        if let Some((heading, far)) = hold.thrown(heading_of(body.rotation), body.translation, islands.get(venue), venue)
            && throw(utility, heading, far, &mut body, venue, &islands, &mut used)
        {
            hand.rest = AIM_REST;
        }
        return;
    };
    let ahead = cameras.single().map_or(Vec3::NEG_Z, camera_ahead);
    let short_side = window.width().min(window.height());
    hold.drag(at, dt, short_side * AIM_DEAD / 100.0, short_side * AIM_FULL / 100.0, ahead);
    hand.hold = Some(hold);
    let Some(heading) = hold.aim else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    // A stick of dynamite's band is the arch of the throw: built again as
    // that grows or shrinks by a hand's breadth or turns by half a degree
    // (which way the top of the screen is from it changes as it turns),
    // with the ring where it comes down. A trap's is the same arch, with a
    // ring of its own (`spawn_band`), and so is a sentry's, and the Ground
    // Slam's and the Graveyard's (since 2026-12-13).
    if lobbed(utility) {
        let far = hold.far();
        if (far - lob.built_for.0).abs() > 0.04 || (heading - lob.built_for.1).abs() > 0.01 {
            lob.built_for = (far, heading);
            // Should there be none of it, its sheets are put away as they
            // are: a mesh of nothing is none the GPU can be given (Bevy's
            // mesh allocator logs a use after free for each).
            let line = lob_arch(far, heading);
            lob.drawn = line.len() >= 2;
            if lob.drawn {
                let (fill, outline, rim) = range::arch(&line, DYNAMITE_BAND);
                for (handle, mesh) in lob.sheets.iter().zip([rim, fill, outline]) {
                    if meshes.insert(handle, mesh).is_err() {
                        warn!("the dynamite's band has lost a mesh");
                    }
                }
            }
        }
        let sheets_shown = if lob.drawn { Visibility::Inherited } else { Visibility::Hidden };
        for mut sheet in &mut lob_sheets {
            sheet.set_if_neq(sheets_shown);
        }
        // The ring where it comes down: round, so that it turns with the
        // aim unseen; turned back by as much, so that the cross in its
        // middle lies aslant on the screen, an X, whichever way you aim.
        for mut ring in &mut rings {
            ring.set_if_neq(Transform {
                translation: Vec3::new(0.0, 0.0, -far),
                rotation: Quat::from_rotation_y(-heading),
                scale: Vec3::ONE,
            });
        }
    }
    band.set_if_neq(Transform {
        translation: body.translation + Vec3::Y * range::HEIGHT,
        rotation: Quat::from_rotation_y(heading),
        scale: Vec3::ONE,
    });
    shown.set_if_neq(Visibility::Inherited);
    for (kind, mut shown) in &mut kinds {
        shown.set_if_neq(if kind.0 == utility { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Whether a press has been made anywhere but on the button numbered
/// `own`, given every finger that went down this frame, whether the mouse
/// did, and every press on a button this frame, which button and by what:
/// a finger put down on the stick, the jump button, the sword, another
/// button or the world, which stops a drink; never one on the button of
/// the potion being drunk.
fn pressed_elsewhere(fingers: &[u64], mouse: bool, on_buttons: &[(usize, PointerId)], own: Option<usize>) -> bool {
    let on_its_own = |pointer: PointerId| on_buttons.iter().any(|&(slot, by)| by == pointer && Some(slot) == own);
    fingers.iter().any(|&finger| !on_its_own(PointerId::Touch(finger))) || (mouse && !on_its_own(PointerId::Mouse))
}

/// Counts your drink down, and stops it if you are hit, or die, or the
/// potion is no longer on the button, or a finger is put down anywhere on
/// the screen but on that potion's own button ([`pressed_elsewhere`]; on
/// desktop the mouse, and the keys that jump and punch); run out, the
/// potion is drunk. **The Lifeline's wait is this too** (since
/// 2026-12-15, `Handling::Waited`): stopped by the same and by there
/// being nobody to be carried to any more ([`Reach`]), and run out, it is
/// used (`Used::Black`), not drunk. **Not by a sentry's shot nor an
/// anchor's laser's** (since 2026-12-16, [`SHOTS_PUT_NOTHING_DOWN`]): as
/// much health as shots at you have just taken ([`ShotAtYou`]) is
/// forgiven, a loss no shot explains waits [`SHOT_AWAITED`] for one, and
/// nothing is drunk while one waits.
#[allow(clippy::too_many_arguments)]
fn drink(
    time: Res<Time>,
    dialog: Res<DialogUp>,
    fighting: Res<Fighting>,
    outfit: Res<Outfit>,
    (touches, mouse, keyboard): (Res<Touches>, Res<ButtonInput<MouseButton>>, Res<ButtonInput<KeyCode>>),
    reach: Res<Reach>,
    mut me: Query<(Entity, &Venue, Has<Dead>, &mut Drinking, Option<&Health>, Has<crate::Squashed>, Has<crate::Frozen>), With<Player>>,
    mut hand: ResMut<Hand>,
    mut shots: MessageReader<ShotAtYou>,
    mut used: MessageWriter<Used>,
    mut commands: Commands,
) {
    // (Every shot at you heard, drinking or not, that none is left over
    // for a drink begun later.)
    let heard: f32 = shots.read().map(|shot| shot.most).sum();
    let Ok((you, &venue, dead, mut drinking, health, squashed, held)) = me.single_mut() else {
        return;
    };
    // (Run over by a bus, the potion is out of your hand.)
    let dead = dead || squashed;
    let share = health.map_or(1.0, Health::share);
    let lost = hand.health - share;
    let now = time.elapsed_secs();
    let heard = heard / health.map_or(rules::HEALTH, |health| health.room().max(health.full()));
    let (waiting, hit) = hurt(&mut hand, lost, heard, now);
    // What is waited for is not held on to once there is nobody to be
    // carried to, nor while a game holds you where you stand (carried
    // already by your other one).
    let waited = hand.potion.is_some_and(Utility::waited);
    let still_held = hand.potion.is_some_and(|potion| outfit.kit.held(potion) > 0) && !(waited && (!reach.0 || held));
    // A finger put down anywhere but on this potion's own button.
    let fingers: Vec<u64> = touches.iter_just_pressed().map(|touch| touch.id()).collect();
    let own = hand.potion.and_then(|potion| outfit.kit.slot_of(potion));
    let elsewhere = pressed_elsewhere(&fingers, mouse.just_pressed(MouseButton::Left), &hand.pressed, own)
        || keyboard.any_just_pressed([KeyCode::Space, KeyCode::KeyF]);
    if !in_play(&fighting, &dialog, venue, dead) || hit || !still_held || elsewhere {
        commands.entity(you).remove::<Drinking>();
        hand.potion = None;
        info!(
            "the drink is stopped{}",
            if hit {
                ": hit"
            } else if elsewhere {
                ": a press elsewhere"
            } else {
                ""
            }
        );
        return;
    }
    hand.health = share;
    drinking.left -= time.delta_secs();
    // (Run out with a loss waiting on a shot to explain it, it waits too.)
    if drinking.left <= 0.0 && !waiting {
        commands.entity(you).remove::<Drinking>();
        if let Some(potion) = hand.potion.take() {
            match pressed_use(potion, own.unwrap_or(0)).filter(|_| potion.waited()) {
                // Waited for, it is used now: the game's to carry out.
                Some(asked) => {
                    used.write(Used::Black(asked));
                    info!("waited for {potion:?}: used");
                }
                None => {
                    used.write(Used::Potion(potion));
                }
            }
        }
    }
}

/// What the health you have just lost, `lost`, and the shots at you just
/// heard, `heard`, each a share of your health, come to for the drink at
/// your mouth at `now` ([`SHOTS_PUT_NOTHING_DOWN`]): whether a loss no shot
/// has explained yet waits for one, and whether one has waited long enough
/// to stop the drink. A shot explains a loss for [`SHOT_KEPT`] seconds
/// after it is heard, and a loss waits [`SHOT_AWAITED`] for a shot heard
/// after it: online the server's word of a shot and the health it took may
/// come a frame or two apart, either first.
fn hurt(hand: &mut Hand, lost: f32, heard: f32, now: f32) -> (bool, bool) {
    if now > hand.shot_until {
        hand.shot = 0.0;
    }
    if heard > 0.0 {
        hand.shot += heard;
        hand.shot_until = now + SHOT_KEPT;
    }
    if lost > 1e-4 {
        if hand.owed <= 1e-4 {
            hand.owed_since = now;
        }
        hand.owed += lost;
    }
    let paid = hand.owed.min(hand.shot);
    hand.owed -= paid;
    hand.shot -= paid;
    let waiting = SHOTS_PUT_NOTHING_DOWN && hand.owed > 1e-4;
    let hit = if SHOTS_PUT_NOTHING_DOWN { waiting && now - hand.owed_since > SHOT_AWAITED } else { lost > 1e-4 };
    (waiting, hit)
}

/// Shows on each button what is on it: its picture, how many, and the
/// time its effect still lasts; lights the one held to aim, or whose
/// potion is at your mouth; shows each of the four more while something
/// is on it or the dots are on, and puts it away otherwise
/// ([`slot_shown`]); and lights the dots while they are on. Only what has
/// changed is written.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn fill_slots(
    outfit: Res<Outfit>,
    clock: Res<FightTime>,
    changed: Res<UiChanged>,
    hand: Res<Hand>,
    more: Res<MoreSlots>,
    drinking: Query<(), (With<Player>, With<Drinking>)>,
    added: Query<(), Added<UtilitySlot>>,
    mut images: ResMut<Assets<Image>>,
    mut pictures: ResMut<Pictures>,
    mut shown: Query<(&UtilityPicture, &mut ImageNode, &mut Visibility), Without<UtilitySlot>>,
    mut counts: Query<(&UtilityCount, &mut Text), Without<UtilityTimer>>,
    mut timers: Query<(&UtilityTimer, &mut Text), Without<UtilityCount>>,
    mut slots: Query<(&UtilitySlot, &mut BackgroundColor, &mut Visibility), Without<UtilityPicture>>,
    mut dots: Query<&mut BackgroundColor, (With<MoreButton>, Without<UtilitySlot>)>,
) {
    let kit = outfit.kit;
    if outfit.is_changed() || !added.is_empty() || (changed.is_changed() && !changed.is_added()) {
        for (of, mut image, mut visibility) in &mut shown {
            match on_slot(&kit, of.0) {
                Some(stack) => {
                    let (picture, tint) = market::look_of(stack.utility);
                    let handle = pictures.of(&mut images, picture);
                    // Faint with none left, and the Knight's while its
                    // Knight lives, its button doing nothing (since
                    // 2026-12-13).
                    let faint = stack.count == 0 || (stack.utility == Utility::Knight && kit.knighted(clock.0));
                    let tint = if faint { tint.with_alpha(tint.alpha() * NONE_LEFT) } else { tint };
                    if image.image != handle || image.color != tint {
                        image.image = handle;
                        image.color = tint;
                    }
                    visibility.set_if_neq(Visibility::Inherited);
                }
                None => {
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
        }
        for (of, mut text) in &mut counts {
            let count = on_slot(&kit, of.0).filter(|stack| stack.count > 0).map_or(String::new(), |stack| stack.count.to_string());
            if text.0 != count {
                text.0 = count;
            }
        }
    }
    for (of, mut text) in &mut timers {
        let lasting = timer_text(f32::from(lasts_until(&kit, of.0)) - clock.0);
        if text.0 != lasting {
            text.0 = lasting;
        }
    }
    let colours = ui().colours.hud;
    let in_hand = hand.hold.map(|hold| hold.utility).or(hand.potion.filter(|_| !drinking.is_empty()));
    let lit = in_hand.and_then(|utility| kit.slot_of(utility));
    for (slot, mut fill, mut visibility) in &mut slots {
        fill.set_if_neq(BackgroundColor(if lit == Some(slot.0) { colours.button_held } else { colours.button }));
        let seen = slot_shown(slot.0, on_slot(&kit, slot.0).is_some(), more.0);
        visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut fill in &mut dots {
        fill.set_if_neq(BackgroundColor(if more.0 { colours.button_held } else { colours.button }));
    }
}

/// Until when, in whole seconds into the fight, what was drunk off the
/// button numbered `slot` of `kit` lasts: the speed potion's button by how
/// long they run fast, the invisibility's by how long they are unseen, the
/// leap potion's by how long they leap, the Giant Potion's by how long
/// they are a giant and the Knight's by how long their Knight lives
/// (since 2026-12-13), and 0 for any other, or an empty one.
fn lasts_until(kit: &roundtown_net::Kit, slot: usize) -> u16 {
    on_slot(kit, slot).map_or(0, |stack| kit.lasts_until(stack.utility))
}

/// The time a potion's effect still lasts, as written over the button:
/// whole seconds, counted up, "45s" down to "1s"; nothing once it is over.
fn timer_text(left: f32) -> String {
    if left <= 0.0 { String::new() } else { format!("{}s", left.ceil() as u32) }
}

/// Writes the time left of your drink in front of you, in tenths of a
/// second, while a potion is at your mouth.
#[allow(clippy::type_complexity)]
fn show_drink(
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    me: Query<(&Transform, &Drinking), With<Player>>,
    mut written: Query<(&mut Text, &mut Visibility, &mut UiTransform, &ComputedNode), With<DrinkText>>,
    mut commands: Commands,
) {
    let drinking = me.single().ok();
    let Ok((mut text, mut shown, mut place, node)) = written.single_mut() else {
        if drinking.is_some() {
            commands.spawn((
                InArena,
                DrinkText,
                Name::new("Time left of a drink"),
                hud::words(String::new(), DRINK_TEXT, ui().colours.arena.drink),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    top: Val::ZERO,
                    ..default()
                },
                UiTransform::default(),
                Visibility::Hidden,
            ));
        }
        return;
    };
    let point = drinking.and_then(|(body, drinking)| {
        let (camera, eye) = cameras.single().ok()?;
        let facing = (body.rotation * Vec3::NEG_Z).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let at = body.translation + facing * DRINK_AHEAD + Vec3::Y * DRINK_OVER;
        let point = camera.world_to_viewport(&GlobalTransform::from(*eye), at).ok()?;
        Some((point, drinking.left))
    });
    let Some((point, left)) = point else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    let said = format!("{:.1}", left.max(0.0));
    if text.0 != said {
        text.0 = said;
    }
    let size = node.size() * node.inverse_scale_factor();
    place.set_if_neq(UiTransform {
        translation: Val2::px(point.x - size.x * 0.5, point.y - size.y * 0.5),
        scale: Vec2::ONE,
        rotation: Rot2::IDENTITY,
    });
    shown.set_if_neq(Visibility::Inherited);
}

/// How far out from your middle the ring round you is with `left` seconds
/// of your drink to go: from [`DRINK_RING_FROM`] as the drink begins, in
/// evenly to [`DRINK_RING_TO`] as it is done.
fn ring_radius(left: f32) -> f32 {
    DRINK_RING_TO + (DRINK_RING_FROM - DRINK_RING_TO) * (left / DRINK_SECS).clamp(0.0, 1.0)
}

/// Keeps a ring on the ground round you while a potion is at your mouth,
/// in that potion's colour, shrinking to your feet as the drink runs out
/// (since 2026-11-14, Hajun: "when you drink a potion, it's not very
/// noticeable that you are drinking. There should be an indicator, like a
/// shrinking circle around you when you use the potion, so it's more
/// noticeable than just the number counting down like right now"). Yours
/// alone, as the number is. One disc, made bigger and smaller.
fn show_ring(
    me: Query<(&Transform, &Drinking), With<Player>>,
    hand: Res<Hand>,
    mut look: ResMut<RingLook>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rings: Query<(&mut Transform, &mut Visibility), (With<DrinkRing>, Without<Player>)>,
) {
    let Ok((mut ring, mut shown)) = rings.single_mut() else {
        return;
    };
    let Ok((body, drinking)) = me.single() else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    // In the colour of what is being drunk.
    if look.tinted != hand.potion
        && let Some(potion) = hand.potion
    {
        look.tinted = Some(potion);
        let (_, tint) = market::look_of(potion);
        for (handle, solid) in [(look.fill.clone(), DRINK_RING_FILL), (look.outline.clone(), DRINK_RING_OUTLINE)] {
            if let Some(mut material) = materials.get_mut(&handle) {
                material.base_color = range::bright(tint.with_alpha(solid));
            }
        }
    }
    let scale = ring_radius(drinking.left) / DRINK_RING_BUILT;
    ring.set_if_neq(Transform {
        translation: body.translation + Vec3::Y * range::HEIGHT,
        rotation: Quat::IDENTITY,
        scale: Vec3::new(scale, 1.0, scale),
    });
    shown.set_if_neq(Visibility::Inherited);
}

/// What is written over your head while you are unseen, with `left`
/// seconds of it to go: "Invisible (12s)", in whole seconds, counted up.
fn unseen_line(left: f32) -> String {
    fill(&ui().words.arena.invisible, &[("seconds", &format!("{}", left.max(0.0).ceil() as u32))])
}

/// Writes "Invisible (12s)" over your head while you are unseen, counting
/// down, and takes it away as you are seen again (since 2026-11-14,
/// Hajun: "its also not noticeable when ur effect runs out - so maybe add
/// a 'Invisible (##s)' text above the player while you are invisible").
/// Yours alone.
#[allow(clippy::type_complexity)]
fn show_unseen(
    outfit: Res<Outfit>,
    clock: Res<FightTime>,
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    windows: Query<&Window>,
    me: Query<(&Transform, Has<Dead>), With<Player>>,
    mut written: Query<(&mut Text, &mut Visibility, &mut UiTransform, &ComputedNode), With<UnseenText>>,
    mut commands: Commands,
) {
    let left = f32::from(outfit.kit.unseen_until) - clock.0;
    let unseen = left > 0.0 && me.single().is_ok_and(|(_, dead)| !dead);
    let Ok((mut text, mut shown, mut place, node)) = written.single_mut() else {
        if unseen {
            commands.spawn((
                InArena,
                UnseenText,
                Name::new("Invisible, and for how long"),
                hud::words(unseen_line(left), UNSEEN_TEXT, ui().colours.arena.unseen_text),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    top: Val::ZERO,
                    ..default()
                },
                UiTransform::default(),
                Visibility::Hidden,
            ));
        }
        return;
    };
    let point = unseen
        .then(|| {
            let (camera, eye) = cameras.single().ok()?;
            let (body, _) = me.single().ok()?;
            camera
                .world_to_viewport(&GlobalTransform::from(*eye), body.translation + Vec3::Y * UNSEEN_OVER)
                .ok()
        })
        .flatten();
    let (Some(point), Ok(window)) = (point, windows.single()) else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    let said = unseen_line(left);
    if text.0 != said {
        text.0 = said;
    }
    let size = node.size() * node.inverse_scale_factor();
    let up = window.width().min(window.height()) * UNSEEN_UP / 100.0;
    place.set_if_neq(UiTransform {
        translation: Val2::px(point.x - size.x * 0.5, point.y - up - size.y),
        scale: Vec2::ONE,
        rotation: Rot2::IDENTITY,
    });
    shown.set_if_neq(Visibility::Inherited);
}

/// Makes the band, hidden until something is aimed: for each of the two
/// things that are, its fill and, a hair over it, its outline, as the
/// punch's range is made (`range`), and round those a dark rim
/// (`range::rim`, in the file's `colours.arena.aim_rim`), under one root
/// with no `Venue`, so that it is drawn wherever you are and is in
/// nothing's way. The rim is what shows it over the void (since
/// 2026-11-12; Hajun: "make the hit indicator for fireball appear even
/// when ur on a bridge (the hit indicator should appear even on void
/// area)"): the band was drawn there all along, a white as pale as the
/// sky by day, and from a bridge nearly all of it lies over the void.
fn spawn_band(mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut commands: Commands) {
    let colours = ui().colours.arena;
    let look = BandLook {
        fill: materials.add(range::look(colours.aim_fill)),
        outline: materials.add(range::look(colours.aim_outline)),
        rim: materials.add(range::look(colours.aim_rim)),
        black: [Utility::Slam, Utility::Dart, Utility::Graveyard]
            .into_iter()
            .filter_map(|utility| {
                let (fill, outline) = black_aim(utility)?;
                Some((utility, materials.add(range::look(fill)), materials.add(range::look(outline))))
            })
            .collect(),
    };
    let reach = PLAYER_RADIUS + 0.05;
    let shapes = [
        (Utility::Fireball, FIREBALL_BAND, reach, FIREBALL_AHEAD + FIREBALL_RANGE),
        (Utility::Builder, BUILDER_BAND, reach, reach + BUILDER_BAND_LENGTH),
    ]
    .map(|(utility, width, from, to)| (utility, range::band(width, from, to), range::rim(width, from, to)));
    // A stick of dynamite's: the band, built again as the throw changes
    // (`aim`); the ring round where it comes down, which is always as
    // wide as the blast; and the cross in the middle of that.
    let (lob_fill, lob_outline, lob_rim) = range::arch(&lob_arch(DYNAMITE_TAP, 0.0), DYNAMITE_BAND);
    let lob = LobBand {
        sheets: [meshes.add(lob_rim), meshes.add(lob_fill), meshes.add(lob_outline)],
        built_for: (DYNAMITE_TAP, 0.0),
        drawn: true,
    };
    let (ring_fill, ring_outline, ring_rim) = range::disc(DYNAMITE_RADIUS);
    let ring = [meshes.add(ring_rim), meshes.add(ring_fill), meshes.add(ring_outline)];
    // A trap's ring: as wide as the trap that will lie there (since
    // 2026-12-06), where the dynamite's is as wide as its blast, and with
    // no cross, the ring itself being no bigger than one.
    let (snare_fill, snare_outline, snare_rim) = range::disc(SNARE_REACH);
    let snare_ring = [meshes.add(snare_rim), meshes.add(snare_fill), meshes.add(snare_outline)];
    // A sentry's: as wide as the foot of the sentry that will stand there
    // (since 2026-12-12), as a trap's is as wide as the trap.
    let (sentry_fill, sentry_outline, sentry_rim) = range::disc(SENTRY_RADIUS);
    let sentry_ring = [meshes.add(sentry_rim), meshes.add(sentry_fill), meshes.add(sentry_outline)];
    // The Ground Slam's and the Graveyard's rings (since 2026-12-13): as
    // wide as what each does where it comes down (Hajun's sheet, 3 m
    // each), and the Sleep Dart's band, as wide as it reaches either side
    // of its way and as long as it flies.
    let (slam_fill, slam_outline, slam_rim) = range::disc(slam::SLAM_RADIUS);
    let slam_ring = [meshes.add(slam_rim), meshes.add(slam_fill), meshes.add(slam_outline)];
    let (grave_fill, grave_outline, grave_rim) = range::disc(graveyard::GRAVEYARD_RADIUS);
    let grave_ring = [meshes.add(grave_rim), meshes.add(grave_fill), meshes.add(grave_outline)];
    let (dart_fill, dart_outline) = range::band(dart::DART_BAND, reach, dart::DART_AHEAD + dart::DART_RANGE);
    let dart_rim = range::rim(dart::DART_BAND, reach, dart::DART_AHEAD + dart::DART_RANGE);
    let dart_band = [meshes.add(dart_rim), meshes.add(dart_fill), meshes.add(dart_outline)];
    let (cross_fill, cross_rim) = range::cross(LANDING_CROSS.0, LANDING_CROSS.1);
    let cross = [(meshes.add(cross_rim), look.rim.clone(), 0.004), (meshes.add(cross_fill), look.outline.clone(), 0.006)];
    // A band's three sheets, the outline a hair over the rest; in the
    // band's own colours, or one of the Black Market's own.
    let own_look = |utility: Utility| {
        look.black
            .iter()
            .find(|(kind, ..)| *kind == utility)
            .map_or((look.fill.clone(), look.outline.clone()), |(_, fill, outline)| (fill.clone(), outline.clone()))
    };
    let sheets_in = |sheets: [Handle<Mesh>; 3], utility: Utility| {
        let (fill, outline) = own_look(utility);
        let looks = [look.rim.clone(), fill, outline];
        let over = [0.0, 0.0, 0.002];
        std::array::from_fn::<_, 3, _>(|sheet| {
            (
                Mesh3d(sheets[sheet].clone()),
                MeshMaterial3d(looks[sheet].clone()),
                Transform::from_xyz(0.0, over[sheet], 0.0),
                NotShadowCaster,
                NotShadowReceiver,
            )
        })
    };
    let sheets = |sheets: [Handle<Mesh>; 3]| sheets_in(sheets, Utility::Fireball);
    commands
        .spawn((Name::new("Aim band"), AimBand, Transform::default(), Visibility::Hidden))
        .with_children(|band| {
            for (utility, (fill, outline), rim) in shapes {
                band.spawn((BandFor(utility), Transform::default(), Visibility::Hidden)).with_children(|kind| {
                    for sheet in sheets([meshes.add(rim), meshes.add(fill), meshes.add(outline)]) {
                        kind.spawn(sheet);
                    }
                });
            }
            band.spawn((BandFor(Utility::Dynamite), Transform::default(), Visibility::Hidden)).with_children(|kind| {
                // (Its shape changes under it as you aim: never left out
                // for where it was a moment ago.)
                for sheet in sheets(lob.sheets.clone()) {
                    kind.spawn((sheet, LobSheet, NoFrustumCulling));
                }
                kind.spawn((LandingRing, Transform::from_xyz(0.0, 0.0, -DYNAMITE_TAP), Visibility::Inherited))
                    .with_children(|landing| {
                        for sheet in sheets(ring.clone()) {
                            landing.spawn(sheet);
                        }
                        // The cross, white as the outlines are, with the
                        // dark rim round it, a hair over the ring.
                        for (mesh, material, over) in cross.clone() {
                            landing.spawn((
                                Mesh3d(mesh),
                                MeshMaterial3d(material),
                                Transform::from_xyz(0.0, over, 0.0),
                                NotShadowCaster,
                                NotShadowReceiver,
                            ));
                        }
                    });
            });
            // A trap's: the arch a stick of dynamite is aimed along, the
            // very same sheets, and its own ring where it comes down.
            band.spawn((BandFor(Utility::Snare), Transform::default(), Visibility::Hidden)).with_children(|kind| {
                for sheet in sheets(lob.sheets.clone()) {
                    kind.spawn((sheet, LobSheet, NoFrustumCulling));
                }
                kind.spawn((LandingRing, Transform::from_xyz(0.0, 0.0, -DYNAMITE_TAP), Visibility::Inherited))
                    .with_children(|landing| {
                        for sheet in sheets(snare_ring.clone()) {
                            landing.spawn(sheet);
                        }
                    });
            });
            // A sentry's: the same arch again, and the ring of its foot.
            band.spawn((BandFor(Utility::Sentry), Transform::default(), Visibility::Hidden)).with_children(|kind| {
                for sheet in sheets(lob.sheets.clone()) {
                    kind.spawn((sheet, LobSheet, NoFrustumCulling));
                }
                kind.spawn((LandingRing, Transform::from_xyz(0.0, 0.0, -DYNAMITE_TAP), Visibility::Inherited))
                    .with_children(|landing| {
                        for sheet in sheets(sentry_ring.clone()) {
                            landing.spawn(sheet);
                        }
                    });
            });
            // The Black Market's that are aimed (since 2026-12-13), each in
            // its own colours: the Ground Slam's and the Graveyard's the
            // same arch again with the ring of what each does, and the
            // Sleep Dart's a band as a fireball's is.
            for (utility, ring) in [(Utility::Slam, &slam_ring), (Utility::Graveyard, &grave_ring)] {
                band.spawn((BandFor(utility), Transform::default(), Visibility::Hidden)).with_children(|kind| {
                    for sheet in sheets_in(lob.sheets.clone(), utility) {
                        kind.spawn((sheet, LobSheet, NoFrustumCulling));
                    }
                    kind.spawn((LandingRing, Transform::from_xyz(0.0, 0.0, -DYNAMITE_TAP), Visibility::Inherited))
                        .with_children(|landing| {
                            for sheet in sheets_in(ring.clone(), utility) {
                                landing.spawn(sheet);
                            }
                        });
                });
            }
            band.spawn((BandFor(Utility::Dart), Transform::default(), Visibility::Hidden)).with_children(|kind| {
                for sheet in sheets_in(dart_band.clone(), Utility::Dart) {
                    kind.spawn(sheet);
                }
            });
        });
    // The ring round you while you drink: one disc, hidden until then,
    // with looks of its own for its fill and its outline, which take the
    // colour of the potion at your mouth, and the band's dark rim.
    let ring_look = RingLook {
        fill: materials.add(range::look(colours.drink.with_alpha(DRINK_RING_FILL))),
        outline: materials.add(range::look(colours.drink.with_alpha(DRINK_RING_OUTLINE))),
        tinted: None,
    };
    let (ring_fill, ring_outline, ring_rim) = range::disc(DRINK_RING_BUILT);
    commands
        .spawn((Name::new("Drink ring"), DrinkRing, Transform::default(), Visibility::Hidden))
        .with_children(|ring| {
            for (mesh, material, over) in [
                (ring_rim, look.rim.clone(), 0.0),
                (ring_fill, ring_look.fill.clone(), 0.0),
                (ring_outline, ring_look.outline.clone(), 0.002),
            ] {
                ring.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material),
                    Transform::from_xyz(0.0, over, 0.0),
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            }
        });
    commands.insert_resource(ring_look);
    commands.insert_resource(lob);
    commands.insert_resource(look);
}

/// Takes the band's colours, and the drink's, again as the file changes
/// on desktop.
fn recolour(
    changed: Res<UiChanged>,
    look: Res<BandLook>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut written: Query<&mut TextColor, (With<DrinkText>, Without<UnseenText>)>,
    mut unseen: Query<&mut TextColor, (With<UnseenText>, Without<DrinkText>)>,
) {
    if !changed.is_changed() || changed.is_added() {
        return;
    }
    let colours = ui().colours.arena;
    for (handle, colour) in [(&look.fill, colours.aim_fill), (&look.outline, colours.aim_outline), (&look.rim, colours.aim_rim)] {
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color = range::bright(colour);
        }
    }
    for (utility, fill, outline) in &look.black {
        let Some((fill_colour, outline_colour)) = black_aim(*utility) else {
            continue;
        };
        for (handle, colour) in [(fill, fill_colour), (outline, outline_colour)] {
            if let Some(mut material) = materials.get_mut(handle) {
                material.base_color = range::bright(colour);
            }
        }
    }
    for mut colour in &mut written {
        colour.set_if_neq(TextColor(colours.drink));
    }
    for mut colour in &mut unseen {
        colour.set_if_neq(TextColor(colours.unseen_text));
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};

    use super::*;

    /// Since 2026-12-16 (Hajun: "also any item like potion drinking kind
    /// of thing should not be canceled by a sentry attack or anchor laser
    /// attack"): health a shot took, heard before the loss or a moment
    /// after it, stops no drink; a loss nothing explains stops it a moment
    /// later, and nothing is drunk while it waits; so does what a loss
    /// comes to over a shot heard with it, and a shot heard long before
    /// explains nothing.
    #[test]
    fn a_shot_puts_no_drink_down_and_a_blow_does() {
        let frame = 1.0 / 60.0;
        // The shot heard first, the health it took a frame after.
        let mut hand = Hand::default();
        assert_eq!(hurt(&mut hand, 0.0, 0.09, 1.0), (false, false));
        assert_eq!(hurt(&mut hand, 0.08, 0.0, 1.0 + frame), (false, false));
        // The health first, the shot two frames after: waited for.
        let mut hand = Hand::default();
        assert_eq!(hurt(&mut hand, 0.08, 0.0, 1.0), (true, false));
        assert_eq!(hurt(&mut hand, 0.0, 0.0, 1.0 + frame), (true, false));
        assert_eq!(hurt(&mut hand, 0.0, 0.09, 1.0 + 2.0 * frame), (false, false));
        // A blow nothing explains: waited on a moment, then the drink stops.
        let blow = |lost: f32, heard: f32| {
            let mut hand = Hand::default();
            let mut now = 1.0;
            assert_eq!(hurt(&mut hand, lost, heard, now), (true, false));
            while now < 2.0 {
                now += frame;
                let (waiting, hit) = hurt(&mut hand, 0.0, 0.0, now);
                assert!(waiting, "let go of unexplained");
                if hit {
                    return Some(now - 1.0);
                }
            }
            None
        };
        let stopped = blow(0.1, 0.0).expect("a blow stops the drink");
        assert!(stopped > SHOT_AWAITED && stopped < SHOT_AWAITED + 2.0 * frame, "stopped after {stopped} s");
        // A blow and a shot at once: what is over the shot stops it.
        assert!(blow(0.2, 0.09).is_some());
        // A shot heard long before explains nothing.
        let mut hand = Hand::default();
        hurt(&mut hand, 0.0, 0.09, 1.0);
        assert_eq!(hurt(&mut hand, 0.08, 0.0, 1.0 + SHOT_KEPT + 0.1), (true, false));
    }

    /// Which way across the ground a heading goes, as a plank heads.
    fn way(heading: f32) -> Vec3 {
        Vec3::new(-heading.sin(), 0.0, -heading.cos())
    }

    #[test]
    fn a_fireball_is_heard_as_it_leaves_your_hand_and_a_stick_of_dynamite_is_not() {
        use bevy::ecs::message::Messages;
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Islands>();
        world.init_resource::<Messages<Used>>();
        crate::sound::effects::played();
        let thrown = |utility: Utility| {
            move |islands: Res<Islands>, mut used: MessageWriter<Used>| {
                let mut body = Transform::default();
                throw(utility, 1.0, 6.0, &mut body, Venue::Arena(roundtown_net::ArenaMap::Town), &islands, &mut used)
            }
        };
        // Thrown, and heard in the very call that throws it.
        assert!(world.run_system_once(thrown(Utility::Fireball)).expect("run"));
        assert_eq!(crate::sound::effects::played(), [crate::sound::effects::FIREBALL.file]);
        assert!(world.run_system_once(thrown(Utility::Dynamite)).expect("run"));
        assert!(crate::sound::effects::played().is_empty());
        assert_eq!(world.resource::<Messages<Used>>().len(), 2);
    }

    #[test]
    fn a_drag_aims_the_way_it_goes_on_the_screen() {
        // The camera over you has the top of the screen north (-Z): a drag
        // up the screen aims north, to the right east (+X), down south.
        let north = Vec3::NEG_Z;
        assert!(way(heading_of_drag(Vec2::new(0.0, -50.0), north)).distance(Vec3::NEG_Z) < 1e-5);
        assert!(way(heading_of_drag(Vec2::new(50.0, 0.0), north)).distance(Vec3::X) < 1e-5);
        assert!(way(heading_of_drag(Vec2::new(0.0, 50.0), north)).distance(Vec3::Z) < 1e-5);
        assert!(way(heading_of_drag(Vec2::new(-30.0, -30.0), north)).distance(Vec3::new(-1.0, 0.0, -1.0).normalize()) < 1e-5);
        // With the screen's top another way, the same drag goes with it.
        assert!(way(heading_of_drag(Vec2::new(0.0, -50.0), Vec3::X)).distance(Vec3::X) < 1e-5);
        assert!(way(heading_of_drag(Vec2::new(50.0, 0.0), Vec3::X)).distance(Vec3::Z) < 1e-5);
        // And a body's heading is the way it faces.
        assert!(heading_of(Quat::IDENTITY).abs() < 1e-6);
        assert!((heading_of(Quat::from_rotation_y(FRAC_PI_2)) - FRAC_PI_2).abs() < 1e-5);
        assert!(way(heading_of(Quat::from_rotation_y(2.5))).distance(Quat::from_rotation_y(2.5) * Vec3::NEG_Z) < 1e-5);
    }

    #[test]
    fn letting_go_uses_it_the_way_it_aimed_and_dragging_back_cancels() {
        let (dead, full, north, dt) = (40.0, 220.0, Vec3::NEG_Z, 1.0 / 60.0);
        let facing = PI;
        // Held and dragged east, past the dead zone: it aims east, and
        // goes east let go, whichever way you face.
        let mut hold = Hold::new(PointerId::Mouse, Utility::Fireball);
        hold.drag(Vec2::new(500.0, 300.0), dt, dead, full, north);
        assert!(hold.aim.is_none() && !hold.out);
        hold.drag(Vec2::new(530.0, 300.0), dt, dead, full, north);
        assert!(hold.aim.is_none(), "30 pixels is short of the dead zone");
        hold.drag(Vec2::new(600.0, 300.0), dt, dead, full, north);
        assert!(hold.out && way(hold.aim.unwrap()).distance(Vec3::X) < 1e-5);
        assert!(way(hold.let_go(facing).unwrap()).distance(Vec3::X) < 1e-5);
        // Dragged back to where it went down, it aims nowhere, and letting
        // go there cancels, however quick.
        hold.drag(Vec2::new(505.0, 302.0), dt, dead, full, north);
        assert!(hold.aim.is_none() && hold.out && hold.age < QUICK_TAP);
        assert_eq!(hold.let_go(facing), None);
        // A quick tap that never dragged goes the way you face; a long
        // press that never dragged is nothing.
        let mut tap = Hold::new(PointerId::Mouse, Utility::Builder);
        tap.drag(Vec2::new(500.0, 300.0), 0.1, dead, full, north);
        assert_eq!(tap.let_go(facing), Some(facing));
        tap.drag(Vec2::new(501.0, 300.0), 0.5, dead, full, north);
        assert_eq!(tap.let_go(facing), None);
    }

    #[test]
    fn a_stick_of_dynamite_is_thrown_as_far_as_the_finger_is_dragged_along_a_band_that_bends_to_a_ring() {
        let (dead, full, north, dt) = (40.0, 220.0, Vec3::NEG_Z, 1.0 / 60.0);
        // A quick tap that never dragged: a few metres, the way you face.
        let mut tap = Hold::new(PointerId::Mouse, Utility::Dynamite);
        tap.drag(Vec2::new(500.0, 300.0), 0.1, dead, full, north);
        assert_eq!((tap.let_go(1.0), tap.far()), (Some(1.0), DYNAMITE_TAP));
        // Dragged just past where it begins to aim: as near as one can be
        // thrown. Halfway out: halfway between. All the way, and past it:
        // as far as one can be.
        let mut hold = Hold::new(PointerId::Mouse, Utility::Dynamite);
        hold.drag(Vec2::new(500.0, 300.0), dt, dead, full, north);
        hold.drag(Vec2::new(500.0, 259.0), dt, dead, full, north);
        assert!(hold.aim.is_some() && (hold.far() - DYNAMITE_NEAREST).abs() < 0.1, "{}", hold.far());
        hold.drag(Vec2::new(500.0, 300.0 - 130.0), dt, dead, full, north);
        assert!((hold.far() - (DYNAMITE_NEAREST + DYNAMITE_FURTHEST) * 0.5).abs() < 1e-3, "{}", hold.far());
        hold.drag(Vec2::new(500.0, 300.0 - 220.0), dt, dead, full, north);
        assert!((hold.far() - DYNAMITE_FURTHEST).abs() < 1e-4);
        hold.drag(Vec2::new(500.0, -400.0), dt, dead, full, north);
        assert!((hold.far() - DYNAMITE_FURTHEST).abs() < 1e-4 && way(hold.let_go(0.0).unwrap()).distance(Vec3::NEG_Z) < 1e-5);
        // Its band is the arch of the throw, from the hand to the very
        // middle of the ring round where it comes down, whichever way it
        // is thrown and however far: up from the hand's height to as high
        // as the stick goes, and down to the ground the ring lies on.
        use roundtown_net::bridge_wars::DYNAMITE_AHEAD;
        let hand = DYNAMITE_HAND - range::HEIGHT;
        for far in [DYNAMITE_NEAREST, DYNAMITE_TAP, DYNAMITE_FURTHEST] {
            for heading in [0.0, FRAC_PI_2, -FRAC_PI_2, PI, 0.7] {
                let line = lob_arch(far, heading);
                assert_eq!(line.len(), DYNAMITE_BAND_PIECES + 1);
                assert!(line[0].distance(Vec3::new(0.0, hand, -DYNAMITE_AHEAD)) < 1e-4, "{:?}", line[0]);
                assert!(line[line.len() - 1].distance(Vec3::new(0.0, 0.0, -far)) < 1e-4, "it ends in the middle of the ring");
                let top = line.iter().map(|point| point.y).fold(0.0, f32::max);
                assert!(top > hand + 0.3 && top < 3.2, "it rises to {top}");
            }
        }
        // Thrown up the screen, north, or down it, it is a straight line
        // from above: the arch is seen in its height alone.
        for heading in [0.0, PI] {
            assert!(lob_arch(DYNAMITE_FURTHEST, heading).iter().all(|point| point.x.abs() < 1e-4));
        }
        // Thrown to the east, the top of the screen is on the left of the
        // aim, and the arch leans that way, by as much as the stick rises;
        // thrown to the west, on its right. Either way that is up the
        // screen, never down it.
        let east = lob_arch(DYNAMITE_FURTHEST, -FRAC_PI_2);
        let west = lob_arch(DYNAMITE_FURTHEST, FRAC_PI_2);
        let lean = east.iter().map(|point| -point.x).fold(0.0, f32::max);
        assert!(lean > 1.5 && lean < 2.6, "it leans {lean} m up the screen");
        assert!(east.iter().all(|point| point.x <= 1e-4) && west.iter().all(|point| point.x >= -1e-4));
        assert!(east.iter().zip(&west).all(|(a, b)| (a.x + b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4 && (a.z - b.z).abs() < 1e-4));
        // The band is a narrow one, and its sheets are built whole, each
        // corner as high as the arch is there.
        assert!(DYNAMITE_BAND < 1.0 && AIM_FULL > 3.0 * AIM_DEAD);
        let (fill, outline, rim) = range::arch(&east, DYNAMITE_BAND);
        for sheet in [&fill, &outline, &rim] {
            assert!(sheet.count_vertices() > 8 && sheet.indices().is_some_and(|indices| indices.len() >= 24));
        }
        let corners = fill.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|corners| corners.as_float3()).expect("corners");
        let highest = corners.iter().map(|corner| corner[1]).fold(0.0, f32::max);
        let top = east.iter().map(|point| point.y).fold(0.0, f32::max);
        assert!((highest - top).abs() < 1e-4, "{highest} against {top}");
        let (fill, outline, rim) = range::arch(&[], DYNAMITE_BAND);
        assert!([fill, outline, rim].iter().all(|sheet| sheet.count_vertices() == 0));
        // The cross in the ring's middle is small beside the ring, and its
        // two strokes are whole.
        let (cross, round) = range::cross(LANDING_CROSS.0, LANDING_CROSS.1);
        assert!(LANDING_CROSS.0 < 0.25 * DYNAMITE_RADIUS && LANDING_CROSS.1 < 0.25 * LANDING_CROSS.0);
        assert_eq!(cross.indices().map(|indices| indices.len()), Some(36));
        assert!(round.count_vertices() == 24);
    }

    #[test]
    fn a_drink_is_stopped_by_a_press_anywhere_but_on_its_own_button() {
        // The potion at your mouth is on the third button.
        let own = Some(2);
        // Nothing pressed: it is drunk on.
        assert!(!pressed_elsewhere(&[], false, &[], own));
        // Its own button pressed again, by a finger or the mouse: nothing.
        assert!(!pressed_elsewhere(&[7], false, &[(2, PointerId::Touch(7))], own));
        assert!(!pressed_elsewhere(&[], true, &[(2, PointerId::Mouse)], own));
        // A finger put down on the stick, the jump button, the sword or
        // the world, none of which is a button of these: stopped.
        assert!(pressed_elsewhere(&[7], false, &[], own));
        assert!(pressed_elsewhere(&[], true, &[], own));
        // On another of the buttons: stopped (and that button's press is
        // its own to take).
        assert!(pressed_elsewhere(&[7], false, &[(1, PointerId::Touch(7))], own));
        // Two fingers down in one frame, one on its own button and one
        // elsewhere: stopped.
        assert!(pressed_elsewhere(&[7, 9], false, &[(2, PointerId::Touch(7))], own));
        // Another finger's press on its own button does not excuse this
        // one's elsewhere.
        assert!(pressed_elsewhere(&[9], false, &[(2, PointerId::Touch(7))], own));
        // With no button of its own any more, any press is elsewhere.
        assert!(pressed_elsewhere(&[7], false, &[(2, PointerId::Touch(7))], None));
    }

    #[test]
    fn the_ring_shrinks_to_your_feet_as_the_drink_runs_out_and_the_words_over_you_count_down() {
        // From well out round you to just outside your own width, evenly.
        assert!((ring_radius(DRINK_SECS) - DRINK_RING_FROM).abs() < 1e-5);
        assert!((ring_radius(0.0) - DRINK_RING_TO).abs() < 1e-5);
        assert!((ring_radius(DRINK_SECS * 0.5) - (DRINK_RING_FROM + DRINK_RING_TO) * 0.5).abs() < 1e-5);
        assert!(ring_radius(DRINK_SECS * 2.0) <= DRINK_RING_FROM && ring_radius(-1.0) >= DRINK_RING_TO);
        assert!(DRINK_RING_TO > PLAYER_RADIUS && DRINK_RING_FROM > 4.0 * PLAYER_RADIUS);
        // "Invisible (30s)" down to "Invisible (1s)", in whole seconds.
        assert_eq!(unseen_line(29.2), "Invisible (30s)");
        assert_eq!(unseen_line(0.4), "Invisible (1s)");
        // The leap potion's time is over its own button, as the others'.
        let kit = roundtown_net::Kit {
            leap_until: 90,
            ..Default::default()
        }
        .holding(Utility::Fireball, 1)
        .holding(Utility::Leap, 0);
        assert_eq!([0, 1, 2].map(|slot| lasts_until(&kit, slot)), [0, 90, 0]);
        assert_eq!(timer_text(f32::from(lasts_until(&kit, 1)) - 60.5), "30s");
    }

    #[test]
    fn the_time_over_the_button_counts_whole_seconds_down_to_nothing() {
        assert_eq!(timer_text(45.0), "45s");
        assert_eq!(timer_text(44.2), "45s");
        assert_eq!(timer_text(0.4), "1s");
        assert_eq!(timer_text(0.0), "");
        assert_eq!(timer_text(-200.0), "");
        // The bands are narrow and long: the fireball's as far as it
        // flies and as wide as it reaches either side of its way (wider
        // since 2026-11-30, still a fraction of its length), the builder's
        // as wide as its bridge.
        assert!(FIREBALL_BAND < 1.6 && FIREBALL_AHEAD + FIREBALL_RANGE > 8.0 * FIREBALL_BAND);
        assert!((BUILDER_BAND - 2.726 * 1.1).abs() < 1e-3);
    }

    #[test]
    fn a_button_has_the_marks_on_its_rim_while_what_is_on_it_is_aimed_and_not_while_it_is_drunk() {
        use roundtown_net::{Kit, Stack};
        // Every kind of thing, on each button in turn: marked if it is
        // held and dragged, plain if it is pressed.
        for utility in Utility::ALL {
            for slot in 0..UTILITY_SLOTS {
                let mut kit = Kit::default();
                kit.slots[slot] = Some(Stack { utility, count: 1 });
                assert_eq!(ticked(&kit, slot), utility.aimed(), "{utility:?} on button {slot}");
                // Never another button's marks.
                assert!((0..UTILITY_SLOTS).filter(|&other| other != slot).all(|other| !ticked(&kit, other)));
            }
        }
        // The five held and dragged, as Hajun's file has them, and the
        // four potions pressed; and of the Black Market's (since
        // 2026-12-13) the Ground Slam, the Sleep Dart and the Graveyard
        // held and dragged, the rest pressed or drunk.
        let aimed: Vec<Utility> = Utility::ALL.into_iter().filter(|utility| utility.aimed()).collect();
        assert_eq!(
            aimed,
            [
                Utility::Fireball,
                Utility::Builder,
                Utility::Dynamite,
                Utility::Snare,
                Utility::Sentry,
                Utility::Slam,
                Utility::Dart,
                Utility::Graveyard,
            ]
        );
        // What is pressed asks at the press, a Lucky Box by its own
        // button, and what is waited for as its wait runs out; nothing
        // else asks so.
        for utility in Utility::ALL {
            assert_eq!(pressed_use(utility, 3).is_some(), utility.pressed() || utility.waited(), "{utility:?}");
        }
        assert_eq!(pressed_use(Utility::Grip, 3), Some(roundtown_net::Use::Grip));
        assert_eq!(pressed_use(Utility::LuckyBox, 3), Some(roundtown_net::Use::LuckyBox { slot: 3 }));
        // The two thrown to come down somewhere are aimed along the arch,
        // in colours of their own, and so is the dart along its band.
        assert!(lobbed(Utility::Slam) && lobbed(Utility::Graveyard) && !lobbed(Utility::Dart));
        assert!([Utility::Slam, Utility::Dart, Utility::Graveyard].into_iter().all(|utility| black_aim(utility).is_some()));
        assert!(black_aim(Utility::Fireball).is_none());
        // None on an empty button, and a potion's button keeps none while
        // what was drunk still lasts with none left.
        assert!(!(0..UTILITY_SLOTS).any(|slot| ticked(&Kit::default(), slot)));
        let mut kit = Kit::default();
        kit.slots[0] = Some(Stack { utility: Utility::Speed, count: 0 });
        assert!(!ticked(&kit, 0));
        // A Graveyard's button kept with none left while its zombies stand
        // (since 2026-12-15): no triangles, dragged nowhere; but its time
        // stands lifted over where the top one is, as with one left, so
        // that it does not drop as the last is thrown; and a potion's time
        // is where it was.
        kit.slots[1] = Some(Stack { utility: Utility::Graveyard, count: 1 });
        kit.slots[2] = Some(Stack { utility: Utility::Graveyard, count: 0 });
        assert!(ticked(&kit, 1) && !ticked(&kit, 2));
        assert_eq!([0, 1, 2, 3].map(|slot| timer_lifted(&kit, slot)), [false, hud::AIM_ARROWS, hud::AIM_ARROWS, false]);
        assert_eq!(hud::timer_bottom(false), Val::Percent(104.0));
        let Val::VMin(lifted) = hud::timer_bottom(true) else {
            panic!("lifted in shares of the short side");
        };
        // Over the triangle's tip: the button (14), out of its rim and the
        // gap (4 px of 1,080) and the triangle's height (10 px).
        assert!((lifted - (hud::ACTION_BUTTON - 0.3 + 14.0 / 10.8)).abs() < 1e-3, "{lifted}");
    }

    #[test]
    fn the_four_more_buttons_show_while_filled_or_the_dots_are_on_and_each_potion_times_its_own() {
        use roundtown_net::Kit;
        // A button is there with something on it, and not with nothing,
        // the second button like the four more; the dots, were there any
        // to press, would show the empty ones too, and never put away
        // what you hold.
        for slot in 0..UTILITY_SLOTS {
            assert!(slot_shown(slot, true, false) && slot_shown(slot, true, true));
            assert!(slot_shown(slot, false, true));
            assert_eq!(slot_shown(slot, false, false), SECOND_ALWAYS && slot == 0, "an empty button is not shown");
        }
        // A key to each button, Q the second button's as it was, and no
        // key two buttons'.
        assert!(SLOT_KEYS[0].contains(&KeyCode::KeyQ));
        let keys: Vec<KeyCode> = SLOT_KEYS.iter().flat_map(|keys| keys.iter().copied()).collect();
        assert!(keys.iter().enumerate().all(|(at, key)| !keys[..at].contains(key)));
        // Fireballs, then a speed potion, then an invisibility potion:
        // three buttons in that order; each potion's time is over its own
        // button, and a fireball's has none.
        let kit = Kit {
            fast_until: 70,
            unseen_until: 55,
            ..Kit::default()
        }
        .holding(Utility::Fireball, 2)
        .holding(Utility::Speed, 0)
        .holding(Utility::Invisibility, 1);
        assert_eq!(on_slot(&kit, 1), Some(Stack { utility: Utility::Speed, count: 0 }));
        assert_eq!((on_slot(&kit, 3), on_slot(&kit, UTILITY_SLOTS)), (None, None));
        assert_eq!([0, 1, 2, 3, 4].map(|slot| lasts_until(&kit, slot)), [0, 70, 55, 0, 0]);
    }

    /// Ground round `middle`, `radius` across the ground, and the void
    /// everywhere else.
    fn round(middle: Vec2, radius: f32) -> impl Fn(Vec2) -> bool {
        move |at: Vec2| at.distance(middle) <= radius
    }

    /// Where something thrown from `feet`, along `heading` and `far` off,
    /// comes down, across the ground.
    fn down(feet: Vec2, (heading, far): (f32, f32)) -> Vec2 {
        feet + way(heading).xz() * far
    }

    /// Whether there is ground at `at` and [`TAP_FOOTING`] each way round
    /// it, by `ground`.
    fn footed(ground: &impl Fn(Vec2) -> bool, at: Vec2) -> bool {
        [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().all(|&way| ground(at + way * TAP_FOOTING))
    }

    /// A round island of triangles, `radius` round `middle`, its top a
    /// quarter of a metre up, as Bridge Wars' land is.
    fn island_of(middle: Vec2, radius: f32) -> Island {
        let at = |angle: f32| Vec3::new(middle.x + angle.cos() * radius, 0.25, middle.y + angle.sin() * radius);
        let centre = Vec3::new(middle.x, 0.25, middle.y);
        let tau = std::f32::consts::TAU;
        let corners: Vec<[Vec3; 3]> =
            (0..64).map(|k| [centre, at((k + 1) as f32 * tau / 64.0), at(k as f32 * tau / 64.0)]).collect();
        Island::of_parts(&[corners.as_slice()])
    }

    #[test]
    fn a_tap_at_the_rim_comes_down_on_ground_the_nearest_to_where_it_would_have() {
        // An island 12 m round, its rim through the middle of the map, and
        // north of that the void: you stand 0.3 m in from the rim, facing
        // out over it, north.
        let ground = round(Vec2::new(0.0, 12.0), 12.0);
        let feet = Vec2::new(0.0, 0.3);
        let missed = down(feet, (0.0, DYNAMITE_TAP));
        assert!(!ground(missed), "a tap as it was would have come down in the void");
        let (heading, far) = grounded_tap(feet, 0.0, &ground).expect("ground within reach");
        let at = down(feet, (heading, far));
        assert!((DYNAMITE_NEAREST..=DYNAMITE_FURTHEST).contains(&far), "{far}");
        assert!(footed(&ground, at), "{at} has ground all round it");
        // Nothing on the way you face, back toward you or on, has ground:
        // so it is turned, as little as is nearest.
        assert!(heading.abs() > 0.0);
        // And no spot with ground all round it within reach is nearer to
        // where it would have come down by more than the search's grain.
        let nearest = (0..720)
            .flat_map(|turn| (0..=150).map(move |step| (turn as f32 * TAU / 720.0, DYNAMITE_NEAREST + step as f32 * 0.05)))
            .map(|throw| down(feet, throw))
            .filter(|&spot| footed(&ground, spot))
            .map(|spot| spot.distance(missed))
            .fold(f32::INFINITY, f32::min);
        assert!(at.distance(missed) <= nearest + 0.6, "{} against {nearest}", at.distance(missed));
    }

    #[test]
    fn a_tap_on_ground_is_as_it_was_and_along_the_way_you_face_it_comes_back_toward_you_first() {
        // Ground all round: where a tap has always thrown it.
        assert_eq!(grounded_tap(Vec2::ZERO, 1.0, |_| true), Some((1.0, DYNAMITE_TAP)));
        // Ground ahead of you, north, from 2.5 to 3.5 m and from 6 to 7 m,
        // and the void between: back toward you comes first, as far out
        // as there is ground half a metre either side.
        let strips = |at: Vec2| at.x.abs() < 5.0 && ((-3.5..=-2.5).contains(&at.y) || (-7.0..=-6.0).contains(&at.y));
        assert_eq!(grounded_tap(Vec2::ZERO, 0.0, strips), Some((0.0, 3.0)));
        // With nothing nearer you than 6 m, on from there.
        let far_strip = |at: Vec2| at.x.abs() < 5.0 && (-7.0..=-6.0).contains(&at.y);
        assert_eq!(grounded_tap(Vec2::ZERO, 0.0, far_strip), Some((0.0, 6.5)));
    }

    #[test]
    fn with_no_ground_within_reach_a_tap_throws_nothing_and_spends_nothing() {
        assert_eq!(grounded_tap(Vec2::ZERO, 0.0, |_| false), None);
        // Stood on a pillar 2.4 m across, with the void 10 m all round it.
        assert_eq!(grounded_tap(Vec2::ZERO, 0.0, round(Vec2::ZERO, 1.2)), None);
        // Ground just out of reach, 10.6 m off and more, is none.
        assert_eq!(grounded_tap(Vec2::ZERO, 0.0, |at: Vec2| at.length() >= 10.6), None);
        // And so a quick tap of any of the five on an island that is there
        // to look at: not thrown, and so none of it is spent (`throw`,
        // which spends it, is never asked).
        let pillar = island_of(Vec2::ZERO, 1.2);
        let venue = Venue::Arena(roundtown_net::ArenaMap::Town);
        let feet = Vec3::new(0.0, 0.25, 0.0);
        for utility in [Utility::Sentry, Utility::Snare, Utility::Dynamite, Utility::Slam, Utility::Graveyard] {
            let mut hold = Hold::new(PointerId::Mouse, utility);
            hold.drag(Vec2::new(500.0, 300.0), 1.0 / 60.0, 40.0, 220.0, Vec3::NEG_Z);
            assert_eq!(hold.thrown(0.0, feet, Some(&pillar), venue), None, "{utility:?}");
        }
    }

    #[test]
    fn a_drag_goes_where_it_is_aimed_and_only_what_comes_down_somewhere_is_moved() {
        // Stood at the rim of an island facing out over the void.
        let island = island_of(Vec2::new(0.0, 12.0), 12.0);
        let venue = Venue::Arena(roundtown_net::ArenaMap::Town);
        let feet = Vec3::new(0.0, 0.25, 0.3);
        let (dead, full, north, dt) = (40.0, 220.0, Vec3::NEG_Z, 1.0 / 60.0);
        for utility in [Utility::Sentry, Utility::Snare, Utility::Dynamite, Utility::Slam, Utility::Graveyard] {
            // Dragged up the screen, north, out over the void, 150 pixels
            // of the 180 past the dead zone: it goes where it is aimed, into
            // the void.
            let mut hold = Hold::new(PointerId::Mouse, utility);
            hold.drag(Vec2::new(500.0, 300.0), dt, dead, full, north);
            hold.drag(Vec2::new(500.0, 150.0), dt, dead, full, north);
            let (heading, far) = hold.thrown(0.0, feet, Some(&island), venue).expect("aimed");
            let wanted = DYNAMITE_NEAREST + (DYNAMITE_FURTHEST - DYNAMITE_NEAREST) * (110.0 / 180.0);
            assert!(way(heading).distance(Vec3::NEG_Z) < 1e-5 && (far - wanted).abs() < 1e-4, "{utility:?}: {heading} {far}");
            assert!(island.floor(down(feet.xz(), (heading, far)), 2.0).is_none(), "{utility:?}");
            // Tapped, on ground, wherever you face.
            for facing in [0.0, 0.4, -1.0] {
                let mut hold = Hold::new(PointerId::Mouse, utility);
                hold.drag(Vec2::new(500.0, 300.0), dt, dead, full, north);
                let (heading, far) = hold.thrown(facing, feet, Some(&island), venue).expect("ground");
                let at = down(feet.xz(), (heading, far));
                assert!(island.floor(at, 2.0).is_some(), "{utility:?} facing {facing} at {at}");
            }
            // By its key, as by a tap: on ground too (`buttons` asks
            // `landing` with a tap's distance).
            let (heading, far) = landing(utility, true, 0.0, DYNAMITE_TAP, feet, Some(&island), venue).expect("ground");
            assert!(island.floor(down(feet.xz(), (heading, far)), 2.0).is_some(), "{utility:?}");
        }
        // What is not thrown to come down somewhere goes the way you face,
        // tapped or not: a fireball, a builder, a dart.
        for utility in [Utility::Fireball, Utility::Builder, Utility::Dart] {
            assert_eq!(landing(utility, true, 0.0, DYNAMITE_TAP, feet, Some(&island), venue), Some((0.0, DYNAMITE_TAP)));
        }
        // And with no island to look at, a tap is as it was.
        assert_eq!(landing(Utility::Sentry, true, 0.0, DYNAMITE_TAP, feet, None, venue), Some((0.0, DYNAMITE_TAP)));
    }

    #[test]
    fn lava_is_no_ground_to_come_down_on_and_the_land_in_it_is() {
        let volcano = roundtown_net::Layout::VOLCANO;
        let lava = volcano.lava.expect("the volcano's lava");
        let inside = Vec2::new(lava.radius * 0.5, 0.0);
        // The floor of the pit under the lava, and the void: none.
        assert!(!firm_ground(Some(lava.top - 5.5), Some(&volcano), inside));
        assert!(!firm_ground(None, Some(&volcano), inside));
        // The land standing up out of it, the ring, a pillar, the island
        // in it: ground.
        assert!(firm_ground(Some(0.25), Some(&volcano), inside));
        // Out of its reach, or on a map with none, any floor is ground.
        assert!(firm_ground(Some(lava.top - 5.5), Some(&volcano), Vec2::new(lava.radius + 1.0, 0.0)));
        assert!(firm_ground(Some(-20.0), Some(&roundtown_net::Layout::TOWN), inside));
        assert!(firm_ground(Some(-20.0), None, inside));
        assert_eq!(layout_of(Venue::Arena(roundtown_net::ArenaMap::Volcano)).map(|layout| layout.map), Some(roundtown_net::ArenaMap::Volcano));
        assert!(layout_of(Venue::BridgeRace).is_none());
    }
}
