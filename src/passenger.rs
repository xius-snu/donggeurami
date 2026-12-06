//! Riding in the car someone else drives (Hajun, 2026-12-03: "make it so
//! anyone can ride the car you are riding with a proximity indicator so u
//! ride together for the lobby").
//!
//! **The indicator is a bubble over the car** ([`offer`]; a thing in the
//! world, as every bubble is, `bubble`): a car in it, over the names that
//! stand over the car ([`tip`]), while you stand within [`REACH`] of a car
//! someone of your channel of the town is driving, on your feet, and the
//! car has a seat left (`roundtown_net::cars::PASSENGERS`, three beside
//! the driver's). **It is [`BUBBLE_SIZE`] times as big as every other
//! bubble, and offered from further off** (since 2026-12-06; Hajun,
//! 2026-12-05: "make the car riding proximity button slightly bigger and
//! also the range a bit too, right now it feels a bit small and hard to
//! press"): a tap takes all of it (`bubble::tap`), and it grows up and
//! away from its point, which stays over the names. A tap on it, or E on desktop, asks the server for a seat
//! (`Ask::Ride`), and **the server says who rides with whom**
//! (`Tell::Passengers`, [`Passengers`]): you are in once it has said so,
//! a moment after the tap, and never if the last seat went to someone else
//! meanwhile.
//!
//! **In it, you are the car, as its driver is** (`drive`): your body is
//! not drawn and is carried where the driver's is ([`Aboard`], [`carry`]),
//! the camera stands behind the car and rides round with it
//! ([`Lift`](crate::drive::Lift), `crate::ride_the_car`), turned to look
//! about and zoomed as in your own; the bag is put away and the door
//! stands in its place, and whatever else your own car stops is stopped
//! (`Driving::in_a_car`). **The door gets you out, or the jump button**
//! (or C, or Space; [`leave`]): at once, on your feet beside the car,
//! by its right side if there is ground there and nothing in the way, or
//! its left, or behind it or ahead of it, or else where its middle is
//! ([`out_at`]). You are out too as its driver gets out, goes into a game
//! or goes altogether (the server's `mind_passengers`), and as you are
//! taken anywhere else yourself.
//!
//! **Everyone in the channel sees it**: whoever rides is not drawn, and
//! their name stands over the car with its driver's, one over another in
//! the order they got in (`tags`, [`Aboard::place`]). Each device puts a
//! passenger where it draws the car itself, so that nobody is seen trailing
//! behind it by the time an update takes; where a passenger's own device
//! says its body is, the server takes as it comes while it is about where
//! the driver is (`players::rides_near`).
//!
//! With a server from before, which says nothing of it, nothing is
//! offered; an app from before sees a passenger as a body following the
//! car, and cannot ride.

use bevy::prelude::*;
use bevy_replicon::prelude::Remote;
use roundtown_net::{Ask, Member, Passenger, Tell, cars};

use crate::bubble::{self, Bubble, Looks, Says, Tapped};
use crate::customize::Customize;
use crate::drive::{self, CarPressed, Driving, Lift, Shape, TheirCar};
use crate::hud::DialogUp;
use crate::island::{Islands, Venue};
use crate::net::Online;
use crate::rest::Resting;
use crate::tags;
use crate::{CloseUp, Dead, Intent, OrbitCamera, Player, PlayerJump, Riding, ThirdPersonCamera, WalkCycle};

