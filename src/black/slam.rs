//! A Ground Slam as this device draws and hears it (since 2026-12-13;
//! Hajun's sheet: "ur player character will jump/lunge toward the center
//! of where u aimed it at and on landing, it will flatten every enemy
//! character in that radius for 2 seconds"), in a game the server runs or
//! this device's own (what it does offline is `arena/black/slam.rs`'s,
//! online `server/src/arena/black/slam.rs`'s). Its rules are
//! `roundtown_net::bridge_wars::black::slam`'s; its picture is
//! `hud/black.rs`'s, its words and colours `ui.ron`'s `black.slam`.
//!
//! **The leap** ([`Leapt`]): a body this device moves, yours, and offline
//! the computer's players' too, is carried along it ([`fly`]): out of
//! `move_bodies`' hands (`crate::Carried`), the stick, the jump and the
//! punch deaf meanwhile (`crate::Frozen`, not placed: yours is told to the
//! server all the way, as a walk is), facing the way it goes, through
//! anything; and put down where it comes down, onto this device's own
//! floor there, or falling on into the void as fast as it came down,
//! nothing of a knock in the air left on it. Online yours leaves the
//! ground as the server says it may (`Tell::Slam`), never before: an ask
//! it refuses does nothing here. Everyone else's you see fly as you see
//! them walk, by where their devices say they are.
//!
//! **The ring** ([`Ring`]): where one comes down a ring goes out to the
//! slam's reach in its slammer's team's colour and fades, mine in look:
//! yours and, offline, everyone's as each comes down here; online
//! everyone else's as the server says it came down (`Tell::Slammed`),
//! drawn as late as they are (`net::BEHIND`), as their body comes down.
//! Your own comes down with a thud (`sound::effects::PUNCH`, mine: the
//! sounds there are).

use std::f32::consts::FRAC_PI_2;

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy_replicon::prelude::Remote;
use roundtown_net::bridge_wars::black::slam::{Leap, SLAM_RADIUS};
use roundtown_net::{Tell, arena_team};

use crate::arena::{Fighting, InArena};
use crate::island::{Islands, Venue};
use crate::lobby::Seat;
use crate::{Carried, Dead, Frozen, Player, PlayerJump, Riding, Shove, Squashed, WalkCycle, range, sound};

/// How far over the floor the ring is drawn, in metres, to be over it and
/// not in it. Mine.
const RING_UP: f32 = 0.06;
/// How wide its band is, as a share of how far it has gone out. Mine.
const RING_BAND: f32 = 0.22;
/// How far out it is as it begins, in metres; how long it takes to go out
/// to the slam's reach and how long it is drawn at all, in seconds; and
/// how solid it is at first. Mine.
const RING_FROM: f32 = 0.4;
const RING_OUT: f32 = 0.25;
const RING_SECS: f32 = 0.5;
const RING_SOLID: f32 = 0.9;
/// How far over where it comes down this device's own floor is looked for,
/// in metres: the server's map of the ground and this device's island
/// are a little apart over a plank. Mine.
const FLOOR_REACH: f32 = 0.6;

/// The body in `seat` has left the ground on `leap`: offline as this
/// device's game has let it (`arena/black/slam.rs`), online yours as the
/// server has.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Leapt {
    pub(crate) seat: usize,
    pub(crate) leap: Leap,
}

/// A Ground Slam of whoever is in `seat` has come down at `at`: its ring,
/// `wait` seconds from now.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Ring {
    pub(crate) seat: usize,
    pub(crate) at: Vec3,
    pub(crate) wait: f32,
}

/// A body carried along a Ground Slam's leap, and how long it has been in
/// the air, in seconds.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Flying {
    pub(crate) leap: Leap,
    pub(crate) age: f32,
}

/// A ring going out where one came down, how long since, in seconds, and
/// its colour.
#[derive(Component)]
struct Going {
    age: f32,
    colour: Color,
}

/// The ring's shape, made once: a band one across at its outer edge.
#[derive(Resource)]
struct Look {
    ring: Handle<Mesh>,
}

pub(crate) fn plugin(app: &mut App) {
    app.add_message::<Leapt>()
        .add_message::<Ring>()
        .add_systems(Startup, load)
        // After the computer's players are moved (`arena::drive_bots`, which
        // leaves alone whoever is carried), before anyone else is.
        .add_systems(Update, (hear, take_off, fly).chain().after(crate::start_punch).before(crate::move_bodies))
        .add_systems(Update, rings.after(fly));
}

fn load(mut meshes: ResMut<Assets<Mesh>>, mut commands: Commands) {
    commands.insert_resource(Look {
        ring: meshes.add(Annulus::new(1.0 - RING_BAND, 1.0).mesh().resolution(64).build()),
    });
}

