//! The car you drive yourself (Hajun, 2026-11-05: "add this car1.glb model
//! in the asset folder into the game as a user spawnable ... make the emote
//! button to be a toggle on/off switch for car. when on, the player model
//! disappears and u are suddenly now a 'car'"). Press the face among the
//! buttons round the jump button, or C on desktop, and your body is gone
//! and you are the car, Hajun's `car1.glb` ([`CARS`]), where you stood,
//! facing the way you faced; press it again and you are back on your feet
//! where the car was ([`toggle`]).
//!
//! **The camera is behind the car, since 2026-11-29** (Hajun: "i dont like
//! how when u ride a car, its top down so u cant see where ur heading
//! towards. change that camera from top down camera to like semi front
//! facing natural view and do the smooth camera auto follow thing that we
//! already have so u dont need to move the cam when rotating, but allow
//! freecam"). Getting in, it stands `behind` out behind the car, looking
//! `behind_tilt` down (`OrbitCamera::behind_the_car`), and it rides round
//! with the car as the car turns, behind the way it is heading
//! ([`Drive::ahead`], `crate::ride_the_car`). A finger, or the mouse with
//! the cursor taken, turns it to look about, and a pinch or the wheel zooms
//! it, between `behind_nearest` and `behind_furthest`, never into your
//! eyes; left alone a second and a half, as walking's camera waits, it
//! comes back round behind the car, and a double tap swings it there.
//! **So the stick drives by the car, not the screen**: its up is
//! [`Drive::ahead`], where the camera stands left alone, so that looking
//! about turns nothing of the car, and a stick held to one side turns the
//! car round and round as the camera comes round after it; and pulled
//! back, past `backs_from` round from its up, it backs the car, its tail
//! toward the stick ([`read_stick`]), where held behind the car it would
//! have turned it round and round for ever, the camera coming round after
//! it. From 2026-11-05 until then the camera was fixed straight down over
//! the car, `overhead` up, zoomed between `overhead_nearest` and
//! `overhead_furthest`, and nothing turned it (Hajun: "the camera gets
//! fixed as top down (can still zoom in/out, but no auto follow
//! rotate/direction/ no panning. its fixed just follow the car's plane
//! position no rotation.)"; `OrbitCamera::overhead`): the top of the
//! screen the way the camera was looking along the ground as you got in,
//! and the stick's up that way. Turned off, not taken out ([`OVERHEAD`]).
//!
//! The car drives as a car does ([`Drive::go`]): its front wheels steer and
//! its back wheels follow them, so it goes round at the radius its steering
//! gives, `tightest` at a crawl and wider the faster it goes, never on the
//! spot. The stick says which way to go, and how hard: the car steers
//! toward it the shorter way round, so that over the car, pushed behind it,
//! it turned round in a circle (Hajun: "there is a pivot so when ur going
//! forward and then u turn the joystick the other way, you will 'turn' like
//! a real car in the closer direction so that it goes towards that
//! direction"). The fist held, or F, is the reverse: the car slows, and
//! backs away as fast as it boosts, straight back with the stick let go or
//! held where the nose points, and with the stick to one side its nose
//! comes round toward the stick as it backs, as a real car's does with
//! the wheel turned the other way (Hajun, that evening: "when u press the
//! reverse button without touching joystick, it should do a straight
//! reverse backward ... when reversing, the direction of the joystick
//! should be opposite ... it should just deaccellerate and then wheels
//! start towards rotating the other way. so straight back. so its like
//! real reverse"; for an hour it backed toward where the stick pointed,
//! so that held where you were driving it swung round). The jump button
//! held, or Space, is the boost: the car goes `boost` rather than
//! `cruise`, and goes without the stick, straight on (Hajun: "similar
//! to rocket league's car boosting - it just makes ur car faster, but u
//! dont need to press this to move it still goes when u just do the
//! joystick"). The stick let go, it brakes to a stop.
//!
//! The car is your own body, moved by the car ([`crate::Intent::pace`]): it
//! bumps into the island, the buses and everyone as you do, steps up what
//! you step up, and never goes down anything it could not drive back up,
//! into the pond or off the edge of the town into the sea
//! (`crate::strands`); and its nose and tail, which reach far past your
//! body, stop at anything taller than a kerb ([`settle`]), so that it does
//! not drive its front into a house before its middle meets the wall.
//! The car's wheels turn as it rolls and its front ones as it steers
//! (`car::hang_wheels`).
//!
//! **Online, everyone else in your channel of the town sees the car**
//! (since 2026-11-21; Hajun: "the car only shows to yourself, not to other
//! players"; until then they saw your body go where the car went, legs
//! walking). All that goes over the network for it is that you are in it,
//! or out of it (`roundtown_net::Ask::Drive`, as you get in or out, and on
//! coming online in it), which the server tells the rest of your channel
//! (`Tell::Channel`, `lobby::Channel`). Your body is sent as it always was,
//! where the car is and facing the way it faces, and the server lets a body
//! go as fast as the car boosts (`roundtown_net::cars::DRIVEN_TOP_SPEED`).
//! Whoever is said to be in theirs is drawn as the car where their body is,
//! and their body not ([`their_cars`], [`InCar`]): its wheels roll as far
//! as it goes, and are not turned, how it steers not being sent.
//!
//! **Every number of how it goes is in `assets/ui.ron`, under `car`**
//! ([`Car`], since 2026-11-06; Hajun: "put all the constants related to
//! the car in the ron file. like related to movement. so the turning, the
//! boost/reverse, acc/speed, multipliers, etc. i want to modify the
//! numbers by myself while playing on pc"; until then constants here, my
//! numbers, which the file starts from): the speeds, how fast it gains and
//! loses them, how tightly it turns and how its steering answers the
//! stick, the camera behind it (or over it), and how its nose and tail feel
//! for walls. [`steer`] and [`settle`] read the file as it stands every
//! frame (`ui()`, a handle), so a save on desktop changes the car at once,
//! and the camera goes to its new distance and tilt while you drive
//! ([`retune`]). A phone drives by what the file said when its app was
//! built.
//!
//! **The gift button held, or G, is the gun** ([`shoot`], [`fly`], since
//! the same day; Hajun: "make the gift icon, while riding a car, so that it
//! shoots small fast spherical bullets out of the front of the car while
//! pressed at semifast intervals that disappear after a certain defined
//! distance range from initial starting point"): in the car, a bullet out
//! of its nose as the button goes down and then one every `bullet_every`
//! seconds, each a lit yellow ball of `bullet_radius`, going
//! `bullet_speed` level the way the car faces, and gone once
//! `bullet_range` from where it was fired; the four in the file with the
//! rest. A bullet hits nothing, and nothing of it goes over the network.
//! **Turned off since 2026-11-15** ([`GUN`]): the gift went from the town's
//! buttons the night before (`hud::GIFT`), which left the gun G on desktop
//! and nothing on a phone, and Hajun, told so: "ye u can remove the car's
//! gun feature". All of it is still here, its numbers in the file and its
//! tests too, and that one word puts it back.
//!
//! **There are 23 cars** ([`CARS`], since 2026-11-25; Hajun: "add all the
//! new cars in assets/cars to the itemshop"): the red sports car everyone
//! begins with, `car1.glb`, which is the `italia` of a pack of low-poly
//! cars made 1.25 times as big, and the pack's other 22 made the same size
//! (`assets/cars`, `blender/scale_pack_cars.py`), each sold in the bag's
//! shop at its rarity (`roundtown_net::bag::THINGS`). You get into the one
//! tapped in your bag ([`CarPressed`]); C on desktop, into the one you
//! were last in, or the first you own ([`YourCar`]). Each goes by the
//! file's numbers made faster or slower by its rarity (the file's
//! `speed` and `pickup`, `Car::of`; Hajun: "make rare cars be slow and
//! slow accel ... yang even faster"), and its shape is read off its own
//! model, so a long car turns wider. The models of the cars you own are
//! loaded as you come to own them ([`Garage`]), for the one you tap to be
//! there at once. **Everyone else in your channel sees the car you are in**:
//! which, the server is told as you get in (`Ask::Car`, before
//! `Ask::Drive`) and tells everyone whose app asked (`Ask::Cars`,
//! `Tell::Cars`, [`TheirCars`]); an app from before says none, and is seen
//! in the red sports car, as it sees everyone.
//!
//! **Anyone can ride in the car you drive** (since 2026-12-03, Hajun:
//! "make it so anyone can ride the car you are riding with a proximity
//! indicator so u ride together for the lobby"; `passenger`): whoever
//! rides in someone else's car is in a car to everything but what drives
//! one ([`Driving::in_a_car`], [`Lift`]).

use std::f32::consts::TAU;

use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAsset, WorldInstanceReady};
use bevy_replicon::prelude::Remote;
use roundtown_net::{Ask, Member, Seated, Tell};

use crate::bag::Bag;
use crate::car::{self, Turns, WheelPart};
use crate::island::{self, Islands, Venue};
use crate::lobby::Channel;
use crate::net::Online;
use crate::ui::{Car, UiChanged, ui};
use crate::{
    CloseUp, Decks, Intent, OrbitCamera, Player, STICK_DEADZONE, ThirdPersonCamera, TouchControls, View,
    camera_ahead, decks_on, hud,
};

/// One of the cars there are ([`CARS`]): what the bag has it by
/// (`roundtown_net::bag::THINGS`, a vehicle), its model and its picture in
/// the bag's shop, under `assets/`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct CarDef {
    pub kind: &'static str,
    pub model: &'static str,
    pub picture: &'static str,
}

/// One of the pack's cars, by its name: `assets/cars/<name>.glb`, and its
/// picture beside it.
macro_rules! pack {
    ($kind:literal) => {
        CarDef {
            kind: $kind,
            model: concat!("cars/", $kind, ".glb"),
            picture: concat!("cars/", $kind, ".png"),
        }
    };
}