/// How near a car you have to be for its bubble to come up, in metres from
/// the nearest edge of it along the ground, and how near to keep it, so
/// that it does not flicker at the edge of that: a few steps from its
/// side, further than a seat's 1.5 m (`rest`), a car being driven up to
/// you and not you to it. 2.5 and 3.2 until 2026-12-06, when Hajun found
/// the range "a bit too" small; the numbers are mine.
const REACH: f32 = 3.5;
const KEEP_REACH: f32 = 4.2;
/// How many times as big as every other bubble the one over a car is
/// (`bubble::Bubble::size`; Hajun, 2026-12-05: "slightly bigger"). Mine.
const BUBBLE_SIZE: f32 = 1.35;
/// How far over or under the car's wheels your feet may be: not on a roof
/// over it, nor on the floor above.
const HIGHER: f32 = 1.6;
/// How far over the names over a car its bubble's point is, as a share of
/// a name's own height on the screen (`tags::TAG_TEXT`), as the bubble over
/// someone to talk to is over theirs (`talk`); and how far over the car's
/// roof it is at the least, in metres, a car's roof being higher than the
/// names over some of them (the pack's are 1.48 to 2.67 m high, and a
/// name stands 1.85 m up).
const OVER_THE_NAMES: f32 = 0.5;
const TIP_UP: f32 = 0.1;
/// How far over the top of what someone in the car is saying the bubble's
/// point is while that is up (`speech`), in metres as that is seen from
/// 8 m: what is said stands over the names too, where the bubble does.
const OVER_WORDS: f32 = 0.08;
/// How far over where the names stand the bubble's point is with the car
/// out of the camera's sight, where nothing of it is seen, in metres.
const UNSEEN_RISE: f32 = 0.6;
/// How far from the car's side you stand, getting out of it, in metres: a
/// body's own half width and a little.
const DOOR_CLEAR: f32 = 0.75;
/// How far over or under the ground the car stands on the ground beside
/// it may be, to get out onto: a kerb, not a wall's top nor the pond's
/// bed.
const STEP: f32 = 0.6;
/// Nothing in the way between the car's middle and where you get out to:
/// a ball this big, this high over the ground.
const CHEST: f32 = 1.0;
const BODY: f32 = 0.35;
/// How long what the server says of you is taken to be from before it
/// heard you get out, in seconds, if it does not say otherwise sooner.
const LEFT_GRACE: f32 = 2.0;

/// Who rides in whose car in your channel of the town, as the server last
/// said (`Tell::Passengers`), in the order they got in; and whether it has
/// said anything of it, which a server from before never does. Nobody,
/// offline.
#[derive(Resource, Default, PartialEq, Debug)]
pub(crate) struct Passengers {
    known: bool,
    riding: Vec<Passenger>,
}

impl Passengers {
    /// With whom `who` rides, by their `Member::id`, and which of that
    /// car's passengers they are, counted from 0 in the order they got in.
    fn seat_of(&self, who: u64) -> Option<(u64, u8)> {
        let at = self.riding.iter().position(|rider| rider.who == who)?;
        let with = self.riding[at].with;
        Some((with, self.riding[..at].iter().filter(|rider| rider.with == with).count() as u8))
    }

    /// How many ride in the car `driver` drives.
    fn riders_of(&self, driver: u64) -> usize {
        self.riding.iter().filter(|rider| rider.with == driver).count()
    }
}

/// A body riding in the car another body drives, yours or anyone's: it is
/// carried where that one is ([`carry`]) and not drawn (`follow_camera`,
/// `island::show_where_i_am`), nothing moves it (`move_bodies`,
/// `net::smooth`), and its name stands over the car, `place` names up from
/// the driver's (`tags`).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Aboard {
    /// The body of whoever drives the car.
    pub(crate) car: Entity,
    /// Which of the car's passengers this is, counted from 0 in the order
    /// they got in.
    pub(crate) place: u8,
}

/// A bubble over a car you could get into: the car as it is drawn here,
/// and who drives it.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
struct Seat {
    car: Entity,
    driver: u64,
}

/// You got out of a car by your own doing this long ago, in seconds, and
/// the server has not yet said you are out: what it says of you until
/// then is from before it heard ([`LEFT_GRACE`]).
#[derive(Resource, Default)]
struct Left(Option<f32>);

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Passengers>().init_resource::<Left>().add_systems(
        Update,
        (
            say_so_on_coming_online,
            // Before anything moves a body this frame.
            (hear, board).chain().before(crate::read_player_input),
            // Out before anything moves a body, so that the jump that got
            // you out is no jump.
            leave.after(crate::read_player_input).before(crate::move_bodies),
            // Once every driver is where they are this frame: yours where
            // the car has been put (`drive::settle`), everyone else's
            // where they are drawn (`net::smooth`, before `move_bodies`).
            carry.after(drive::settle).before(crate::animate_walk),
            // Once the cars are where they are this frame, and the camera.
            offer.after(drive::their_cars).after(crate::follow_camera).before(bubble::BubbleSystems),
            ride.after(bubble::Taps),
        ),
    );
}