/// What the server tells this device of Ground Slams: yours is on, from
/// where your feet are now (it worked it out from where you were as you
/// asked, a moment ago); someone else's has come down.
fn hear(
    mut tells: MessageReader<Tell>,
    fighting: Res<Fighting>,
    me: Query<&Transform, With<Player>>,
    mut leapt: MessageWriter<Leapt>,
    mut rings: MessageWriter<Ring>,
) {
    for tell in tells.read() {
        match *tell {
            Tell::Slam { to, secs } => {
                let (Some(seat), Ok(feet)) = (fighting.seat, me.single()) else {
                    continue;
                };
                let leap = Leap {
                    from: feet.translation,
                    to: Vec3::from_array(to),
                    secs,
                };
                leapt.write(Leapt {
                    seat: usize::from(seat),
                    leap,
                });
            }
            Tell::Slammed { seat, at } => {
                rings.write(Ring {
                    seat: usize::from(seat),
                    at: Vec3::from_array(at),
                    wait: crate::net::BEHIND as f32,
                });
            }
            _ => {}
        }
    }
}

/// Each body that has left the ground on a leap is carried along it from
/// now on: online yours alone, offline whoever's seat it is. Off the roof
/// of a bus it rode, it rides it no longer: `move_bodies`, which alone
/// says what a body rides, leaves a carried one alone, and yours still
/// riding would be told to the server as a place on the bus, which its
/// move check refuses as you leave it (the slam checker's finding 2,
/// 2026-12-13).
#[allow(clippy::type_complexity)]
fn take_off(
    mut leapt: MessageReader<Leapt>,
    fighting: Res<Fighting>,
    mut bodies: Query<(Entity, Option<&Seat>, Has<Player>, Option<&mut Riding>), (With<WalkCycle>, Without<Remote>)>,
    mut commands: Commands,
) {
    for &Leapt { seat, leap } in leapt.read() {
        let body = bodies.iter_mut().find(|(_, on, mine, _)| {
            if fighting.online {
                *mine && fighting.seat.map(usize::from) == Some(seat)
            } else {
                on.is_some_and(|on| on.0 == seat)
            }
        });
        let Some((body, _, _, riding)) = body else {
            continue;
        };
        if let Some(mut riding) = riding {
            riding.set_if_neq(Riding(None));
        }
        commands
            .entity(body)
            .insert((Flying { leap, age: 0.0 }, Frozen { placed: false }, Carried));
    }
}

/// Carries every body on a leap along it, and puts it down where it comes
/// down. One that has died or been laid down in the air, or is no longer
/// in the fight, is let go of where it is, to fall as it would.
#[allow(clippy::type_complexity)]
fn fly(
    time: Res<Time>,
    fighting: Res<Fighting>,
    islands: Res<Islands>,
    mut bodies: Query<(
        Entity,
        &mut Transform,
        &Venue,
        &mut Flying,
        &mut Shove,
        &mut PlayerJump,
        (Has<Dead>, Has<Squashed>, Has<Player>, Option<&Seat>),
    )>,
    mut rings: MessageWriter<Ring>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (body, mut place, venue, mut flying, mut shove, mut jump, (dead, flat, mine, seat)) in &mut bodies {
        if dead || flat || !venue.is_arena() {
            commands.entity(body).try_remove::<(Flying, Frozen, Carried)>();
            continue;
        }
        flying.age += dt;
        let leap = flying.leap;
        let turn = Quat::from_rotation_y(leap.heading());
        if place.rotation != turn {
            place.rotation = turn;
        }
        if !leap.down(flying.age) {
            place.translation = leap.at(flying.age);
            continue;
        }
        // Down: onto this device's floor there, or on into the void.
        let floor = islands.get(*venue).and_then(|island| island.floor(leap.to.xz(), leap.to.y + FLOOR_REACH));
        place.translation = Vec3::new(leap.to.x, floor.unwrap_or(leap.to.y), leap.to.z);
        shove.across = Vec2::ZERO;
        jump.velocity_y = if floor.is_some() { 0.0 } else { leap.rising(leap.secs) };
        commands.entity(body).try_remove::<(Flying, Frozen, Carried)>();
        let seat = if mine { fighting.seat.map(usize::from) } else { seat.map(|seat| seat.0) };
        if fighting.online && !mine {
            continue;
        }
        if let Some(seat) = seat {
            rings.write(Ring {
                seat,
                at: place.translation,
                wait: 0.0,
            });
        }
        if mine {
            sound::effects::play(&sound::effects::PUNCH);
        }
    }
}