/// Every car there is, in the order of the things there are: Hajun's red
/// sports car, `car1.glb`, a red sports car 6.5 m long and 3.1 m wide on
/// four wheels, facing Blender's front, with 3.84 m between its axles (the
/// pack's `italia`, 1.25 times as big, whose picture it has); and the
/// pack's other 22, the same size.
pub(crate) const CARS: &[CarDef] = &[
    CarDef {
        kind: roundtown_net::bag::CAR,
        model: "car1.glb",
        picture: "cars/italia.png",
    },
    pack!("gen"),
    pack!("sedan"),
    pack!("van"),
    pack!("coupe"),
    pack!("suv"),
    pack!("jeep"),
    pack!("mobil"),
    pack!("police"),
    pack!("rally"),
    pack!("tronco"),
    pack!("armor"),
    pack!("cilo"),
    pack!("kamaro"),
    pack!("ponche"),
    pack!("ghini"),
    pack!("lamb"),
    pack!("poly"),
    pack!("sportrs"),
    pack!("chiron"),
    pack!("fenyr"),
    pack!("imola"),
    pack!("yang"),
];

/// The car that goes by `kind`, or, for one this app has no model of, the
/// red sports car.
pub(crate) fn car_def(kind: &str) -> &'static CarDef {
    CARS.iter().find(|car| car.kind == kind).unwrap_or(&CARS[0])
}

/// The car's numbers as the file has them now (`assets/ui.ron`, `car`).
fn tuning() -> Car {
    ui().car
}

/// The numbers a car of `kind` goes by: the file's, made faster or slower
/// by its rarity (`Car::of`).
fn tuning_of(kind: &str) -> Car {
    let rarity = roundtown_net::bag::thing(kind).map_or(roundtown_net::bag::Rarity::Mythic, |thing| thing.rarity);
    tuning().of(rarity)
}

/// The car's shape, read off its model once it has spawned ([`read_my_car`])
/// and, until then, the model's own numbers.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shape {
    /// Which way its front faces, in its own space, across the ground.
    front: Vec2,
    /// How high the lowest of it is, in its own space: the bottoms of its
    /// wheels, which stand on the ground.
    lowest: f32,
    /// How far its nose reaches ahead of its origin, and its tail behind,
    /// along its front.
    ahead: f32,
    behind: f32,
    half_width: f32,
    /// How far apart its front and back wheels are.
    base: f32,
    /// How far behind its origin its back wheels are: it turns about them.
    rear: f32,
    /// How high its roof is, in its own space.
    top: f32,
}

impl Shape {
    /// Where `at`, a place in the world, is in the space of a car of this
    /// shape standing as `car` does: how far ahead of its origin, along its
    /// front, and how far across.
    fn within(&self, car: &Transform, at: Vec3) -> Vec2 {
        let local = (car.rotation.inverse() * (at - car.translation)).xz();
        Vec2::new(local.dot(self.front), local.dot(self.front.perp()))
    }

    /// Where the place `along` ahead of its origin and `across` it is in
    /// the world, on the ground the car stands on.
    fn out_of(&self, car: &Transform, along: f32, across: f32) -> Vec3 {
        let local = self.front * along + self.front.perp() * across;
        car.translation + car.rotation * Vec3::new(local.x, self.lowest, local.y)
    }

    /// How far `at` is from the edge of a car of this shape standing as
    /// `car` does, along the ground: nothing, over it.
    pub(crate) fn off_the_edge(&self, car: &Transform, at: Vec3) -> f32 {
        let place = self.within(car, at);
        let along = (place.x - self.ahead).max(-self.behind - place.x).max(0.0);
        let across = (place.y.abs() - self.half_width).max(0.0);
        along.hypot(across)
    }

    /// How high in the world the roof of a car of this shape standing as
    /// `car` does is: what stands over the car stands over that
    /// (`passenger`).
    pub(crate) fn roof(&self, car: &Transform) -> f32 {
        car.translation.y + self.top
    }

    /// This shape with its roof at another height, as the pack's cars
    /// have theirs from 1.48 m (`sportrs`) to 2.67 (`tronco`).
    #[cfg(test)]
    pub(crate) fn as_high_as(self, top: f32) -> Self {
        Self { top, ..self }
    }

    /// The places beside the car to get out of it to, each `clear` of its
    /// side, on the ground it stands on: by its right side, by its left,
    /// behind it and ahead of it, in that order (`passenger`).
    pub(crate) fn beside(&self, car: &Transform, clear: f32) -> [Vec3; 4] {
        let mid = (self.ahead - self.behind) * 0.5;
        [
            self.out_of(car, mid, self.half_width + clear),
            self.out_of(car, mid, -self.half_width - clear),
            self.out_of(car, -self.behind - clear, 0.0),
            self.out_of(car, self.ahead + clear, 0.0),
        ]
    }
}

impl Default for Shape {
    /// `car1.glb` as Hajun exported it on 2026-11-05, to the centimetre (a
    /// test keeps it so).
    fn default() -> Self {
        Self {
            front: Vec2::NEG_Y,
            lowest: 0.0,
            ahead: 3.71,
            behind: 2.84,
            half_width: 1.56,
            base: 3.84,
            rear: 1.75,
            top: 1.67,
        }
    }
}

/// The car you drive: what its model hangs from, hidden until you get in.
#[derive(Component)]
pub(crate) struct MyCar;

/// Which car a car in the world is ([`CARS`]), yours or someone else's.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct CarKind(&'static str);

/// The car you are in, or were last in: the one C on desktop gets you into
/// again. The red sports car until you have got into another.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct YourCar(pub &'static str);

impl Default for YourCar {
    fn default() -> Self {
        Self(roundtown_net::bag::CAR)
    }
}