// ------------------------------------------------------------ the bubble

/// Where the bubble over a car has its point: `over`, a little over the
/// names that stand over the car, its driver's and its passengers' one
/// over another (`tags`: `head` is where the lowest of them stands, over
/// the driver's body), so that it is over them from wherever it is looked
/// at and never on them; and no lower than a little over the car's roof,
/// `roof` high, which on a high car is over the names. With the car out of
/// the camera's sight, a little over where the names stand.
fn tip(over: Option<Vec3>, head: Vec3, roof: f32) -> Vec3 {
    let at = over.unwrap_or(head + Vec3::Y * UNSEEN_RISE);
    Vec3::new(at.x, at.y.max(roof + TIP_UP), at.z)
}

/// The bubble's place over the names, `over_names`, or over whatever
/// anyone in the car is saying just now if that reaches higher up the
/// screen (`over_words`: a place over each such bubble; `up` is the
/// camera's own up): what is said stands over the names too, and would be
/// drawn across the bubble.
fn clear_of_words(over_names: Vec3, over_words: impl Iterator<Item = Vec3>, up: Vec3) -> Vec3 {
    over_words.fold(over_names, |highest, at| if (at - highest).dot(up) > 0.0 { at } else { highest })
}

/// Whether a car is one to offer a seat in to someone at `you`: within
/// reach of its side (`held`, a little further, with its bubble up
/// already), about level with it, and with a seat left, `riders` riding in
/// it now.
fn offered(shape: &Shape, car: &Transform, you: Vec3, held: bool, riders: usize) -> bool {
    let reach = if held { KEEP_REACH } else { REACH };
    riders < cars::PASSENGERS && (you.y - car.translation.y).abs() <= HIGHER && shape.off_the_edge(car, you) <= reach
}

/// Keeps a bubble over every car you could get into just now, where you
/// stand by it, and takes away the rest: in the town, online with a server
/// that knows of it, on your feet on the ground, out of any car and out of
/// edit mode, with nothing else up.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn offer(
    me: Query<(&Transform, &Venue, &Riding, Has<Resting>), (With<Player>, Without<Dead>)>,
    cars: Query<(Entity, &TheirCar, &Shape, &Transform, &InheritedVisibility), Without<Player>>,
    drivers: Query<(&Member, &Transform), With<Remote>>,
    mut bubbles: Query<(Entity, &Seat, &mut Bubble)>,
    (cameras, windows, stacks, said): (
        Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
        Query<&Window>,
        tags::Stacks,
        crate::speech::Said,
    ),
    (online, riding, looks): (Res<Online>, Res<Passengers>, Option<Res<Looks>>),
    (dialog, close_up, driving, customize): (Res<DialogUp>, Res<CloseUp>, Res<Driving>, Res<Customize>),
    mut commands: Commands,
) {
    // No car about and no bubble up: nothing to look at.
    if cars.is_empty() && bubbles.is_empty() {
        return;
    }
    let you = me.single().ok().filter(|&(_, &venue, on_a_bus, rests)| {
        venue == Venue::Town
            && online.is()
            && riding.known
            && on_a_bus.0.is_none()
            && !rests
            && !dialog.0
            && !close_up.busy()
            && !driving.in_a_car()
            && !customize.on()
    });
    let mut wanted: Vec<(Seat, Vec3)> = Vec::new();
    if let Some((you, ..)) = you {
        // The camera has no parent, so its transform is its global one,
        // and `follow_camera` has just set it for this frame.
        let view = cameras.single().ok();
        let vmin = windows.single().map_or(0.0, |window| window.width().min(window.height()) / 100.0);
        for (car, their, shape, place, shown) in &cars {
            let Ok((driver, body)) = drivers.get(their.body) else {
                continue;
            };
            let held = bubbles.iter().any(|(_, over, _)| over.car == car);
            if shown.get() && offered(shape, place, you.translation, held, riding.riders_of(driver.id)) {
                let head = body.translation + Vec3::Y * tags::OVER_HEAD;
                let over = view.and_then(|(camera, eye)| {
                    let names = stacks.high(their.body, eye.translation) + OVER_THE_NAMES * tags::TAG_TEXT * vmin;
                    let over_names = tags::up_the_screen(camera, &GlobalTransform::from(*eye), head, names)?;
                    let over_words = stacks.of_car(their.body).filter_map(|body| {
                        let under = (stacks.named(body), stacks.others(body, eye.translation));
                        said.over(body, head, under, (camera, eye), OVER_WORDS)
                    });
                    Some(clear_of_words(over_names, over_words, eye.rotation * Vec3::Y))
                });
                wanted.push((Seat { car, driver: driver.id }, tip(over, head, shape.roof(place))));
            }
        }
    }
    // The one that stays goes along with the car, and with you round it.
    for (bubble, over, mut up) in &mut bubbles {
        match wanted.iter().find(|(seat, _)| seat == over) {
            Some(&(_, at)) if up.tip.distance_squared(at) > 1e-6 => up.tip = at,
            Some(_) => {}
            None => commands.entity(bubble).despawn(),
        }
    }
    let Some(looks) = looks else {
        return;
    };
    for (seat, at) in wanted {
        if !bubbles.iter().any(|(_, over, _)| *over == seat) {
            commands.spawn((seat, looks.bubble_sized(Says::Ride, at, Venue::Town, BUBBLE_SIZE)));
        }
    }
}

