//! Driving your own RC Bomb's car, online and off (since 2026-12-13;
//! Hajun: "the camera is now centered toward that rcbombcar - it only moves
//! when u move it with joystick so if u dont move joystick it stays still,
//! and it can fall off map, but instead of rotating wide like car, it
//! should be very similar to player rotation like almost instant so make
//! it same as player movement rotation style ... your ui attack/sword
//! button is now a bomb button, and you control the rcbombcar with a
//! joystick ... during this time, you should only see the joystick, the
//! bomb button, and jump button, nothing else ... after explosion, u stay
//! for a bit to see the explosion and the effects like 0.6s, and then the
//! camera goes back to where u are and ur ui and movement is restored").
//!
//! From the moment your car is out ([`CarOut`] for your seat: the server's
//! word online, your own game's offline) until [`RC_BACK`] after it is gone
//! ([`CarOver`]):
//!
//! - **the stick moves the car as it moves a body**: the same mover
//!   (`crate::Motion`, what `move_bodies` moves every body by), from an
//!   `Intent` read as yours is (`read_player_input`: the stick by the
//!   camera, or the keys), at the car's speed ([`RC_SPEED`]), turning as a
//!   body turns, jumping as a body jumps (the jump button, Space), falling
//!   off what it drives off; in nobody's way, as every unit is, but bumping
//!   into what stands fixed as a body does. Your body stands where you left
//!   it (`Frozen`, not placed: it can still be hit and knocked), and so does
//!   the car while you lie flat or asleep;
//! - offline the car is put where it has got to in your game's units;
//!   online it is drawn where it has got to (`Frozen`, placed, on its
//!   entity, which `net::smooth` leaves be), and where it is told to the
//!   server 15 times a second while it moves ([`Asked::Drive`]), which puts
//!   it back if it could not have gone there ([`CarPutBack`]);
//! - **the sword's button is the bomb** ([`Asked::Bomb`] online, its unit
//!   ended offline), the dynamite on it, its seconds left over it as a
//!   potion's are; the camera is over the car (`crate::Lookout`, as
//!   Spectate's is, `arena::out`); and every other button, the chat, the
//!   minimap, your name, health and purse, the board, a shop's window and
//!   the compass are put away ([`put_away`]), and come back as they were.

use std::collections::HashMap;

use bevy::prelude::*;
use roundtown_net::bridge_wars::black::rc::{Asked, RC_BACK, RC_SPEED};
use roundtown_net::bridge_wars::units::UnitEnd;
use roundtown_net::{Ask as NetAsk, UnitSeen};

use super::super::super::{Alert, Board, Game};
use crate::black::rc::{CarOut, CarOver, CarPutBack};
use crate::clock::TownClock;
use crate::hud::{self, PunchButton, RoundTheJump, TopBar};
use crate::island::{self, Islands, Venue};
use crate::ui::{fill, ui};
use crate::{
    Collider, Frozen, Ground, Intent, JumpButtonVisual, Lookout, MOVE_SPEED, Motion, Player, PlayerJump, PunchPressed, STICK_DEADZONE,
    Shove, Squashed, ThirdPersonCamera, TouchControls, camera_ahead,
};

/// How often the car's place is told to the server while it moves, a
/// second: as often as your body's (`net::TICK_HZ`).
const TELLS_A_SECOND: f32 = 15.0;
/// How far the car has to have gone, or turned, since it was last told,
/// to be told again, in metres and radians.
const MOVED: f32 = 0.01;
/// How big the seconds over the bomb button are, a share of the short
/// side of the screen: a potion's (`hud::UTILITY_TIMER_TEXT`).
const SECONDS_TEXT: f32 = 3.0;
/// How long an online car you drive may be gone from this device before
/// it is taken for over, if the server's word of it never comes, in
/// seconds (mine).
const LOST_FOR: f32 = 1.5;

/// Your car, while you drive it and for [`RC_BACK`] after.
#[derive(Resource, Default)]
pub(crate) struct Driving(Option<Wheel>);

/// What driving one car keeps: which unit, on which venue, where it is (the
/// mover's own, a body's), until when it goes by the town's clock, how long
/// it has been over (after it has gone, looking on at where it went), what
/// was last told the server and how long ago, whether this froze your body
/// (and so lets it go), the car's own entity online and how long it has
/// been gone from here.
struct Wheel {
    id: u32,
    venue: Venue,
    place: Transform,
    jump: PlayerJump,
    shove: Shove,
    until: f64,
    over: Option<f32>,
    told: (Vec3, f32),
    since_told: f32,
    froze: bool,
    online: bool,
    entity: Option<Entity>,
    lost: f32,
}