/// The models of the cars you own, loaded as you come to own them, so that
/// the one you get into is there at once ([`keep_the_garage`]).
#[derive(Resource, Default)]
struct Garage(Vec<(&'static str, Handle<WorldAsset>)>);

/// Which car each of the others in your channel of the town who are in
/// theirs is in, as the server says (`Tell::Cars`): whoever is not here is
/// in the red sports car. Nobody's offline.
#[derive(Resource, Default, PartialEq, Debug)]
pub(crate) struct TheirCars(std::collections::HashMap<u64, &'static str>);

/// Someone else's car, in your channel of the town online: the body it
/// carries, how far it has rolled, for its wheels, and where that body
/// stood when that was last counted.
#[derive(Component)]
pub(crate) struct TheirCar {
    pub(crate) body: Entity,
    rolled: f32,
    last: Vec3,
}

/// A body that is in its own car, someone else's: the car is drawn, and the
/// body is not (`island::show_where_i_am`).
#[derive(Component)]
pub(crate) struct InCar;

/// Into a car, or out of it: one of your cars tapped in your bag
/// (`bag::panel`), which it names; or the door pressed that stands by the
/// left of the screen while you are in it (`hud`), which names none. The
/// face button, until 2026-11-21.
#[derive(Message, Default)]
pub(crate) struct CarPressed(pub Option<&'static str>);

/// Whether you are in the car, and, in it, how it goes; and, since
/// 2026-12-03, whether you ride in the car someone else drives, and whose
/// ([`Lift`], `passenger`). Never both.
#[derive(Resource, Default)]
pub(crate) struct Driving(Option<Drive>, Option<Lift>);

/// Riding in the car someone else of your channel of the town drives
/// (`passenger`, since 2026-12-03): whose, by their `Member::id`; which way
/// it is heading, for the camera to stand behind; and how the camera was
/// before, to go back to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Lift {
    pub(crate) with: u64,
    pub(crate) ahead: Vec2,
    pub(crate) view: Option<View>,
}

impl Driving {
    /// Forgets how the camera was before the car had it, and says how it
    /// was: for a game of Bridge Wars, which fixes it over you itself and
    /// gives it back after (`arena`), so that getting out of the car there,
    /// as going there gets you out, does not put it back first. Of the car
    /// you drive, or of the one you ride in.
    pub(crate) fn take_view(&mut self) -> Option<View> {
        match (self.0.as_mut(), self.1.as_mut()) {
            (Some(drive), _) => drive.view.take(),
            (None, Some(lift)) => lift.view.take(),
            (None, None) => None,
        }
    }
}

impl Driving {
    /// In the car you drive.
    pub(crate) fn on(&self) -> bool {
        self.0.is_some()
    }

    /// In a car: the one you drive, or one someone else drives that you
    /// ride in ([`Lift`]). What the car puts away or stops, the bag, a
    /// punch, a seat, the edit mode, your body and your steps, it does for
    /// either.
    pub(crate) fn in_a_car(&self) -> bool {
        self.0.is_some() || self.1.is_some()
    }

    /// The car you ride in that someone else drives, if you do.
    pub(crate) fn lift(&self) -> Option<&Lift> {
        self.1.as_ref()
    }

    /// Into the car someone else drives, or, with `None`, out of it
    /// (`passenger`): never while you drive your own.
    pub(crate) fn ride(&mut self, lift: Option<Lift>) {
        self.1 = lift.filter(|_| self.0.is_none());
    }

    /// The way ahead in the car you ride in is `ahead` now: the way it
    /// faces, followed round as the way ahead in your own is ([`follow`],
    /// `passenger::carry`). Written only as it turns.
    pub(crate) fn heading(&mut self, ahead: Vec2) {
        if let Some(lift) = self.1.as_mut()
            && lift.ahead != ahead
        {
            lift.ahead = ahead;
        }
    }

    /// Which way is ahead in the car, for the camera to stand behind
    /// ([`Drive::ahead`]; the way the car you ride in faces, followed
    /// round the same); nothing out of it.
    pub(crate) fn ahead(&self) -> Option<Vec2> {
        self.0.as_ref().map(|drive| drive.ahead).or(self.1.map(|lift| lift.ahead))
    }

    /// How far the car you drive, of `shape`, reaches from you toward
    /// `toward` (one long, across the ground), as it faces now: its nose,
    /// its tail or a side; nothing out of it. Stood by your plot in it, you
    /// are stood that much further out (`net`, since 2026-12-06).
    pub(crate) fn reach(&self, shape: &Shape, toward: Vec2) -> f32 {
        let Some(drive) = self.0.as_ref() else {
            return 0.0;
        };
        let way = drive.way.normalize_or_zero();
        let along = way.dot(toward);
        (shape.ahead * along).max(-shape.behind * along) + shape.half_width * way.perp().dot(toward).abs()
    }

    /// In the car, or out of it: for the tests of what is otherwise in it
    /// (`hud`).
    #[cfg(test)]
    pub(crate) fn for_tests(on: bool) -> Self {
        Self(on.then(|| Drive::facing(Vec2::NEG_Y)), None)
    }

    /// Riding in someone else's car, for the tests of what that puts away.
    #[cfg(test)]
    pub(crate) fn riding_for_tests() -> Self {
        Self(
            None,
            Some(Lift {
                with: 7,
                ahead: Vec2::NEG_Y,
                view: None,
            }),
        )
    }
}

/// The car as it goes.
#[derive(Debug)]
struct Drive {
    /// Which way it faces, across the ground.
    way: Vec2,
    /// How fast it goes that way, in metres a second: less than nothing,
    /// reversing.
    speed: f32,
    /// How far its front wheels are turned from the way it faces, in
    /// radians, to the left.
    steer: f32,
    /// How far it has rolled, in metres, for its wheels: back, reversing.
    rolled: f32,
    /// Which way is ahead for the stick, across the ground: the way the car
    /// faces, followed round at the file's `follow` ([`follow`]), which the
    /// camera stands behind left alone (`crate::ride_the_car`). The stick's
    /// up drives that way ([`read_stick`]): held to one side, it turns the
    /// car round and round as the camera comes round after it, and looking
    /// about with the camera turns nothing of the car.
    ahead: Vec2,
    /// The camera as you had turned and zoomed it, to go back to.
    view: Option<View>,
    /// The island you got in on: sent anywhere else, you are out of it.
    venue: Option<Venue>,
    /// Where your body stood before this frame's move, and the move asked
    /// for, across the ground, to tell whether it was stopped short.
    from: Vec3,
    asked: Vec2,
}

impl Drive {
    /// Standing still, facing `way`.
    fn facing(way: Vec2) -> Self {
        Self {
            way,
            speed: 0.0,
            steer: 0.0,
            rolled: 0.0,
            ahead: way,
            view: None,
            venue: None,
            from: Vec3::ZERO,
            asked: Vec2::ZERO,
        }
    }

    /// Drives for `dt` seconds, by the file's numbers, `car`: toward
    /// `wanted`, if the stick is pushed, as hard as it is pushed,
    /// `strength`, from 0 to 1, or back from 0 to -1 with the stick pulled
    /// back to back the car ([`read_stick`]); boosted, or reversing. How
    /// far the car's origin goes across the ground.
    ///
    /// The speed goes toward what is asked: reversing, `reverse` back,
    /// whatever the stick says, braking first if it was going forward;
    /// boosted, `boost` forward whatever the stick says; otherwise `cruise`
    /// forward as hard as the stick is pushed, or back as hard as it is
    /// pulled, and with the stick let go, a stop. The stick says where the
    /// nose is to point, forward or back:
    /// the front wheels turn to bring it round toward the stick the shorter
    /// way, all the way at `full_lock_at` off it, and straight with the
    /// stick let go; no further than the speed allows ([`radius_at`]).
    /// Backing, that is the wheels turned the other way for the same stick,
    /// as a car reversing turns them: held where the nose points, the car
    /// backs straight. Then the car goes round as a car does: its back
    /// wheels roll the way it faces, and its origin, `shape.rear` ahead of
    /// them, swings with the turn; with the stick pushed, at the least as if
    /// creeping (`creep`), so that stopped against something it still comes
    /// round.
    #[allow(clippy::too_many_arguments)]
    fn go(
        &mut self,
        car: &Car,
        shape: &Shape,
        wanted: Option<Vec2>,
        strength: f32,
        boosting: bool,
        reversing: bool,
        dt: f32,
    ) -> Vec2 {
        let target = if reversing {
            -car.reverse
        } else if boosting {
            car.boost
        } else {
            car.cruise * strength
        };
        let faster = target.abs() > self.speed.abs() && target * self.speed >= 0.0;
        let rate = if !faster {
            car.brake
        } else if boosting || reversing {
            car.boost_accel
        } else {
            car.accel
        };
        self.speed += (target - self.speed).clamp(-rate * dt, rate * dt);

        let going = if self.speed < 0.0 || (self.speed == 0.0 && target < 0.0) { -1.0 } else { 1.0 };
        let lock = (shape.base / radius_at(car, self.speed)).atan();
        let full_lock_at = car.full_lock_at.to_radians();
        let steer_to = wanted.map_or(0.0, |way| {
            let off = left_of(self.way, way);
            going * (off / full_lock_at).clamp(-1.0, 1.0) * lock
        });
        let steer_rate = car.steer_rate.to_radians();
        self.steer += (steer_to - self.steer).clamp(-steer_rate * dt, steer_rate * dt);
        self.steer = self.steer.clamp(-lock, lock);

        let rolling = if wanted.is_some() { self.speed.abs().max(car.creep) * going } else { self.speed };
        let turning = rolling / shape.base * self.steer.tan();
        let step = self.speed * dt;
        self.rolled += step;
        let moved = self.way * step + left_of_way(self.way) * (turning * dt * shape.rear);
        self.way = turn_way(self.way, turning * dt);
        moved
    }
}

/// The tightest the car turns at `speed`, as the radius its back wheels go
/// round: `tightest` up to `easy_speed`, and wider in proportion from
/// there.
fn radius_at(car: &Car, speed: f32) -> f32 {
    car.tightest * (speed.abs() / car.easy_speed).max(1.0)
}

/// `way` turned `angle` radians to the left about the upright, as
/// `Quat::from_rotation_y` turns it.
fn turn_way(way: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    Vec2::new(way.x * cos + way.y * sin, way.y * cos - way.x * sin)
}

/// The way to the left of `way`, across the ground.
fn left_of_way(way: Vec2) -> Vec2 {
    Vec2::new(way.y, -way.x)
}

/// How far round to the left of `from` the way `to` is, in radians, from
/// half a turn to the right to half a turn to the left.
fn left_of(from: Vec2, to: Vec2) -> f32 {
    to.dot(left_of_way(from)).atan2(to.dot(from))
}

/// What the stick, or the keys, asks of the car ([`Drive::go`]): `push`,
/// its right and its up, as long as 1 pushed all the way, with its up the
/// way `ahead` across the ground, and the jump button held, `boosting`, or
/// the fist, `reversing`. Which way the nose is to come round to, how hard
/// (less than nothing, backing), and whether boosted or reversing.
///
/// Pushed up or out to a side, it drives the car round toward where it
/// points, the shorter way, as it always has. Pulled back further round
/// from its up than `backs_from` degrees (with the camera behind the car,
/// since 2026-11-29; `None` over it, [`OVERHEAD`]), it backs the car toward
/// where it points, the car's tail toward it and its nose the other way,
/// as a car backing with its wheels turned to that side goes: straight back
/// pulled straight back; as fast as the stick pushed up would take it
/// forward, or, with the jump button held as well, as fast as the fist
/// backs it, whatever the fist says. Held behind the car with the camera
/// coming round after it, it would otherwise turn the car round and round
/// for ever, its way round never reached. **My call**: a stick pulled back
/// backs the car in every driving game seen from behind.
fn read_stick(
    push: Vec2,
    ahead: Vec2,
    boosting: bool,
    reversing: bool,
    backs_from: Option<f32>,
) -> (Option<Vec2>, f32, bool, bool) {
    let right = Vec2::new(-ahead.y, ahead.x);
    let way = right * push.x + ahead * push.y;
    let strength = push.length().min(1.0);
    let backing = backs_from.is_some_and(|from| strength > 0.0 && push.y < from.to_radians().cos() * push.length());
    if backing {
        return ((-way).try_normalize(), -strength, false, reversing || boosting);
    }
    (way.try_normalize(), strength, boosting, reversing)
}

/// `ahead` followed round toward `way`, the way the car faces, for `dt`
/// seconds at `rate` of the angle left a second ([`Drive::ahead`]); there
/// to the last bit once within a ten-thousandth of a radian of it, so that
/// a car going straight on writes nothing more.
pub(crate) fn follow(ahead: Vec2, way: Vec2, rate: f32, dt: f32) -> Vec2 {
    let left = left_of(ahead, way) * (-rate * dt).exp();
    if left.abs() < 1e-4 { way } else { turn_way(way, -left) }
}

/// A bullet from the car's gun ([`shoot`]): where it was fired from, which
/// way it goes and how fast, and how far it goes before it is gone
/// ([`fly`]).
#[derive(Component)]
struct Bullet {
    from: Vec3,
    velocity: Vec3,
    range: f32,
}

impl Bullet {
    /// Where it is `dt` seconds on from `at`, or nothing once that is its
    /// range from where it was fired: level and straight, nothing slows it
    /// or pulls it down.
    fn flown(&self, at: Vec3, dt: f32) -> Option<Vec3> {
        let next = at + self.velocity * dt;
        (next.distance(self.from) < self.range).then_some(next)
    }
}

/// The gun: its beat, and what a bullet is made of, made once.
#[derive(Resource, Default)]
struct Gun {
    /// Seconds since it last fired, while the button has been held; nothing
    /// with the button up, so that the next press fires at once.
    since: Option<f32>,
    look: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
}

impl Gun {
    /// Whether to fire now, `dt` seconds on, with the button held and a
    /// bullet due every `every` seconds: at once as the button goes down,
    /// and then on the beat.
    fn fires(&mut self, dt: f32, every: f32) -> bool {
        let since = self.since.map(|since| since + dt);
        if since.is_some_and(|since| since < every) {
            self.since = since;
            return false;
        }
        self.since = Some(0.0);
        true
    }

    /// The button is up, or you are out of the car.
    fn let_go(&mut self) {
        self.since = None;
    }
}

/// Whether the car has its gun ([`shoot`], [`fly`]). Not since 2026-11-15
/// (Hajun: "ye u can remove the car's gun feature"): neither the gift
/// button, were it put back (`hud::GIFT`), nor G fires anything, and
/// nothing of it runs. The gun, its bullets, their numbers in
/// `assets/ui.ron` and their tests are all still here: this one word puts
/// it back.
const GUN: bool = false;

/// Whether the camera is fixed straight down over the car, as it was from
/// 2026-11-05 (`OrbitCamera::overhead`), with the stick going by the screen.
/// Not since 2026-11-29 (Hajun: "change that camera from top down camera to
/// like semi front facing natural view"): it is behind the car, riding
/// round with it (`OrbitCamera::behind_the_car`), and the stick goes by
/// the car ([`read_stick`]). All of the camera over the car is still here,
/// its numbers in `assets/ui.ron` too (`car.overhead`, `overhead_nearest`,
/// `overhead_furthest`): this one word puts it back.
pub(crate) const OVERHEAD: bool = false;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Driving>()
        .init_resource::<Gun>()
        .init_resource::<YourCar>()
        .init_resource::<Garage>()
        .init_resource::<TheirCars>()
        .add_message::<CarPressed>()
        .add_systems(Startup, spawn_my_car)
        .add_systems(
            Update,
            (
                keep_the_garage,
                toggle.before(crate::read_player_input).after(keep_the_garage),
                retune,
                say_so_on_coming_online,
                hear_their_cars,
                // Once everyone else's bodies are where they are this frame
                // (`net::smooth`, before it).
                their_cars.after(crate::move_bodies).after(hear_their_cars),
            ),
        );
    if GUN {
        // The gun fires from where the car has been put this frame, and
        // its bullets fly on from there.
        app.add_systems(Update, (shoot.after(place), fly.after(shoot)));
    }
}

/// Fires the gun while the gift button, or G, is held in the car
/// (`hud::Held::gun`; not under a dialog): a bullet out of the car's nose,
/// from the height the nose is felt at, going `bullet_speed` level the way
/// the car faces, as the button goes down and then every `bullet_every`
/// seconds ([`Gun::fires`]). A bullet is a ball of `bullet_radius`, a lit
/// yellow, with no `Venue`: drawn wherever you are, and in nothing's way.
#[allow(clippy::too_many_arguments)]
fn shoot(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    held: Res<hud::Held>,
    dialog: Res<hud::DialogUp>,
    driving: Res<Driving>,
    cars: Query<&Shape, With<MyCar>>,
    me: Query<&Transform, With<Player>>,
    mut gun: ResMut<Gun>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let firing = !dialog.0 && (held.gun() || keyboard.pressed(KeyCode::KeyG));
    let (Some(drive), true) = (driving.0.as_ref(), firing) else {
        gun.let_go();
        return;
    };
    let car = tuning();
    if !gun.fires(time.delta_secs(), car.bullet_every) {
        return;
    }
    let Ok(body) = me.single() else {
        return;
    };
    let shape = cars.single().copied().unwrap_or_default();
    let way = Vec3::new(drive.way.x, 0.0, drive.way.y);
    let nose = body.translation + way * shape.ahead + Vec3::Y * ((car.felt_low + car.felt_high) * 0.5);
    let (mesh, material) = gun
        .look
        .get_or_insert_with(|| {
            (
                meshes.add(Sphere::new(1.0).mesh().uv(16, 8)),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(1.0, 0.85, 0.3),
                    emissive: LinearRgba::new(6.0, 4.0, 0.6, 1.0),
                    ..default()
                }),
            )
        })
        .clone();
    commands.spawn((
        Name::new("Bullet"),
        Bullet {
            from: nose,
            velocity: way * car.bullet_speed,
            range: car.bullet_range,
        },
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(nose).with_scale(Vec3::splat(car.bullet_radius)),
    ));
}