/// A tap on the bubble over a car, or E on desktop with it the nearest
/// bubble (`bubble::tap`): the server is asked for a seat in it, and says
/// whether you have one ([`board`]).
fn ride(mut tapped: MessageReader<Tapped>, bubbles: Query<&Seat, With<Bubble>>, online: Res<Online>, mut asks: MessageWriter<Ask>) {
    for &Tapped(bubble) in tapped.read() {
        if let Ok(seat) = bubbles.get(bubble)
            && online.is()
        {
            asks.write(Ask::Ride(Some(seat.driver)));
        }
    }
}

// ------------------------------------------------------------ in and out

/// Where someone gets out of a car of `shape` standing as `car` does, its
/// middle on the ground at `middle`: beside it, the first of the places
/// round it (`Shape::beside`) that has ground about level with the car's
/// (`floor(at, reach)`, the highest ground at `at` no higher than `reach`)
/// and nothing between it and the car's middle (`clear(from, to)`); and
/// with none of them, where its middle is, which is ground its driver
/// stands on.
fn out_at(
    shape: &Shape,
    car: &Transform,
    middle: Vec3,
    floor: impl Fn(Vec2, f32) -> Option<f32>,
    clear: impl Fn(Vec3, Vec3) -> bool,
) -> Vec3 {
    shape
        .beside(car, DOOR_CLEAR)
        .into_iter()
        .find_map(|beside| {
            let ground = floor(beside.xz(), middle.y + STEP).filter(|ground| (ground - middle.y).abs() <= STEP)?;
            let at = Vec3::new(beside.x, ground, beside.z);
            clear(middle + Vec3::Y * CHEST, at + Vec3::Y * CHEST).then_some(at)
        })
        .unwrap_or(middle)
}

/// Where you get out of the car `driver`'s body is, as it is drawn here
/// ([`out_at`], on the town's own shape); nowhere, if the car is no longer
/// here, and you stay where it took you.
fn beside_their_car(
    driver: Entity,
    drivers: &Query<&Transform, (With<Remote>, Without<Player>)>,
    cars: &Query<(&TheirCar, &Shape, &Transform), Without<Player>>,
    islands: &Islands,
) -> Option<Vec3> {
    let (_, shape, car) = cars.iter().find(|(their, ..)| their.body == driver)?;
    let middle = drivers.get(driver).ok()?.translation;
    let island = islands.get(Venue::Town)?;
    Some(out_at(
        shape,
        car,
        middle,
        |at, reach| island.floor(at, reach),
        |from, to| island.sweep(from, to, BODY).is_none(),
    ))
}