/// The bomb button's seconds, over the sword's button while you drive: the
/// box they stand in, a child of the button, and the words.
#[derive(Component)]
struct SecondsBox;
#[derive(Component)]
struct Seconds;

/// What was put away for the drive, to come back as it was: each node's
/// display, and the sword's button's picture and tint.
#[derive(Default)]
struct PutAway {
    shown: HashMap<Entity, Display>,
    picture: Option<(Entity, Handle<Image>, Color)>,
    bomb: Option<Handle<Image>>,
}

pub(in crate::arena) fn plugin(app: &mut App) {
    app.init_resource::<Driving>().add_systems(
        Update,
        (begin, steer, put_away)
            .chain()
            .after(crate::move_bodies)
            .after(super::super::super::out::look_on)
            .before(super::super::super::say_notices)
            .before(crate::follow_camera),
    );
}

/// The yaw a transform faces at: -Z turned by it.
fn yaw_of(place: &Transform) -> f32 {
    place.rotation.to_euler(EulerRot::YXZ).0
}

/// Takes your car as it comes out (yours by your seat, and not while the
/// computer plays it, `arena::watch`): your body held where it stands;
/// marks it over as it goes; and puts it where the server says.
#[allow(clippy::too_many_arguments)]
fn begin(
    game: Option<Res<Game>>,
    mut out: MessageReader<CarOut>,
    mut over: MessageReader<CarOver>,
    mut back: MessageReader<CarPutBack>,
    me: Query<(Entity, &Venue, Has<Frozen>), With<Player>>,
    mut driving: ResMut<Driving>,
    mut commands: Commands,
) {
    for car in out.read().copied() {
        let Some(game) = game.as_deref().filter(|game| car.seat == game.me && !game.watched) else {
            continue;
        };
        let Ok((you, &venue, frozen)) = me.single() else {
            continue;
        };
        if driving.0.as_ref().is_some_and(|wheel| wheel.id == car.id) {
            continue;
        }
        info!("driving car {} from {:.1}", car.id, car.at);
        if !frozen {
            commands.entity(you).insert(Frozen { placed: false });
        }
        let froze = !frozen || driving.0.as_ref().is_some_and(|wheel| wheel.froze);
        driving.0 = Some(Wheel {
            id: car.id,
            venue,
            place: Transform::from_translation(car.at).with_rotation(Quat::from_rotation_y(car.yaw)),
            jump: PlayerJump::default(),
            shove: Shove::default(),
            until: car.until,
            over: None,
            told: (car.at, car.yaw),
            since_told: 0.0,
            froze,
            online: game.online,
            entity: None,
            lost: 0.0,
        });
    }
    for car in over.read().copied() {
        if let Some(wheel) = driving.0.as_mut().filter(|wheel| wheel.id == car.id && wheel.over.is_none()) {
            info!("seat {}'s car {} over at {:.1}, blew {}", car.seat, car.id, car.at, car.blew);
            wheel.over = Some(0.0);
            wheel.place.translation = car.at;
        }
    }
    for car in back.read().copied() {
        if let Some(wheel) = driving.0.as_mut().filter(|wheel| wheel.id == car.id && wheel.over.is_none()) {
            wheel.place = Transform::from_translation(car.at).with_rotation(Quat::from_rotation_y(car.yaw));
            wheel.jump = PlayerJump::default();
            wheel.told = (car.at, car.yaw);
        }
    }
}