/// Flies every bullet on, and takes it away once it has gone its range.
fn fly(time: Res<Time>, mut bullets: Query<(Entity, &Bullet, &mut Transform)>, mut commands: Commands) {
    let dt = time.delta_secs();
    for (entity, bullet, mut transform) in &mut bullets {
        match bullet.flown(transform.translation, dt) {
            Some(at) => transform.translation = at,
            None => commands.entity(entity).despawn(),
        }
    }
}

/// The file read again while you drive (`ui::reread`): the camera goes to
/// the new distance behind the car, or the new tilt, if that is what
/// changed, or to the new height over it, and stays between the new
/// nearest and furthest; the rest the car takes as it goes.
fn retune(changed: Res<UiChanged>, mut orbit: ResMut<OrbitCamera>, mut last: Local<Option<Car>>) {
    if !changed.is_changed() {
        return;
    }
    let car = tuning();
    let was = last.replace(car);
    // In a game of Bridge Wars the camera's height is the game's own, and
    // nothing zooms it (`OrbitCamera::top_down`).
    if orbit.locked {
        if !changed.is_added() {
            orbit.relock();
        }
        return;
    }
    if changed.is_added() {
        return;
    }
    let differs = |number: fn(&Car) -> f32| was.is_some_and(|was| number(&was) != number(&car));
    // Behind the car.
    if orbit.behind_car {
        if differs(|car| car.behind) {
            orbit.distance = car.behind;
        }
        if differs(|car| car.behind_tilt) {
            orbit.pitch = crate::car_tilt();
        }
        orbit.distance = orbit.distance.clamp(car.behind_nearest, car.behind_furthest);
    }
    // Over it.
    if orbit.overhead {
        if differs(|car| car.overhead) {
            orbit.distance = car.overhead;
        }
        orbit.distance = orbit.distance.clamp(car.overhead_nearest, car.overhead_furthest);
    }
}

/// The car, from the start: nowhere and hidden, until you get in. The red
/// sports car, until you get into another ([`toggle`]).
fn spawn_my_car(assets: Res<AssetServer>, yours: Res<YourCar>, mut commands: Commands) {
    let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(car_def(yours.0).model));
    spawn_your_car(&mut commands, yours.0, scene, false);
}

/// Your car, `kind`, of the model `scene`: shown, or hidden until you get
/// in. Its shape is read off its model once that has spawned.
fn spawn_your_car(commands: &mut Commands, kind: &'static str, scene: Handle<WorldAsset>, shown: bool) {
    commands
        .spawn((
            Name::new("Your car"),
            MyCar,
            CarKind(kind),
            Shape::default(),
            WorldAssetRoot(scene),
            Transform::default(),
            if shown { Visibility::Inherited } else { Visibility::Hidden },
        ))
        .observe(read_my_car);
}

/// Loads the model of every car you own, as you come to own it, and lets
/// go of one you no longer do: so that whichever you tap in your bag is
/// there to get into at once. A few at most; each is a car's model and its
/// colours, a few megabytes drawn.
fn keep_the_garage(bag: Res<Bag>, assets: Res<AssetServer>, mut garage: ResMut<Garage>) {
    if !bag.is_changed() {
        return;
    }
    let owned: Vec<&'static str> = bag.has.cars().collect();
    if garage.0.iter().map(|(kind, _)| *kind).eq(owned.iter().copied()) {
        return;
    }
    garage.0.retain(|(kind, _)| owned.contains(kind));
    for kind in owned {
        if !garage.0.iter().any(|(had, _)| *had == kind) {
            let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(car_def(kind).model));
            garage.0.push((kind, scene));
        }
    }
    let order = |kind: &str| roundtown_net::bag::THINGS.iter().position(|thing| thing.kind == kind);
    garage.0.sort_by_key(|(kind, _)| order(kind));
}

/// Reads the car's shape off its model once it has spawned, in the car's own
/// space, and hangs its wheels to turn, the front ones steering
/// (`car::hang_wheels`): yours, and each of everyone else's ([`TheirCar`]).
#[allow(clippy::too_many_arguments)]
fn read_my_car(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, Option<&MeshMaterial3d<StandardMaterial>>), Without<SkinnedMesh>>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    placement: TransformHelper,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cars: Query<(&mut Shape, &CarKind)>,
    mut commands: Commands,
) {
    let car = ready.entity;
    let (Ok((mut shape, &CarKind(kind))), Ok(root)) = (cars.get_mut(car), placement.compute_global_transform(car)) else {
        return;
    };
    let model = car_def(kind).model;
    let into_car = root.affine().inverse();
    let mut corners: Vec<[Vec3; 3]> = Vec::new();
    let mut wheels: Vec<WheelPart> = Vec::new();
    for part in children.iter_descendants(car) {
        let Ok((mesh, material)) = parts.get(part) else {
            continue;
        };
        let Ok(place) = placement.compute_global_transform(part) else {
            continue;
        };
        let in_car = GlobalTransform::from(into_car * place.affine());
        let read = meshes.get(&mesh.0).is_some_and(|asset| island::add_mesh(&mut corners, asset, &in_car));
        if !read {
            warn!("{model}: could not read one of its meshes");
            continue;
        }
        let object = parents.get(part).ok().map(ChildOf::parent);
        let is_wheel = [Some(part), object]
            .into_iter()
            .flatten()
            .any(|entity| names.get(entity).is_ok_and(|name| car::is_wheel(name.as_str())));
        if is_wheel {
            wheels.push((part, mesh.0.clone(), material.map(|m| m.0.clone()), in_car.affine()));
        }
    }
    if corners.is_empty() {
        warn!("{model}: nothing in it to drive");
        return;
    }
    let (low, high) = corners
        .iter()
        .flatten()
        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), &corner| (low.min(corner), high.max(corner)));
    let front = car::front(low, high);
    let turning = car::split_wheels(&wheels, &mut meshes);
    let (base, mid) = car::axles(turning.iter().map(|wheel| wheel.middle.xz().dot(front)));
    let along = |corner: &Vec3| corner.xz().dot(front);
    *shape = Shape {
        front,
        lowest: low.y,
        ahead: corners.iter().flatten().map(along).fold(f32::NEG_INFINITY, f32::max),
        behind: -corners.iter().flatten().map(along).fold(f32::INFINITY, f32::min),
        half_width: car::half(low, high).y,
        base,
        rear: base * 0.5 - mid,
        top: high.y,
    };
    info!(
        "{model}: {} wheels, {:.2} m between the axles, {:.2} m long, {:.2} m wide",
        turning.len(),
        base,
        shape.ahead + shape.behind,
        shape.half_width * 2.0
    );
    let across = front.perp();
    let axle = Vec3::new(across.x, 0.0, across.y);
    car::hang_wheels(&mut commands, car, turning, &wheels, axle, |wheel| wheel.middle.xz().dot(front) > mid);
}