/// Keeps everyone in the cars the server says they ride in, and out of
/// them as it says they are out: everyone else by a mark on their body
/// ([`Aboard`]), and you by that and by being in a car
/// (`Driving::ride`), the camera behind it. You are out as well once the
/// car you rode in is no longer here, or you are no longer in the town;
/// and what the server says of you a moment after you got out yourself is
/// not gone by ([`Left`]). Nothing is looked at while nobody rides.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn board(
    time: Res<Time>,
    (online, riding, islands): (Res<Online>, Res<Passengers>, Res<Islands>),
    (mut driving, mut orbit, mut left): (ResMut<Driving>, ResMut<OrbitCamera>, ResMut<Left>),
    mut me: Query<(Entity, &Venue, &mut Transform, &mut PlayerJump, &mut WalkCycle, Option<&Aboard>), With<Player>>,
    others: Query<(Entity, &Member, &Venue, Option<&Aboard>), (With<Remote>, Without<Player>)>,
    drivers: Query<&Transform, (With<Remote>, Without<Player>)>,
    cars: Query<(&TheirCar, &Shape, &Transform), Without<Player>>,
    aboard: Query<(), With<Aboard>>,
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    if riding.riding.is_empty() && driving.lift().is_none() && left.0.is_none() && aboard.is_empty() {
        return;
    }
    let Ok((you, &venue, mut body, mut jump, mut walk, sat)) = me.single_mut() else {
        return;
    };
    let mine = online.me().map(|me| me.id);
    let in_town = venue == Venue::Town;
    // The body of whoever `who` is, in the town with you: yours, or theirs
    // as it is drawn here.
    let body_of = |who: u64| -> Option<Entity> {
        if !in_town {
            None
        } else if Some(who) == mine {
            Some(you)
        } else {
            others.iter().find(|(_, member, at, _)| member.id == who && **at == Venue::Town).map(|(body, ..)| body)
        }
    };
    let seat = |who: u64| {
        let (with, place) = riding.seat_of(who)?;
        Some((with, Aboard { car: body_of(with)?, place }))
    };
    for (body, member, _, now) in &others {
        match (now, seat(member.id).map(|(_, seat)| seat)) {
            (Some(now), Some(wanted)) if *now == wanted => {}
            (_, Some(wanted)) => {
                commands.entity(body).try_insert(wanted);
            }
            (Some(_), None) => {
                commands.entity(body).try_remove::<Aboard>();
            }
            (None, None) => {}
        }
    }
    // You. Out a moment ago by your own doing, what is said of you is from
    // before the server heard, for a moment.
    let said = mine.is_some_and(|me| riding.seat_of(me).is_some());
    if let Some(since) = left.0 {
        let since = since + time.delta_secs();
        left.0 = (said && since < LEFT_GRACE).then_some(since);
    }
    let wanted = mine.and_then(seat).filter(|_| left.0.is_none());
    match (driving.lift().copied(), wanted) {
        (None, Some(_)) if driving.on() => {
            // In your own car, which the server has not heard of yet:
            // there is no riding in another from it.
            asks.write(Ask::Ride(None));
            left.0 = Some(0.0);
        }
        (None, Some((with, seat))) => {
            let way = drivers.get(seat.car).map_or(Vec2::NEG_Y, |car| car.forward().xz().normalize_or(Vec2::NEG_Y));
            // Fixed over you already, there is nothing to go back to.
            let view = (!orbit.overhead).then(|| orbit.behind_the_car(way));
            driving.ride(Some(Lift { with, ahead: way, view }));
            commands.entity(you).insert(seat);
            jump.velocity_y = 0.0;
            walk.speed = 0.0;
        }
        (Some(lift), Some((with, seat))) => {
            if lift.with != with {
                driving.ride(Some(Lift { with, ..lift }));
            }
            if sat != Some(&seat) {
                commands.entity(you).insert(seat);
            }
        }
        (Some(lift), None) => {
            // Its driver is out of it or gone, or you have been taken
            // somewhere else: on your feet beside it, if it is still here.
            if in_town
                && let Some(at) = sat.and_then(|sat| beside_their_car(sat.car, &drivers, &cars, &islands))
            {
                body.translation = at;
            }
            if let Some(view) = lift.view {
                orbit.back_to(view);
            }
            driving.ride(None);
            commands.entity(you).remove::<Aboard>();
            // The server has you in it still: it is told, and what it
            // says until it has heard is not gone by.
            if said && online.is() {
                asks.write(Ask::Ride(None));
                left.0 = Some(0.0);
            }
        }
        (None, None) => {
            if sat.is_some() {
                commands.entity(you).remove::<Aboard>();
            }
        }
    }
}