/// Puts each ring up as its wait is over, goes out and fades, and takes it
/// down once it has.
#[allow(clippy::too_many_arguments)]
fn rings(
    time: Res<Time>,
    look: Option<Res<Look>>,
    fighting: Res<Fighting>,
    mut coming: MessageReader<Ring>,
    mut waiting: Local<Vec<Ring>>,
    mut going: Query<(Entity, &mut Going, &mut Transform, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    waiting.extend(coming.read().copied());
    let Some(look) = look else {
        return;
    };
    let file = crate::ui::ui();
    for ring in std::mem::take(&mut *waiting) {
        if ring.wait > 0.0 {
            waiting.push(Ring { wait: ring.wait - dt, ..ring });
            continue;
        }
        let Some(venue) = fighting.venue else {
            continue;
        };
        let colour = file.colours.arena.team(arena_team(ring.seat));
        commands.spawn((
            Going { age: 0.0, colour },
            InArena,
            venue,
            Name::new("Ground Slam's ring"),
            Mesh3d(look.ring.clone()),
            MeshMaterial3d(materials.add(range::look(colour.with_alpha(RING_SOLID)))),
            ring_at(ring.at, 0.0),
            // Shown with the island it is on (`island::show_where_i_am`).
            Visibility::Hidden,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
    for (entity, mut ring, mut place, material) in &mut going {
        ring.age += dt;
        if ring.age >= RING_SECS {
            materials.remove(&material.0);
            commands.entity(entity).despawn();
            continue;
        }
        let scale = Vec3::splat(out_at(ring.age));
        if place.scale != scale {
            place.scale = scale;
        }
        // Written only as it fades: `get_mut` has the material sent again
        // whether or not anything changed (the slam checker's finding 4,
        // 2026-12-13).
        let colour = range::bright(ring.colour.with_alpha(solid_at(ring.age)));
        if materials.get(&material.0).is_some_and(|drawn| drawn.base_color != colour)
            && let Some(mut drawn) = materials.get_mut(&material.0)
        {
            drawn.base_color = colour;
        }
    }
}

/// Where a ring is drawn, `age` seconds after it came down at `at`: flat
/// over the floor, as far out as [`out_at`] has it.
fn ring_at(at: Vec3, age: f32) -> Transform {
    Transform::from_translation(at + Vec3::Y * RING_UP)
        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
        .with_scale(Vec3::splat(out_at(age)))
}

/// How far out a ring is `age` seconds after it came down, in metres: out
/// fast and slowing, to the slam's reach, and there until it is gone.
fn out_at(age: f32) -> f32 {
    let done = (age / RING_OUT).clamp(0.0, 1.0);
    RING_FROM + (SLAM_RADIUS - RING_FROM) * (1.0 - (1.0 - done).powi(3))
}

/// How solid a ring is `age` seconds after it came down: as solid as it
/// begins until it is out, and fading to nothing by the end.
fn solid_at(age: f32) -> f32 {
    let fading = ((age - RING_OUT) / (RING_SECS - RING_OUT)).clamp(0.0, 1.0);
    RING_SOLID * (1.0 - fading)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_goes_out_to_the_slam_s_reach_and_fades_to_nothing() {
        assert!((out_at(0.0) - RING_FROM).abs() < 1e-6);
        assert!((out_at(RING_OUT) - SLAM_RADIUS).abs() < 1e-6);
        assert!((out_at(RING_SECS) - SLAM_RADIUS).abs() < 1e-6);
        assert!(out_at(RING_OUT / 2.0) > (RING_FROM + SLAM_RADIUS) / 2.0, "out fast and slowing");
        assert_eq!(solid_at(0.0), RING_SOLID);
        assert_eq!(solid_at(RING_OUT), RING_SOLID);
        assert!(solid_at(RING_SECS) <= 0.0);
        // Lying flat, facing up.
        let flat = ring_at(Vec3::ZERO, 0.0).rotation * Vec3::Z;
        assert!((flat - Vec3::Y).length() < 1e-5, "{flat}");
    }

    #[test]
    fn a_body_that_leaves_the_ground_off_a_bus_it_rode_rides_it_no_longer() {
        // The slam checker's finding 2 (2026-12-13): online, yours leaps
        // off the roof of a bus it rode. Carried, it is out of
        // `move_bodies`' hands, which alone says what a body rides; still
        // riding the bus, every place of it told to the server would be a
        // place on the bus (`net::spot_of`), which the move check refuses
        // as it leaves it, putting it back on the bus move after move.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Messages<Leapt>>();
        world.insert_resource(Fighting {
            online: true,
            seat: Some(0),
            ..default()
        });
        let bus = world.spawn_empty().id();
        let body = world.spawn((Player, WalkCycle::default(), Transform::default(), Riding(Some(bus)))).id();
        world.write_message(Leapt {
            seat: 0,
            leap: Leap {
                from: Vec3::new(0.0, 3.2, 0.0),
                to: Vec3::new(0.0, 0.25, -6.0),
                secs: 0.66,
            },
        });
        world.run_system_once(take_off).unwrap();
        assert!(world.get::<Flying>(body).is_some(), "in the air");
        assert_eq!(world.get::<Riding>(body).map(|riding| riding.0), Some(None), "riding nothing");
    }
}