/// Whether the car is to be had on `venue`: in the town alone, since
/// 2026-11-18, when four games came whose venues are none of the car's
/// (until then C on desktop got you into it anywhere, a game of Bridge
/// Wars too, and the face button wherever the town's buttons were, at
/// home and in House Builder's lobby and plots). Where it is not, the face
/// is put away (`hud`).
pub(crate) fn drivable(venue: Venue) -> bool {
    venue == Venue::Town
}

/// Into a car, at a tap on it in your bag or C, where you stand and facing
/// the way you face, with the camera behind it (or over it, [`OVERHEAD`]);
/// or out of it, at the press of its door or C, standing where the car is,
/// with the camera back as you had it. Not while a dialog is up or the
/// camera is on someone you talk to; and out of it, whatever is pressed,
/// once you are sent to another island, or once the car is no longer
/// yours, sold out from under you. Into it only where it is to be had ([`drivable`]), and only one you
/// own (`bag`, since 2026-11-21: everyone begins with one, and may sell
/// it): the one tapped, or with C the one you were last in, or else the
/// first you own ([`YourCar`]). Into another than your car was, a car of
/// that model is made where it was ([`spawn_your_car`]).
#[allow(clippy::too_many_arguments)]
fn toggle(
    mut pressed: MessageReader<CarPressed>,
    keyboard: Res<ButtonInput<KeyCode>>,
    dialog: Res<hud::DialogUp>,
    close_up: Res<CloseUp>,
    bag: Res<Bag>,
    me: Query<(&Transform, &Venue), With<Player>>,
    mut cars: Query<(Entity, &CarKind, &mut Visibility), With<MyCar>>,
    (mut driving, mut yours, garage): (ResMut<Driving>, ResMut<YourCar>, Res<Garage>),
    mut orbit: ResMut<OrbitCamera>,
    (online, assets): (Res<Online>, Res<AssetServer>),
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    let tapped = pressed.read().last().map(|pressed| pressed.0);
    // Riding in someone else's car, the door and C are the way out of that
    // one (`passenger::leave`), and nothing here.
    if driving.1.is_some() {
        return;
    }
    let asked = tapped.is_some() || keyboard.just_pressed(KeyCode::KeyC);
    let Ok((body, &venue)) = me.single() else {
        return;
    };
    let owns = |kind: &str| bag.has.count(kind) > 0;
    let sent = driving.0.as_ref().is_some_and(|drive| drive.venue != Some(venue)) || (driving.on() && !owns(yours.0));
    if !sent && !(asked && !dialog.0 && !close_up.busy()) {
        return;
    }
    // Which car, getting in: the one tapped, the one you were last in, or
    // the first you own.
    let wanted = tapped
        .flatten()
        .filter(|kind| owns(kind))
        .or_else(|| owns(yours.0).then_some(yours.0))
        .or_else(|| bag.has.cars().next());
    if !sent && driving.0.is_none() && !(drivable(venue) && wanted.is_some()) {
        return;
    }
    let shown = match driving.0.take() {
        Some(drive) => {
            if let Some(view) = drive.view {
                orbit.back_to(view);
            }
            false
        }
        None => {
            let way = body.forward().xz().normalize_or(Vec2::NEG_Y);
            // Fixed over you already, in a game of Bridge Wars (`arena`;
            // and out of the car everywhere for 2026-11-07, Hajun: "make
            // the camera top down for even the player mode"), there is
            // nothing to go back to.
            let view = if orbit.overhead {
                None
            } else if OVERHEAD {
                Some(orbit.overhead())
            } else {
                Some(orbit.behind_the_car(way))
            };
            driving.0 = Some(Drive {
                view,
                venue: Some(venue),
                from: body.translation,
                ..Drive::facing(way)
            });
            true
        }
    };
    // Into another car than yours was: that car, made afresh where yours
    // was, shown; its shape read off its model as that spawns, which is at
    // once for a car you own (`Garage`).
    let into = wanted.filter(|_| shown).unwrap_or(yours.0);
    let other = cars.iter().any(|(_, &CarKind(kind), _)| kind != into);
    if other {
        for (car, ..) in &cars {
            commands.entity(car).despawn();
        }
        let scene = garage
            .0
            .iter()
            .find(|(kind, _)| *kind == into)
            .map(|(_, scene)| scene.clone())
            .unwrap_or_else(|| assets.load(GltfAssetLabel::Scene(0).from_asset(car_def(into).model)));
        spawn_your_car(&mut commands, into, scene, shown);
    } else {
        for (.., mut visibility) in &mut cars {
            visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    if yours.0 != into {
        yours.0 = into;
    }
    // For everyone else in your channel of the town to see the car, which
    // one, or you on your feet again.
    if online.is() {
        if shown {
            asks.write(Ask::Car(into.to_string()));
        }
        asks.write(Ask::Drive(shown));
    }
}

/// Tells a server this device has just come online with that it knows the
/// cars there are, to be told which car everyone is in (`Ask::Cars`); and
/// that you are in yours, if you are, and which: it was got into offline,
/// or before the connection went.
fn say_so_on_coming_online(
    online: Res<Online>,
    driving: Res<Driving>,
    yours: Res<YourCar>,
    mut was: Local<bool>,
    mut asks: MessageWriter<Ask>,
) {
    let now = online.is();
    if now && !*was {
        asks.write(Ask::Cars);
        if driving.on() {
            asks.write(Ask::Car(yours.0.to_string()));
            asks.write(Ask::Drive(true));
        }
    }
    *was = now;
}

/// Keeps which car each of the others in your channel is in as the server
/// says (`Tell::Cars`), and forgets it offline. A car this app has no model
/// of is the red sports car.
fn hear_their_cars(mut tells: MessageReader<Tell>, online: Res<Online>, mut theirs: ResMut<TheirCars>) {
    let mut said = None;
    for tell in tells.read() {
        if let Tell::Cars(drivers) = tell {
            said = Some(drivers);
        }
    }
    match said {
        Some(drivers) => {
            let now = drivers.iter().map(|driver| (driver.who, car_def(&driver.car).kind)).collect();
            if theirs.0 != now {
                theirs.0 = now;
            }
        }
        None if !online.is() && !theirs.0.is_empty() => theirs.0.clear(),
        None => {}
    }
}

/// Whether the person `who` is in their own car, as the server has said of
/// your channel of the town (`everyone`): someone other than you (`me`),
/// whose car is your own to draw.
fn in_their_car(everyone: &[Seated], me: Option<u64>, who: u64) -> bool {
    me.is_some_and(|me| me != who) && everyone.iter().any(|seated| seated.who == who && seated.driving)
}

/// Draws the car of everyone else in your channel of the town who is in
/// theirs: a car for each, put where their body is as it comes, facing the
/// way it faces, its wheels rolled as far as it has gone; and their body
/// not drawn ([`InCar`]). The car goes as they get out, go elsewhere or
/// leave. Only what has changed is written.
#[allow(clippy::type_complexity)]
pub(crate) fn their_cars(
    (online, channel, kinds): (Res<Online>, Res<Channel>, Res<TheirCars>),
    bodies: Query<(Entity, &Member, &Transform, &Venue, Has<InCar>), With<Remote>>,
    mut cars: Query<
        (Entity, &mut TheirCar, &CarKind, &Shape, &mut Transform, Option<&Children>),
        (Without<Remote>, Without<MyCar>, Without<Player>),
    >,
    mut wheels: Query<(&Turns, &mut Transform), (Without<TheirCar>, Without<Remote>, Without<MyCar>, Without<Player>)>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    if cars.is_empty() && !channel.0.iter().any(|seated| seated.driving) {
        return;
    }
    let me = online.me().map(|me| me.id);
    let drives = |member: &Member, venue: &Venue| *venue == Venue::Town && in_their_car(&channel.0, me, member.id);
    // Which car someone is in: as the server said, or the red sports car.
    let kind_of = |member: &Member| kinds.0.get(&member.id).copied().unwrap_or(roundtown_net::bag::CAR);
    for (car, mut theirs, &CarKind(kind), shape, mut transform, children) in &mut cars {
        let in_it = bodies
            .get(theirs.body)
            .ok()
            .filter(|(_, member, _, venue, _)| drives(member, venue) && kind_of(member) == kind);
        let Some((_, _, body, ..)) = in_it else {
            // Out of it, gone, or in another car: the car goes, and whoever
            // is still here is drawn again, or in the other car next.
            commands.entity(car).despawn();
            commands.entity(theirs.body).try_remove::<InCar>();
            continue;
        };
        let way = body.forward().xz().normalize_or(Vec2::NEG_Y);
        if body.translation != theirs.last {
            theirs.rolled += (body.translation - theirs.last).xz().dot(way);
            theirs.last = body.translation;
        }
        let turn = Quat::from_rotation_y(car::heading(way) - car::heading(shape.front));
        transform.set_if_neq(Transform::from_translation(body.translation - Vec3::Y * shape.lowest).with_rotation(turn));
        for &child in children.into_iter().flatten() {
            let Ok((turns, mut wheel)) = wheels.get_mut(child) else {
                continue;
            };
            let angle = theirs.rolled.rem_euclid(TAU * turns.radius) / turns.radius;
            let roll = Quat::from_axis_angle(turns.axle, -angle);
            if wheel.rotation != roll {
                wheel.rotation = roll;
            }
        }
    }
    for (body, member, at, venue, in_car) in &bodies {
        if in_car || !drives(member, venue) {
            continue;
        }
        let kind = kind_of(member);
        commands.entity(body).try_insert(InCar);
        commands
            .spawn((
                Name::new("Someone's car"),
                TheirCar {
                    body,
                    rolled: 0.0,
                    last: at.translation,
                },
                CarKind(kind),
                Shape::default(),
                // On the town, and drawn only there (`island::show_where_i_am`).
                Venue::Town,
                WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(car_def(kind).model))),
                Transform::from_translation(at.translation),
                Visibility::Hidden,
            ))
            .observe(read_my_car);
    }
}