/// Gets you out of the car you ride in: at its door, which stands where
/// your bag's button does while you are in a car (`hud`), or C; or at the
/// jump button, or Space, as it gets you up from a seat. On your feet
/// beside the car ([`out_at`]) at once, the camera back as you had it, and
/// the server told. Not under a dialog.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn leave(
    mut pressed: MessageReader<CarPressed>,
    keyboard: Res<ButtonInput<KeyCode>>,
    (dialog, islands, online): (Res<DialogUp>, Res<Islands>, Res<Online>),
    (mut driving, mut orbit, mut left): (ResMut<Driving>, ResMut<OrbitCamera>, ResMut<Left>),
    mut me: Query<(Entity, &mut Transform, &mut Intent, &Aboard), With<Player>>,
    drivers: Query<&Transform, (With<Remote>, Without<Player>)>,
    cars: Query<(&TheirCar, &Shape, &Transform), Without<Player>>,
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    let door = pressed.read().count() > 0;
    let Some(lift) = driving.lift().copied() else {
        return;
    };
    let Ok((you, mut body, mut intent, sat)) = me.single_mut() else {
        return;
    };
    let jumped = intent.jump;
    // The jump that gets you out is no jump.
    if jumped {
        intent.jump = false;
    }
    if dialog.0 || !(door || jumped || keyboard.just_pressed(KeyCode::KeyC)) {
        return;
    }
    if let Some(at) = beside_their_car(sat.car, &drivers, &cars, &islands) {
        body.translation = at;
    }
    if let Some(view) = lift.view {
        orbit.back_to(view);
    }
    driving.ride(None);
    commands.entity(you).remove::<Aboard>();
    if online.is() {
        asks.write(Ask::Ride(None));
        left.0 = Some(0.0);
    }
}

/// Puts everyone who rides in a car where its driver is, facing the way
/// the driver faces; and brings the way ahead in the car you ride in
/// round after it, for the camera to stand behind, as it comes round in a
/// car you drive (`drive::follow`, at the file's `car.follow`). Only what
/// has changed is written.
fn carry(
    time: Res<Time>,
    mut driving: ResMut<Driving>,
    mut riders: Query<(&Aboard, &mut Transform, Has<Player>)>,
    cars: Query<&Transform, Without<Aboard>>,
) {
    for (aboard, mut at, mine) in &mut riders {
        let Ok(car) = cars.get(aboard.car) else {
            continue;
        };
        if at.translation != car.translation || at.rotation != car.rotation {
            at.translation = car.translation;
            at.rotation = car.rotation;
        }
        if mine && let Some(lift) = driving.lift().copied() {
            let way = car.forward().xz().normalize_or(Vec2::NEG_Y);
            let ahead = drive::follow(lift.ahead, way, crate::ui::ui().car.follow, time.delta_secs());
            if lift.ahead != ahead {
                driving.heading(ahead);
            }
        }
    }
}

// ----------------------------------------------------------- the server

/// Tells a server this device has just come online with that it draws who
/// rides in whose car (`Ask::Passengers`).
fn say_so_on_coming_online(online: Res<Online>, mut was: Local<bool>, mut asks: MessageWriter<Ask>) {
    let now = online.is();
    if now && !*was {
        asks.write(Ask::Passengers);
    }
    *was = now;
}