/// A frame of your car: driven by the stick (or the keys) as your body
/// would be, at its speed, and its jump; put where it has got to; told to
/// the server while it moves; its bomb at the sword's button (or F); the
/// camera over it. After it is gone, the camera stays where it went for
/// [`RC_BACK`], then comes back to you, and your body is let go. All of it
/// at once if the game is gone or over.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn steer(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    controls: Res<TouchControls>,
    islands: Res<Islands>,
    shops: Option<Res<crate::market::Shops>>,
    game: Option<ResMut<Game>>,
    mut pressed: MessageReader<PunchPressed>,
    me: Query<(Entity, &Venue, Has<Squashed>), With<Player>>,
    cameras: Query<&Transform, (With<ThirdPersonCamera>, Without<Player>, Without<UnitSeen>)>,
    fixed: Query<(&Transform, &Collider, &Venue), (Without<Intent>, Without<UnitSeen>)>,
    mut drawn: Query<(Entity, &UnitSeen, &mut Transform, Has<Frozen>), Without<Player>>,
    mut requests: MessageWriter<NetAsk>,
    mut lookout: ResMut<Lookout>,
    mut driving: ResMut<Driving>,
    mut commands: Commands,
) {
    let bombed = pressed.read().count() > 0 || keyboard.just_pressed(KeyCode::KeyF);
    let Some(wheel) = driving.0.as_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let you = me.single().ok();
    let in_game = game.as_deref().is_some_and(|game| game.playing() && game.online == wheel.online)
        && you.is_some_and(|(_, venue, _)| *venue == wheel.venue);
    // Over and looked on at long enough, or the game gone: back to you.
    if let Some(over) = &mut wheel.over {
        *over += dt;
    }
    if !in_game || wheel.over.is_some_and(|over| over >= RC_BACK) {
        info!("done with car {}", wheel.id);
        if wheel.froze
            && let Some((you, ..)) = you
        {
            commands.entity(you).remove::<Frozen>();
        }
        if let Some(car) = wheel.entity {
            commands.entity(car).try_remove::<Frozen>();
        }
        driving.0 = None;
        lookout.set_if_neq(Lookout(None));
        return;
    }
    lookout.set_if_neq(Lookout(Some(wheel.place.translation)));
    if wheel.over.is_some() {
        return;
    }
    let mut game = game.expect("in a game");
    let lying = you.is_some_and(|(_, _, lying)| lying);
    // Online, the car's own entity, held where you drive it; gone from here
    // too long, taken for over.
    if wheel.online {
        let car = drawn.iter().find(|(_, seen, ..)| seen.id == wheel.id).map(|(car, _, _, frozen)| (car, frozen));
        match car {
            Some((car, frozen)) => {
                wheel.lost = 0.0;
                wheel.entity = Some(car);
                if !frozen {
                    commands.entity(car).insert(Frozen { placed: true });
                }
            }
            None => {
                wheel.lost += dt;
                if wheel.lost > LOST_FOR {
                    wheel.over = Some(0.0);
                    return;
                }
            }
        }
    } else if game.units.get(wheel.id).is_none() {
        // Offline it has ended this frame: its end is told next.
        return;
    }
    // The bomb: ended here offline, asked online, as the place it has got
    // to is told first. Not while you lie flat or asleep.
    if bombed && !lying {
        info!("the bomb of car {}", wheel.id);
        if wheel.online {
            let (at, yaw) = (wheel.place.translation, yaw_of(&wheel.place));
            requests.write(NetAsk::Rc(Asked::Drive { id: wheel.id, at: at.to_array(), yaw }));
            requests.write(NetAsk::Rc(Asked::Bomb { id: wheel.id }));
        } else {
            let me = game.me;
            game.units.end(wheel.id, UnitEnd::Ended, Some(me));
        }
        return;
    }
    // The stick, by the camera, as yours is read (`read_player_input`).
    let ahead = cameras.single().map_or(Vec3::NEG_Z, camera_ahead);
    let right = ahead.cross(Vec3::Y);
    let stick = controls.stick_value;
    let mut wish = Vec3::ZERO;
    if stick.length() >= STICK_DEADZONE {
        wish = right * stick.x + ahead * stick.y;
    } else {
        for (key, way) in [(KeyCode::KeyW, ahead), (KeyCode::KeyS, -ahead), (KeyCode::KeyA, -right), (KeyCode::KeyD, right)] {
            if keyboard.pressed(key) {
                wish += way;
            }
        }
    }
    let scale = if stick.length() >= STICK_DEADZONE { stick.length().min(1.0) } else if wish != Vec3::ZERO { 1.0 } else { 0.0 };
    let intent = if lying {
        Intent {
            sprint: RC_SPEED / MOVE_SPEED,
            ..default()
        }
    } else {
        Intent {
            walk: wish.normalize_or_zero() * scale,
            jump: keyboard.just_pressed(KeyCode::Space) || controls.jump_just_pressed,
            sprint: RC_SPEED / MOVE_SPEED,
            ..default()
        }
    };
    if let Some(island) = islands.get(wheel.venue) {
        let solids: Vec<(Vec3, Collider)> =
            fixed.iter().filter(|(.., venue)| **venue == wheel.venue).map(|(at, collider, _)| (at.translation, *collider)).collect();
        let motion = Motion {
            ground: Ground {
                island,
                decks: &[],
                bottomless: island::bottomless(wheel.venue),
                // The car keeps to the ground under a stand's roof as a
                // body does (`market::Roof`): it jumps as one.
                roofs: shops.as_deref().map_or(&[], |shops| shops.roofs(wheel.venue)),
            },
            solids: &solids,
            stays_ashore: false,
            dt,
            elapsed: time.elapsed_secs(),
            melee: ui().melee,
        };
        motion.step(&mut wheel.place, &mut wheel.jump, &mut wheel.shove, &intent);
    }
    let (at, yaw) = (wheel.place.translation, yaw_of(&wheel.place));
    if wheel.online {
        if let Some(car) = wheel.entity
            && let Ok((.., mut place, _)) = drawn.get_mut(car)
        {
            place.set_if_neq(wheel.place);
        }
        wheel.since_told += dt;
        let moved = at.distance(wheel.told.0) > MOVED || (yaw - wheel.told.1).abs() > MOVED;
        if moved && wheel.since_told >= 1.0 / TELLS_A_SECOND {
            requests.write(NetAsk::Rc(Asked::Drive { id: wheel.id, at: at.to_array(), yaw }));
            wheel.told = (at, yaw);
            wheel.since_told = 0.0;
        }
    } else if game.units.get(wheel.id).is_some_and(|unit| unit.at() != at || unit.body.yaw != yaw) {
        game.units.put(wheel.id, at, yaw);
    }
}