/// Drives the car by the stick, or the keys, the fist and the jump button,
/// and asks your body to go where it goes ([`Intent::pace`]): before
/// `move_bodies`, in place of the walk the stick would ask for. With a
/// dialog up, the car brakes to a stop.
#[allow(clippy::too_many_arguments)]
pub(crate) fn steer(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    controls: Res<TouchControls>,
    held: Res<hud::Held>,
    dialog: Res<hud::DialogUp>,
    cameras: Query<&Transform, (With<ThirdPersonCamera>, Without<Player>)>,
    cars: Query<&Shape, With<MyCar>>,
    mut me: Query<(&Transform, &mut Intent), With<Player>>,
    mut driving: ResMut<Driving>,
    yours: Res<YourCar>,
) {
    let Some(drive) = driving.0.as_mut() else {
        return;
    };
    let Ok((body, mut intent)) = me.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    let shape = cars.single().copied().unwrap_or_default();
    // The file's numbers, made faster or slower by the car's rarity.
    let car = tuning_of(yours.0);
    let (wanted, strength, boosting, reversing) = if dialog.0 {
        (None, 0.0, false, false)
    } else {
        // The stick, or the keys: its up is the way ahead of the car, which
        // the camera stands behind left alone (`Drive::ahead`), wherever
        // you have turned the camera to look; over the car, the way the top
        // of the screen is along the ground.
        let ahead = if OVERHEAD {
            cameras.single().map_or(Vec3::NEG_Z, camera_ahead).xz()
        } else {
            drive.ahead
        };
        let stick = controls.stick_value;
        let push = if stick.length() >= STICK_DEADZONE {
            stick
        } else {
            let key = |code: KeyCode| if keyboard.pressed(code) { 1.0 } else { 0.0 };
            Vec2::new(key(KeyCode::KeyD) - key(KeyCode::KeyA), key(KeyCode::KeyW) - key(KeyCode::KeyS))
        };
        let boosting = controls.jump_id.is_some() || keyboard.pressed(KeyCode::Space);
        let reversing = held.fist() || keyboard.pressed(KeyCode::KeyF);
        read_stick(push, ahead, boosting, reversing, (!OVERHEAD).then_some(car.backs_from))
    };
    drive.from = body.translation;
    let moved = drive.go(&car, &shape, wanted, strength, boosting, reversing, dt);
    // The way ahead comes round after the car.
    drive.ahead = follow(drive.ahead, drive.way, car.follow, dt);
    drive.asked = moved;
    let face = Some(Vec3::new(drive.way.x, 0.0, drive.way.y));
    *intent = match moved.try_normalize() {
        Some(dir) => Intent {
            walk: Vec3::new(dir.x, 0.0, dir.y),
            pace: Some(moved.length() / dt),
            face,
            ..default()
        },
        None => Intent {
            walk: Vec3::ZERO,
            pace: Some(0.0),
            face,
            ..default()
        },
    };
}

/// Stops the car at what it met, after `move_bodies`: stopped short by what
/// your body bumped into, it loses its speed; and its nose, going forward,
/// or its tail, reversing, is kept out of anything taller than a kerb, of
/// the island or a bus on it, as your body is kept out of walls
/// (`resolve_walls`), the whole car moving back with it, and the car loses
/// its speed by how squarely it went in: all of it head on, none grazing
/// along a wall.
pub(crate) fn settle(
    islands: Res<Islands>,
    cars: Decks,
    shapes: Query<&Shape, With<MyCar>>,
    mut me: Query<(&mut Transform, &Venue), With<Player>>,
    mut driving: ResMut<Driving>,
) {
    let Some(drive) = driving.0.as_mut() else {
        return;
    };
    let Ok((mut body, &venue)) = me.single_mut() else {
        return;
    };
    let asked = drive.asked.length();
    if asked < 1e-5 {
        return;
    }
    let car = tuning();
    let went = (body.translation - drive.from).xz().dot(drive.asked / asked);
    if went < asked * car.stopped_short {
        drive.speed = 0.0;
    }
    let Some(island) = islands.get(venue) else {
        return;
    };
    let decks = decks_on(&cars, venue);
    let shape = shapes.single().copied().unwrap_or_default();
    let forward = drive.asked.dot(drive.way) >= 0.0;
    let (reach, way) = if forward { (shape.ahead, drive.way) } else { (shape.behind, -drive.way) };
    let end = body.translation.xz() + way * (reach - car.end_back);
    let feet = body.translation.y;
    let mut point = Vec3::new(end.x, feet, end.y);
    let felt = |feet: f32| [(car.end_radius, feet + car.felt_low, feet + car.felt_high)];
    crate::resolve_walls(&mut point, island, &felt(feet));
    for deck in &decks {
        if !deck.near(point.xz(), car.end_radius + island::LATTICE) {
            continue;
        }
        let mut local = deck.now.inward(point);
        let was = local;
        let band = felt(local.y);
        crate::resolve_walls(&mut local, deck.shape, &band);
        if local != was {
            point = deck.now.outward(local);
        }
    }
    let push = point.xz() - end;
    if push.length_squared() > 1e-10 {
        body.translation.x += push.x;
        body.translation.z += push.y;
        let squarely = -push.normalize().dot(way);
        drive.speed *= (1.0 - squarely).clamp(0.0, 1.0);
    }
}