/// Keeps who rides with whom as the server says it, and forgets it
/// offline. Said without you among them, it has heard that you got out
/// ([`Left`]).
fn hear(mut tells: MessageReader<Tell>, online: Res<Online>, mut riding: ResMut<Passengers>, mut left: ResMut<Left>) {
    let me = online.me().map(|me| me.id);
    let mut said = None;
    for tell in tells.read() {
        if let Tell::Passengers(everyone) = tell {
            if left.0.is_some() && !everyone.iter().any(|rider| Some(rider.who) == me) {
                left.0 = None;
            }
            said = Some(everyone);
        }
    }
    match said {
        Some(everyone) => {
            if !riding.known || riding.riding != *everyone {
                *riding = Passengers {
                    known: true,
                    riding: everyone.clone(),
                };
            }
        }
        None if !online.is() && *riding != Passengers::default() => *riding = Passengers::default(),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car_at(x: f32, z: f32, turned: f32) -> Transform {
        Transform::from_xyz(x, 0.27, z).with_rotation(Quat::from_rotation_y(turned))
    }

    #[test]
    fn a_car_s_passengers_are_counted_in_the_order_they_got_in() {
        let riding = Passengers {
            known: true,
            riding: vec![
                Passenger { who: 4, with: 1 },
                Passenger { who: 9, with: 2 },
                Passenger { who: 5, with: 1 },
                Passenger { who: 6, with: 1 },
            ],
        };
        assert_eq!(riding.seat_of(4), Some((1, 0)));
        assert_eq!(riding.seat_of(5), Some((1, 1)));
        assert_eq!(riding.seat_of(6), Some((1, 2)));
        assert_eq!(riding.seat_of(9), Some((2, 0)));
        // A driver rides with nobody, nor does anyone on their feet.
        assert_eq!(riding.seat_of(1), None);
        assert_eq!(riding.seat_of(77), None);
        assert_eq!((riding.riders_of(1), riding.riders_of(2), riding.riders_of(4)), (3, 1, 0));
    }

    #[test]
    fn a_seat_is_offered_by_the_car_s_side_while_there_is_one_and_kept_a_little_further() {
        // The red sports car, 6.55 m long and 3.12 m wide, facing -z.
        let (shape, car) = (Shape::default(), car_at(10.0, 20.0, 0.0));
        let beside = |off: f32| Vec3::new(10.0 + 1.56 + off, 0.27, 20.0);
        assert!(offered(&shape, &car, beside(1.0), false, 0));
        assert!(offered(&shape, &car, beside(REACH - 0.05), false, cars::PASSENGERS - 1));
        // A step further: not yet; and with its bubble up, still.
        assert!(!offered(&shape, &car, beside(REACH + 0.2), false, 0));
        assert!(offered(&shape, &car, beside(REACH + 0.2), true, 0));
        assert!(!offered(&shape, &car, beside(KEEP_REACH + 0.2), true, 0));
        // Every seat taken: none.
        assert!(!offered(&shape, &car, beside(1.0), false, cars::PASSENGERS));
        // By its nose, which is 3.71 m ahead of its middle, and not as far
        // from its middle to the side.
        assert!(offered(&shape, &car, Vec3::new(10.0, 0.27, 20.0 - 6.0), false, 0));
        assert!(!offered(&shape, &car, Vec3::new(10.0 + 6.0, 0.27, 20.0), false, 0));
        // On the floor above it, or a roof over it: not from there.
        assert!(!offered(&shape, &car, beside(1.0) + Vec3::Y * 3.0, false, 0));

        // With the car turned a quarter round, its side lies the other
        // way: the same place is by its nose now, within reach of it,
        // and a place as far from its middle the other way is not.
        let turned = car_at(10.0, 20.0, std::f32::consts::FRAC_PI_2);
        assert!(offered(&shape, &turned, Vec3::new(10.0 - 6.0, 0.27, 20.0), false, 0));
        assert!(!offered(&shape, &turned, Vec3::new(10.0, 0.27, 20.0 - 6.0), false, 0));
        // Further off than it was until 2026-12-06 (2.5 m, and kept to 3.2),
        // and a bigger bubble than any other.
        assert!(offered(&shape, &car, beside(3.0), false, 0) && offered(&shape, &car, beside(4.0), true, 0));
        assert!(BUBBLE_SIZE > 1.0 && BUBBLE_SIZE < 1.5);
    }

    #[test]
    fn the_bubble_stands_over_the_names_over_a_car_and_never_under_its_roof() {
        let (shape, car) = (Shape::default(), car_at(10.0, 20.0, 0.0));
        // The names stand 1.85 m over the road, the red sports car's roof
        // is 1.67 m up: over the names, wherever the screen has that.
        let head = Vec3::new(10.0, 0.27 + tags::OVER_HEAD, 20.0);
        let over = head + Vec3::new(0.05, 0.7, -0.1);
        assert_eq!(tip(Some(over), head, shape.roof(&car)), over);
        // A car whose roof is over its names (the pack's highest is 2.67
        // m): over the roof, on the same upright.
        let high = shape.as_high_as(2.67);
        let raised = tip(Some(over), head, high.roof(&car));
        assert!((raised.y - (0.27 + 2.67 + TIP_UP)).abs() < 1e-5, "{raised}");
        assert_eq!((raised.x, raised.z), (over.x, over.z));
        // Out of the camera's sight: a little over where the names stand.
        assert_eq!(tip(None, head, shape.roof(&car)), head + Vec3::Y * UNSEEN_RISE);

        // Someone in the car is saying something, whose bubble stands
        // over the names as well: over that, while it is up; and over the
        // taller, with two of them speaking. The camera looks down at the
        // car, so "up" leans back.
        let up = Quat::from_rotation_x(-0.5) * Vec3::Y;
        let (short, tall) = (over + up * 0.3, over + up * 0.9);
        assert_eq!(clear_of_words(over, [].into_iter(), up), over);
        assert_eq!(clear_of_words(over, [short].into_iter(), up), short);
        assert_eq!(clear_of_words(over, [short, tall].into_iter(), up), tall);
        assert_eq!(clear_of_words(over, [tall, short].into_iter(), up), tall);
        // A bubble still popping up, lower than the names' top: as it was.
        assert_eq!(clear_of_words(over, [over - up * 0.2].into_iter(), up), over);
    }

    #[test]
    fn you_get_out_beside_the_car_where_there_is_ground_and_nothing_in_the_way() {
        let (shape, car) = (Shape::default(), car_at(10.0, 20.0, 0.0));
        let middle = Vec3::new(10.0, 0.27, 20.0);
        let level = |_: Vec2, _: f32| Some(0.27);
        let open = |_: Vec3, _: Vec3| true;
        // On open ground: by its right side, clear of it, on the ground.
        // (Facing -z, its right is +x.)
        let right = out_at(&shape, &car, middle, level, open);
        assert!((right.x - (10.0 + 1.56 + DOOR_CLEAR)).abs() < 1e-4, "{right}");
        assert_eq!(right.y, 0.27);
        // A wall along its right: by its left.
        let walled = |_: Vec3, to: Vec3| to.x < 10.5;
        let left = out_at(&shape, &car, middle, level, walled);
        assert!((left.x - (10.0 - 1.56 - DOOR_CLEAR)).abs() < 1e-4, "{left}");
        // The pond on its right, whose bed is far under it, and a kerb on
        // its left, which is stepped up onto.
        let pond = |at: Vec2, _: f32| Some(if at.x > 10.5 { -1.4 } else { 0.52 });
        let kerb = out_at(&shape, &car, middle, pond, open);
        assert!(kerb.x < 10.0 && (kerb.y - 0.52).abs() < 1e-6, "{kerb}");
        // No ground at either side, as on a bridge over the sea: behind it.
        let bridge = |at: Vec2, _: f32| ((at.x - 10.0).abs() < 1.0).then_some(0.27);
        let behind = out_at(&shape, &car, middle, bridge, open);
        assert!((behind.z - (20.0 + 2.84 + DOOR_CLEAR)).abs() < 1e-4 && (behind.x - 10.0).abs() < 1e-4, "{behind}");
        // Shut in all round: where its middle is.
        assert_eq!(out_at(&shape, &car, middle, level, |_, _| false), middle);
        assert_eq!(out_at(&shape, &car, middle, |_, _| None, open), middle);
    }
}