/// While you drive (and until you are given back your body), every button
/// but the stick, the jump and the sword's is put away, and so are the
/// chat, the top bar (your name, health and purse, the minimap), the
/// board, the lines up, a shop's window and the compass's arrow and words
/// (Hajun: "nothing else"; until the checker's mend of 2026-12-13 the
/// compass was left up), each node's display kept to come back as it was;
/// the sword's button is the bomb, the dynamite on it in the RC Bomb's
/// colour, and over it the seconds the car has left. Each written only as
/// it changes; all of it back as you are given back your body.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn put_away(
    driving: Res<Driving>,
    town: Res<TownClock>,
    bars: Query<Entity, With<TopBar>>,
    rounds: Query<&Children, With<RoundTheJump>>,
    kept: Query<(), Or<(With<PunchButton>, With<JumpButtonVisual>)>>,
    others: Query<
        Entity,
        Or<(
            With<crate::chat::ChatRoot>,
            With<Board>,
            With<Alert>,
            With<crate::market::ShopWindow>,
            With<crate::compass::Needle>,
            With<crate::compass::Words>,
        )>,
    >,
    swords: Query<(Entity, &Children), With<PunchButton>>,
    mut pictures: Query<&mut ImageNode>,
    mut nodes: Query<&mut Node>,
    boxes: Query<Entity, With<SecondsBox>>,
    mut seconds: Query<&mut Text, With<Seconds>>,
    mut images: ResMut<Assets<Image>>,
    mut away: Local<PutAway>,
    mut commands: Commands,
) {
    let Some(wheel) = driving.0.as_ref() else {
        if away.shown.is_empty() && away.picture.is_none() {
            return;
        }
        for (node, display) in std::mem::take(&mut away.shown) {
            if let Ok(mut node) = nodes.get_mut(node) {
                node.display = display;
            }
        }
        if let Some((part, picture, tint)) = away.picture.take()
            && let Ok(mut image) = pictures.get_mut(part)
        {
            image.image = picture;
            image.color = tint;
        }
        for put in &boxes {
            commands.entity(put).despawn();
        }
        return;
    };
    let mut hidden: Vec<Entity> = bars.iter().chain(others.iter()).collect();
    for children in &rounds {
        hidden.extend(children.iter().filter(|child| !kept.contains(*child)));
    }
    for entity in hidden {
        if let Ok(mut node) = nodes.get_mut(entity)
            && node.display != Display::None
        {
            away.shown.entry(entity).or_insert(node.display);
            node.display = Display::None;
        }
    }
    // The bomb on the sword's button, and its seconds over it.
    let file = &ui().black.rc;
    let Some((sword, children)) = swords.iter().next() else {
        return;
    };
    let bomb = away.bomb.get_or_insert_with(|| images.add(hud::Picture::Dynamite.image())).clone();
    if let Some(part) = children.iter().find(|child| pictures.contains(*child))
        && let Ok(mut image) = pictures.get_mut(part)
        && image.image != bomb
    {
        if away.picture.is_none() {
            away.picture = Some((part, image.image.clone(), image.color));
        }
        image.image = bomb;
        image.color = file.picture;
    }
    let left = if wheel.over.is_some() { 0.0 } else { (wheel.until - town.now()).max(0.0) as f32 };
    let said = if left > 0.0 { fill(&file.seconds, &[("seconds", &format!("{}", left.ceil() as u32))]) } else { String::new() };
    match seconds.iter_mut().next() {
        Some(mut text) => {
            if text.0 != said {
                text.0 = said;
            }
        }
        None if boxes.is_empty() => {
            commands.spawn((
                SecondsBox,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(-50.0),
                    right: Val::Percent(-50.0),
                    bottom: Val::Percent(104.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(sword),
                children![(Seconds, hud::words(said, SECONDS_TEXT, ui().colours.text))],
            ));
        }
        None => {}
    }
}