/// The car, to place it.
type MyCars<'w, 's> = Query<'w, 's, (&'static Shape, &'static mut Transform, &'static Children), (With<MyCar>, Without<Player>)>;
/// Its wheels, to turn them.
type MyWheels<'w, 's> = Query<'w, 's, (&'static Turns, &'static mut Transform), (Without<MyCar>, Without<Player>)>;

/// Puts the car where your body is, facing the way it faces, its wheels on
/// the ground, rolled as far as it has gone and the front ones turned as it
/// steers. Only what has changed is written.
pub(crate) fn place(
    driving: Res<Driving>,
    me: Query<&Transform, With<Player>>,
    mut cars: MyCars,
    mut wheels: MyWheels,
) {
    let Some(drive) = driving.0.as_ref() else {
        return;
    };
    let Ok(body) = me.single() else {
        return;
    };
    let Ok((shape, mut transform, children)) = cars.single_mut() else {
        return;
    };
    let turn = Quat::from_rotation_y(car::heading(drive.way) - car::heading(shape.front));
    transform.set_if_neq(Transform::from_translation(body.translation - Vec3::Y * shape.lowest).with_rotation(turn));
    for child in children.iter() {
        let Ok((turns, mut wheel)) = wheels.get_mut(child) else {
            continue;
        };
        let round = TAU * turns.radius;
        let angle = drive.rolled.rem_euclid(round) / turns.radius;
        // Rolling forward, the top of the wheel goes the way the car does.
        let roll = Quat::from_axis_angle(turns.axle, -angle);
        let rotation = if turns.front { Quat::from_rotation_y(drive.steer) * roll } else { roll };
        if wheel.rotation != rotation {
            wheel.rotation = rotation;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 120.0;

    /// Drives `drive` for `secs` with the stick `wanted`, pushed all the
    /// way, by the file's numbers as built in, and says how far it went
    /// across the ground.
    fn driven(drive: &mut Drive, wanted: Option<Vec2>, boosting: bool, reversing: bool, secs: f32) -> Vec2 {
        let car = tuning();
        let mut at = Vec2::ZERO;
        let mut left = secs;
        while left > 0.0 {
            let strength = if wanted.is_some() { 1.0 } else { 0.0 };
            at += drive.go(&car, &Shape::default(), wanted, strength, boosting, reversing, DT);
            left -= DT;
        }
        at
    }

    #[test]
    fn whoever_the_server_says_is_in_their_car_is_drawn_as_it() {
        let seated = |who: u64, driving: bool| Seated {
            who,
            seat: who as u8,
            driving,
        };
        let channel = [seated(5, true), seated(7, true), seated(8, false)];
        // Someone else who is in theirs; not someone on their feet, nor
        // anyone the server has not named.
        assert!(in_their_car(&channel, Some(5), 7));
        assert!(!in_their_car(&channel, Some(5), 8));
        assert!(!in_their_car(&channel, Some(5), 9));
        // Your own car is your own to draw; and offline nobody's is.
        assert!(!in_their_car(&channel, Some(5), 5));
        assert!(!in_their_car(&channel, None, 7));
        assert!(!in_their_car(&[], Some(5), 7));
    }

    #[test]
    fn the_car_goes_no_faster_than_the_server_lets_a_body_go() {
        // Nothing tells the server a body is in the car: it lets every body
        // go as fast as the car boosts and no faster, with some slack
        // (`MOST_SPEED` in server/src/players.rs). Faster in the file, and
        // online the server would put the car back every second or so: raise
        // `DRIVEN_TOP_SPEED` in shared/src/lib.rs with it, and deploy the
        // server.
        let car = tuning();
        let most = roundtown_net::cars::DRIVEN_TOP_SPEED;
        // The fastest car there is, by its rarity (`car.speed`, since
        // 2026-11-25).
        for (name, speed) in [("cruise", car.cruise), ("boost", car.boost), ("reverse", car.reverse)] {
            let fastest = speed * car.speed.most();
            assert!(
                fastest <= most,
                "assets/ui.ron: car.{name} is {speed} m/s, and the fastest car's {fastest}, faster than the server lets \
                 a body go ({most}): raise roundtown_net::cars::DRIVEN_TOP_SPEED with it and deploy the server"
            );
        }
        // The rarer a car, the faster it goes and the quicker it gets
        // there (Hajun: "make rare cars be slow and slow accel, epic cars a
        // bit faster, legendary a bit more faster, mythic more more faster,
        // and yang even faster").
        use roundtown_net::bag::Rarity;
        let rarities = [Rarity::Rare, Rarity::Epic, Rarity::Legendary, Rarity::Mythic, Rarity::Transcendent];
        for pair in rarities.windows(2) {
            let (slower, faster) = (car.of(pair[0]), car.of(pair[1]));
            assert!(slower.cruise < faster.cruise && slower.boost < faster.boost && slower.reverse < faster.reverse, "{pair:?}");
            assert!(slower.accel < faster.accel && slower.boost_accel < faster.boost_accel, "{pair:?}");
            assert_eq!((slower.brake, slower.tightest), (car.brake, car.tightest));
        }
        // Each car by its own: the Yang and the red sports car
        // Transcendent's, the Gen Epic's (Hajun's list since 2026-12-15).
        assert_eq!(tuning_of("yang"), car.of(Rarity::Transcendent));
        assert_eq!(tuning_of(roundtown_net::bag::CAR), car.of(Rarity::Transcendent));
        assert_eq!(tuning_of("gen"), car.of(Rarity::Epic));
    }

    #[test]
    fn every_car_there_is_is_one_of_the_bag_s_with_a_model_and_a_picture() {
        use roundtown_net::bag::{Group, THINGS};
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let vehicles: Vec<&str> = THINGS.iter().filter(|thing| thing.group == Group::Vehicles).map(|thing| thing.kind).collect();
        let cars: Vec<&str> = CARS.iter().map(|car| car.kind).collect();
        assert_eq!(cars, vehicles, "every car the bag has, in its order, and no other");
        for car in CARS {
            assert!(root.join(car.model).is_file(), "{}: no model, {}", car.kind, car.model);
            let picture = std::fs::read(root.join(car.picture)).unwrap_or_else(|_| panic!("{}: no picture, {}", car.kind, car.picture));
            // A PNG, 256 by 256, as every picture in the shop is.
            assert_eq!(&picture[1..4], b"PNG", "{}", car.picture);
            let side = |at: usize| u32::from_be_bytes(picture[at..at + 4].try_into().unwrap());
            assert_eq!((side(16), side(20)), (256, 256), "{}", car.picture);
        }
        // The red sports car is the pack's italia, and has its picture; and
        // a car this app has no model of is drawn as it.
        assert_eq!(car_def(roundtown_net::bag::CAR).picture, "cars/italia.png");
        assert_eq!(car_def("a_hovercraft").kind, roundtown_net::bag::CAR);
    }

    #[test]
    fn every_car_stands_on_four_wheels_facing_blender_s_front() {
        // As the game reads each ([`read_my_car`]): its front along its
        // longer side, Blender's front; four wheels, two of them ahead of
        // the middle of the four; and its wheels a hair from its origin's
        // height, which it stands by (`Shape::lowest`). The pack's tronco
        // had its tyres' knobs read as eighteen more wheels until its
        // triangles were put in another order (`blender/scale_pack_cars.py`).
        for car in CARS {
            let (_, low, high) = car::tests::hajuns_car(car.model);
            assert_eq!(car::front(low, high), Vec2::NEG_Y, "{}", car.kind);
            let wheels = car::tests::wheels_of(car.model);
            assert_eq!(wheels.len(), 4, "{}: {wheels:?}", car.kind);
            let (base, mid) = car::axles(wheels.iter().map(|&(low, high)| ((low + high) * 0.5).xz().dot(Vec2::NEG_Y)));
            assert!((3.0..4.5).contains(&base), "{}: {base} m between the axles", car.kind);
            let ahead = wheels.iter().filter(|&&(l, h)| ((l + h) * 0.5).xz().dot(Vec2::NEG_Y) > mid).count();
            assert_eq!(ahead, 2, "{}", car.kind);
            assert!(low.y.abs() < 0.1, "{}: its lowest {} m from its origin", car.kind, low.y);
            // And about the red sports car's size: 5 to 7.2 m long.
            assert!((5.0..7.2).contains(&(high.z - low.z)), "{}: {} m long", car.kind, high.z - low.z);
        }
    }

    #[test]
    fn turning_left_is_the_engine_s_turn_about_the_upright() {
        for (way, angle) in [(Vec2::NEG_Y, 0.4), (Vec2::X, -1.2), (Vec2::new(0.6, 0.8), 2.9)] {
            let turned = turn_way(way, angle);
            let engine = (Quat::from_rotation_y(angle) * Vec3::new(way.x, 0.0, way.y)).xz();
            assert!(turned.distance(engine) < 1e-5, "{way} by {angle}: {turned} against {engine}");
            // The left of the way is a quarter turn that way, and the angle
            // round to the left comes back out.
            assert!(left_of_way(way).distance(turn_way(way, std::f32::consts::FRAC_PI_2)) < 1e-5);
            assert!((left_of(way, turned) - angle).abs() < 1e-4, "{way} by {angle}");
        }
    }

    #[test]
    fn it_steers_toward_the_stick_the_shorter_way_round() {
        // Facing -z, the stick to the left (-x): it comes round to the left.
        let mut drive = Drive::facing(Vec2::NEG_Y);
        let went = driven(&mut drive, Some(Vec2::NEG_X), false, false, 3.0);
        assert!(drive.way.distance(Vec2::NEG_X) < 0.05, "facing {}", drive.way);
        assert!(went.x < -5.0 && went.y < 0.0, "went {went}");
        // The stick straight behind, a hair to the right: round to the right,
        // never turning back on itself in a frame (a hair of wobble as the
        // steering settles on the stick, a hundredth of a radian, is not
        // that: with a tight `tightest` in the file it overshoots by a few
        // thousandths; the long way round would be tens of thousandths).
        let mut drive = Drive::facing(Vec2::NEG_Y);
        let mut most_turn: f32 = 0.0;
        let car = tuning();
        for _ in 0..(4.0 / DT) as usize {
            let before = drive.way;
            drive.go(&car, &Shape::default(), Some(Vec2::new(0.05, 1.0).normalize()), 1.0, false, false, DT);
            let turn = left_of(before, drive.way);
            assert!(turn <= 1e-2, "turned left {turn}");
            most_turn = most_turn.max(turn.abs());
        }
        assert!(drive.way.distance(Vec2::Y) < 0.05, "facing {}", drive.way);
        assert!(most_turn < 0.1);
    }

    #[test]
    fn it_turns_no_tighter_than_its_back_wheels_can_at_a_crawl_and_wider_boosting() {
        // Round and round to the left with the stick behind it: a circle,
        // whose radius is read off how far round the back wheels go in a
        // lap, which is `tightest` once the speed is off the stick's cruise.
        let shape = Shape::default();
        let car = tuning();
        let lap = |boosting: bool| -> (f32, f32) {
            let mut drive = Drive::facing(Vec2::NEG_Y);
            // Up to speed and round to full lock first: as long as the
            // file's boost takes to reach, and 3 s over.
            let warm_up = car.boost / car.boost_accel.max(car.accel) + 3.0;
            for _ in 0..(warm_up / DT) as usize {
                drive.go(&car, &shape, Some(left_of_way(drive.way)), 1.0, boosting, false, DT);
            }
            let mut turned = 0.0;
            let mut rolled = 0.0;
            while turned < TAU {
                let before = drive.way;
                let was = drive.rolled;
                drive.go(&car, &shape, Some(left_of_way(drive.way)), 1.0, boosting, false, DT);
                turned += left_of(before, drive.way);
                rolled += drive.rolled - was;
            }
            (rolled / TAU, drive.speed)
        };
        let (radius, speed) = lap(false);
        assert!((speed - car.cruise).abs() < 0.01, "{speed} m/s");
        assert!((radius - radius_at(&car, car.cruise)).abs() < 0.1, "{radius} m round at {speed} m/s");
        let (wide, fast) = lap(true);
        assert!((fast - car.boost).abs() < 0.01, "{fast} m/s");
        assert!(wide > radius * 1.3, "{wide} m round boosting against {radius} cruising");
        assert_eq!(radius_at(&car, 3.0), car.tightest);
        // Tuned in the file, the car goes by the new numbers: twice as
        // tight a circle with `tightest` halved.
        let tighter = Car { tightest: car.tightest * 0.5, ..car };
        assert_eq!(radius_at(&tighter, 3.0), car.tightest * 0.5);
        assert_eq!(radius_at(&tighter, car.cruise), radius_at(&car, car.cruise) * 0.5);
    }

    #[test]
    fn reversing_backs_straight_and_brings_the_nose_round_to_the_stick() {
        // Driving forward along -z with the stick that way, the reverse
        // pressed and the stick held: it slows, and backs straight along +z,
        // as fast as it boosts, still facing -z.
        let car = tuning();
        let mut drive = Drive::facing(Vec2::NEG_Y);
        driven(&mut drive, Some(Vec2::NEG_Y), false, false, 3.0);
        assert!((drive.speed - car.cruise).abs() < 0.01);
        let went = driven(&mut drive, Some(Vec2::NEG_Y), false, true, 4.0);
        assert!((drive.speed + car.reverse).abs() < 0.01, "{drive:?}");
        assert!(went.y > 20.0 && went.x.abs() < 1e-3, "went {went}");
        assert!(drive.way.distance(Vec2::NEG_Y) < 1e-4 && drive.steer == 0.0, "{drive:?}");
        // With no stick at all, straight back from standing.
        let mut drive = Drive::facing(Vec2::X);
        let went = driven(&mut drive, None, false, true, 3.0);
        assert!(went.x < -20.0 && went.y.abs() < 1e-3 && drive.speed < 0.0, "{drive:?} went {went}");
        // Facing -z, reversing with the stick to the left of the nose (-x):
        // the nose comes round to the left as it backs, the way a car's
        // does reversing with its wheels turned right, until it faces the
        // stick, and from then it backs straight, away from it.
        let mut drive = Drive::facing(Vec2::NEG_Y);
        let went = driven(&mut drive, Some(Vec2::NEG_X), false, true, 5.0);
        assert!(drive.way.distance(Vec2::NEG_X) < 0.05, "facing {}", drive.way);
        assert!(went.x > 10.0, "went {went}");
        // The stick let go: it comes to a stop, in as long as the file's
        // brake takes from its reverse speed, and a second over.
        driven(&mut drive, None, false, false, car.reverse / car.brake + 1.0);
        assert_eq!(drive.speed, 0.0);
        assert_eq!(drive.steer, 0.0);
        // Boosting with no stick drives it straight on, faster than cruising.
        let mut drive = Drive::facing(Vec2::X);
        let went = driven(&mut drive, None, true, false, 4.0);
        assert!(drive.speed > car.cruise && went.y.abs() < 1e-3 && went.x > 40.0, "{drive:?} went {went}");
    }

    /// Drives `drive` a frame as `steer` does with the camera behind the
    /// car: the stick, `push`, read by the way ahead, and the way ahead
    /// brought round after the car. How far it went.
    fn behind(drive: &mut Drive, push: Vec2, boosting: bool, reversing: bool) -> Vec2 {
        let car = tuning();
        let (wanted, strength, boosting, reversing) = read_stick(push, drive.ahead, boosting, reversing, Some(car.backs_from));
        let moved = drive.go(&car, &Shape::default(), wanted, strength, boosting, reversing, DT);
        drive.ahead = follow(drive.ahead, drive.way, car.follow, DT);
        moved
    }

    #[test]
    fn behind_the_car_the_stick_held_to_one_side_turns_it_round_and_round_as_the_camera_comes_after() {
        let car = tuning();
        // Up to speed straight on, the stick pushed up: the way ahead is
        // the way the car faces, to the last bit.
        let mut drive = Drive::facing(Vec2::NEG_Y);
        for _ in 0..(2.0 / DT) as usize {
            behind(&mut drive, Vec2::Y, false, false);
        }
        assert!((drive.speed - car.cruise).abs() < 0.01, "{drive:?}");
        assert_eq!((drive.way, drive.ahead), (Vec2::NEG_Y, Vec2::NEG_Y));
        // The stick held out to the right: round to the right, on and on,
        // as tightly as it turns at that speed, never back to the left, the
        // way ahead coming round after it and never past it. Over the car,
        // held there, it went round until it faced the stick, and on that
        // way.
        let fastest = car.cruise / radius_at(&car, car.cruise);
        let mut turned = 0.0;
        for _ in 0..(6.0 / DT) as usize {
            let before = drive.way;
            behind(&mut drive, Vec2::X, false, false);
            let turn = left_of(before, drive.way);
            assert!(turn <= 1e-6, "turned left {turn}");
            turned -= turn;
            let lag = left_of(drive.way, drive.ahead);
            assert!((0.0..std::f32::consts::FRAC_PI_2).contains(&lag), "the way ahead {lag} round from the car's");
        }
        assert!(turned > 0.9 * 6.0 * fastest, "{turned} radians round in 6 s, at most {fastest} a second");
        // Pushed up again: out of the turn, and straight on, the way ahead
        // the car's again.
        for _ in 0..(1.5 / DT) as usize {
            behind(&mut drive, Vec2::Y, false, false);
        }
        let before = drive.way;
        for _ in 0..(1.0 / DT) as usize {
            behind(&mut drive, Vec2::Y, false, false);
        }
        assert!(left_of(before, drive.way).abs() < 0.01, "still turning, from {before} to {}", drive.way);
        assert_eq!(drive.ahead, drive.way);
        // A little to the right of up, it turns round more gently than all
        // the way out: the further out, the quicker round.
        let rate = |push: Vec2| {
            let mut drive = Drive::facing(Vec2::NEG_Y);
            for _ in 0..(3.0 / DT) as usize {
                behind(&mut drive, push, false, false);
            }
            let before = drive.way;
            behind(&mut drive, push, false, false);
            -left_of(before, drive.way) / DT
        };
        let (gently, more, most) = (rate(Vec2::from_angle(-0.1).rotate(Vec2::Y)), rate(Vec2::from_angle(-0.3).rotate(Vec2::Y)), rate(Vec2::X));
        assert!(0.0 < gently && gently < more && more <= most + 1e-3, "{gently}, {more}, {most}");
        assert!((most - fastest).abs() < 0.05 * fastest, "{most} against {fastest}");
    }

    #[test]
    fn behind_the_car_the_stick_pulled_back_backs_it_its_tail_toward_the_stick() {
        let car = tuning();
        // Going forward along -z, the stick pulled straight back: it slows,
        // and backs straight along +z as fast as the stick pushed up drives
        // it, still facing -z, nothing turning it round.
        let mut drive = Drive::facing(Vec2::NEG_Y);
        for _ in 0..(2.0 / DT) as usize {
            behind(&mut drive, Vec2::Y, false, false);
        }
        let mut went = Vec2::ZERO;
        for _ in 0..(3.0 / DT) as usize {
            went += behind(&mut drive, Vec2::NEG_Y, false, false);
            assert!(drive.way.distance(Vec2::NEG_Y) < 1e-4, "{drive:?}");
        }
        assert!((drive.speed + car.cruise).abs() < 0.01, "{drive:?}");
        assert!(went.y > 10.0 && went.x.abs() < 1e-3, "went {went}");
        // With the jump button held as well, as fast as the fist backs it;
        // never forward, as the jump button alone would take it.
        for _ in 0..(3.0 / DT) as usize {
            behind(&mut drive, Vec2::NEG_Y, true, false);
            assert!(drive.speed < 0.0);
        }
        assert!((drive.speed + car.reverse).abs() < 0.01, "{drive:?}");
        // Pulled back and to the right, from standing: it backs, its nose
        // coming round to the left and its tail to the right, as a car
        // backing with its wheels turned right goes; and it goes on round.
        let mut drive = Drive::facing(Vec2::NEG_Y);
        let mut went = Vec2::ZERO;
        let back_right = Vec2::new(1.0, -1.0).normalize();
        for _ in 0..(0.5 / DT) as usize {
            let before = drive.way;
            went += behind(&mut drive, back_right, false, false);
            assert!(left_of(before, drive.way) >= -1e-6, "turned right");
        }
        assert!(drive.speed < 0.0, "{drive:?}");
        assert!(left_of(Vec2::NEG_Y, drive.way) > 0.2, "facing {}", drive.way);
        let length = Shape::default().behind;
        let (tail, was) = (went - drive.way * length, Vec2::Y * length);
        assert!(tail.x - was.x > 0.5 && tail.y > was.y, "its tail went from {was} to {tail}");
        // Out to the side and a little back, short of `backs_from`, it is
        // still driven round, forward, as the stick out to the side is.
        let mut drive = Drive::facing(Vec2::NEG_Y);
        let short = (car.backs_from - 5.0).to_radians();
        let out = Vec2::new(short.sin(), short.cos());
        for _ in 0..(1.0 / DT) as usize {
            behind(&mut drive, out, false, false);
        }
        assert!(drive.speed > 0.0 && left_of(Vec2::NEG_Y, drive.way) < -0.5, "{drive:?}");
        // Over the car, the stick behind it is a way to drive round to, as
        // it was: forward, as hard as it is pushed.
        let over = read_stick(Vec2::NEG_Y, Vec2::NEG_Y, false, false, None);
        assert_eq!(over, (Some(Vec2::Y), 1.0, false, false));
        // And behind it, its up the way ahead whichever way that is.
        let (wanted, strength, ..) = read_stick(Vec2::Y * 0.5, Vec2::X, false, false, Some(car.backs_from));
        assert_eq!((wanted, strength), (Some(Vec2::X), 0.5));
        let (wanted, ..) = read_stick(Vec2::X, Vec2::NEG_Y, false, false, Some(car.backs_from));
        assert_eq!(wanted, Some(Vec2::X), "facing -z, the stick's right is +x");
    }

    #[test]
    fn a_bullet_flies_straight_and_level_and_is_gone_at_its_range() {
        let car = tuning();
        let from = Vec3::new(1.0, 0.9, -2.0);
        let bullet = Bullet {
            from,
            velocity: Vec3::NEG_Z * car.bullet_speed,
            range: car.bullet_range,
        };
        let mut at = from;
        let mut flown = 0.0;
        while let Some(next) = bullet.flown(at, DT) {
            assert!((next.y - from.y).abs() < 1e-5 && (next.x - from.x).abs() < 1e-5, "{next}");
            assert!(next.z < at.z);
            at = next;
            flown += DT;
        }
        // Gone within a frame of its range, having flown at its speed.
        let short = car.bullet_range - at.distance(from);
        assert!(short >= 0.0 && short <= car.bullet_speed * DT + 1e-3, "{short} m short");
        assert!((flown - car.bullet_range / car.bullet_speed).abs() <= 2.0 * DT, "{flown} s");
    }

    #[test]
    fn the_gun_fires_as_the_button_goes_down_and_then_on_the_beat() {
        let every = 0.12;
        let mut gun = Gun::default();
        assert!(gun.fires(DT, every));
        let mut shots = 0;
        for _ in 0..(1.2 / DT) as usize {
            if gun.fires(DT, every) {
                shots += 1;
            }
        }
        // Ten beats in 1.2 s, give or take a frame's rounding.
        assert!((9..=10).contains(&shots), "{shots} shots");
        // Let go and pressed again: at once.
        gun.let_go();
        assert!(gun.fires(DT, every));
        assert!(!gun.fires(DT, every));
    }

    #[test]
    fn the_model_is_what_the_shape_says_with_four_wheels_facing_blender_s_front() {
        let model = car_def(roundtown_net::bag::CAR).model;
        let (pieces, low, high) = car::tests::hajuns_car(model);
        assert_eq!(car::front(low, high), Vec2::NEG_Y);
        let wheels = car::tests::wheels_of(model);
        assert_eq!(wheels.len(), 4, "{wheels:?}");
        let front = Vec2::NEG_Y;
        let (base, mid) = car::axles(wheels.iter().map(|&(low, high)| ((low + high) * 0.5).xz().dot(front)));
        let along = |corner: &Vec3| corner.xz().dot(front);
        let read = Shape {
            front,
            lowest: low.y,
            ahead: pieces.iter().flatten().flatten().map(along).fold(f32::NEG_INFINITY, f32::max),
            behind: -pieces.iter().flatten().flatten().map(along).fold(f32::INFINITY, f32::min),
            half_width: car::half(low, high).y,
            base,
            rear: base * 0.5 - mid,
            top: high.y,
        };
        let said = Shape::default();
        for (name, a, b) in [
            ("lowest", read.lowest, said.lowest),
            ("ahead", read.ahead, said.ahead),
            ("behind", read.behind, said.behind),
            ("half_width", read.half_width, said.half_width),
            ("base", read.base, said.base),
            ("rear", read.rear, said.rear),
            ("top", read.top, said.top),
        ] {
            assert!((a - b).abs() < 0.015, "{name}: the model says {a}, the shape {b}");
        }
        // Its wheels stand on the ground, and its front wheels are the two
        // ahead of its origin.
        assert!(read.lowest.abs() < 0.01);
        let ahead: Vec<bool> = wheels.iter().map(|&(l, h)| ((l + h) * 0.5).xz().dot(front) > mid).collect();
        assert_eq!(ahead.iter().filter(|&&front| front).count(), 2);
    }
}
