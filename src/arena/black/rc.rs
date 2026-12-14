//! An RC Bomb in a game this device runs, offline (since 2026-12-13; the
//! frame `bmcore`'s, filled by the `rc` lane): what it does, here as the
//! server does it online (`server/src/arena/black/rc.rs`). Its rules are
//! `roundtown_net::bridge_wars::black::rc`'s, its numbers first, Hajun's
//! words at its head; what is drawn of it, either way, is
//! `black/rc.rs`'s, and your own car's driving, either way, [`drive`]'s.
//!
//! Yours (`arena::use_things`) and the computer's players'
//! (`arena::drive_bots`, `Order::black`) come here as a `black::BlackUsed`
//! with `Use::Rc`, once `black::may_use` has allowed it: [`used`] reads
//! them, and the car comes out ([`comes_out`]) as a unit of kind `Car`
//! (`arena::units`), the RC Bomb spent. Yours is driven by your stick
//! ([`drive`]); a computer's player's by its mind (`Order::rc`, which
//! `drive_bots` hands on as a [`Steer`]). Each blows up at [`RC_SECS`],
//! as its driver dies or is out, as its health goes, as a bus runs it over
//! and at its bomb ([`step`]), and however it ends but out of the world
//! its blast is [`ended`]'s.

use bevy::prelude::*;
use roundtown_net::bridge_wars::black::rc::{
    Drive, RC_DAMAGE, RC_HEALTH, RC_PLANKS, RC_RADIUS, RC_SECS, blows, comes_out, reaches_anchor, steer,
};
use roundtown_net::bridge_wars::units::{UnitEnd, UnitKind};
use roundtown_net::chat::{Feed, Weapon};
use roundtown_net::{ARENA_TEAMS, Use, Utility, arena_team};

use super::super::units::{Blast, Gone};
use super::super::{Fed, Game, spawn_number};
use super::BlackUsed;
use crate::black::rc::{CarOut, CarOver};
use crate::clock::TownClock;
use crate::{Dead, Squashed};

pub(super) mod drive;

/// A frame of how a seat of the computer's drives its car
/// (`bots::Order::rc`), handed on by `arena::drive_bots`.
#[derive(Message, Clone, Copy, Debug)]
pub(in crate::arena) struct Steer {
    pub(in crate::arena) seat: usize,
    pub(in crate::arena) drive: Drive,
}

/// The cars out in this device's own game: which unit, whose seat, when it
/// blows up of itself (the fight's seconds), and how the mind of a seat of
/// the computer's last said to drive it. Forgotten with its game.
#[derive(Resource, Default)]
struct Cars {
    game: Option<u32>,
    cars: Vec<Car>,
}

#[derive(Clone, Copy, Debug)]
struct Car {
    id: u32,
    seat: usize,
    until: f32,
    drive: Drive,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Cars>().add_message::<Steer>().add_systems(
        Update,
        (used, step, ended).chain().after(crate::move_bodies).before(super::super::reap),
    );
    drive::plugin(app);
}

/// Each RC Bomb used, by whoever is in `seat` with their feet at `at`, in
/// this device's own game: refused while their car is out, and while they
/// lie flat or asleep or are dead (the server's `use_black` refuses those
/// for it); otherwise their car comes out in front of them on the ground
/// there, or at their feet ([`comes_out`], over the map the computer's
/// players keep, bridges and all), facing as they face, whole, the RC Bomb
/// spent, and everyone's device told ([`CarOut`]): yours to drive it.
fn used(
    mut used: MessageReader<BlackUsed>,
    game: Option<ResMut<Game>>,
    town: Res<TownClock>,
    mut cars: ResMut<Cars>,
    bodies: Query<(&Transform, Has<Dead>, Has<Squashed>)>,
    mut out: MessageWriter<CarOut>,
) {
    let Some(mut game) = game.filter(|game| !game.online && game.playing()) else {
        used.clear();
        return;
    };
    for BlackUsed { seat, at, used } in used.read().copied() {
        let Use::Rc = used else {
            continue;
        };
        if cars.cars.iter().any(|car| car.seat == seat && game.units.get(car.id).is_some()) {
            info!("seat {seat} used Rc: false, its car is out");
            continue;
        }
        let body = game.bodies.get(seat).copied().flatten().and_then(|body| bodies.get(body).ok());
        let Some((place, dead, lying)) = body else {
            continue;
        };
        if dead || lying {
            info!("seat {seat} used Rc: false, dead {dead}, lying {lying}");
            continue;
        }
        let yaw = place.rotation.to_euler(EulerRot::YXZ).0;
        let nav = game.brains.as_deref().map(|brains| &brains.nav);
        let spot = comes_out(at, yaw, |across| nav.and_then(|nav| nav.ground(across)));
        if !game.outfits.spend(seat, Utility::RcBomb) {
            continue;
        }
        let id = game.units.make(UnitKind::Car, seat, spot, yaw, RC_HEALTH);
        let until = game.elapsed + RC_SECS;
        cars.cars.push(Car {
            id,
            seat,
            until,
            drive: Drive::default(),
        });
        info!("seat {seat} used Rc: true, car {id} out at {spot:.1}");
        out.write(CarOut {
            seat,
            id,
            at: spot,
            yaw,
            until: town.now() + f64::from(RC_SECS),
        });
    }
}

/// A frame of the cars of this device's own game: what the computer's
/// players' minds say of theirs ([`Steer`]: kept, its bomb at once unless
/// its driver lies); each whose clock has run out, or whose driver is dead
/// or out, ended, to blow up ([`ended`]); and each of the computer's
/// players' stepped over the map by what its mind last said ([`steer`]),
/// standing while its driver lies flat or asleep. Yours is your stick's
/// ([`drive`]).
fn step(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut cars: ResMut<Cars>,
    mut steering: MessageReader<Steer>,
    bodies: Query<(Has<Dead>, Has<Squashed>)>,
) {
    let Some(mut game) = game.filter(|game| !game.online) else {
        steering.clear();
        if cars.game.is_some() || !cars.cars.is_empty() {
            *cars = Cars::default();
        }
        return;
    };
    if cars.game != Some(game.id) {
        *cars = Cars {
            game: Some(game.id),
            cars: Vec::new(),
        };
    }
    if !game.playing() {
        steering.clear();
        return;
    }
    let game = &mut *game;
    let state = |seat: usize| -> (bool, bool) {
        let body = game.bodies.get(seat).copied().flatten().and_then(|body| bodies.get(body).ok());
        let (dead, lying) = body.unwrap_or((true, false));
        (dead || game.out.get(seat).copied().unwrap_or(true), lying)
    };
    let states: Vec<(bool, bool)> = (0..game.bodies.len()).map(state).collect();
    let state = |seat: usize| states.get(seat).copied().unwrap_or((true, false));
    for Steer { seat, drive } in steering.read().copied() {
        let Some(car) = cars.cars.iter_mut().find(|car| car.seat == seat) else {
            continue;
        };
        car.drive = Drive { blow: false, ..drive };
        if drive.blow && !state(seat).1 && game.units.end(car.id, UnitEnd::Ended, Some(seat)) {
            info!("seat {seat} blew up its car {}", car.id);
        }
    }
    let dt = time.delta_secs();
    let yours = |seat: usize| seat == game.me && !game.watched;
    for car in &mut cars.cars {
        if game.units.get(car.id).is_none() {
            continue;
        }
        let (gone, lying) = state(car.seat);
        if game.elapsed >= car.until || gone {
            info!("seat {}'s car {} blows up, its driver gone {gone}", car.seat, car.id);
            game.units.end(car.id, UnitEnd::Ended, Some(car.seat));
            continue;
        }
        if yours(car.seat) {
            continue;
        }
        let Some(brains) = game.brains.as_deref() else {
            continue;
        };
        let walk = match (lying, car.drive.to, game.units.get(car.id)) {
            (false, Some(to), Some(unit)) => steer(unit.at(), to),
            _ => Vec2::ZERO,
        };
        if let Some(unit) = game.units.get_mut(car.id) {
            unit.body.leap = car.drive.leap && !lying;
            if car.drive.jump && !lying {
                unit.body.jump(&brains.nav);
            }
        }
        car.drive.jump = false;
        game.units.step(car.id, &brains.nav, walk, dt);
    }
}

/// Each car of this device's own game that has ended (`units::Gone`):
/// forgotten, and, every way but out of the world ([`blows`]), blown up
/// where it was, its driver's doing, as the server's `Game::rc_blast` has
/// it: the planks within [`RC_PLANKS`], the traps lying there, whoever's,
/// [`RC_DAMAGE`] off every other team's anchor it reaches, and off every
/// player, unit and sentry of another team within [`RC_RADIUS`] (a
/// `units::Blast`, knocking harder than a fireball); drawn as a
/// fireball's. Everyone's device told ([`CarOver`]).
#[allow(clippy::too_many_arguments)]
fn ended(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut gone: MessageReader<Gone>,
    mut cars: ResMut<Cars>,
    mut bridges: ResMut<crate::bridge::Bridges>,
    mut blasts: MessageWriter<Blast>,
    mut fed: MessageWriter<Fed>,
    mut over: MessageWriter<CarOver>,
    mut commands: Commands,
) {
    let Some(mut game) = game.filter(|game| !game.online) else {
        gone.clear();
        return;
    };
    for Gone(end) in gone.read().copied() {
        if end.kind != UnitKind::Car {
            continue;
        }
        let seat = usize::from(end.owner);
        cars.cars.retain(|car| car.id != end.id);
        let blew = blows(end.why);
        info!("seat {seat}'s car {} ended {:?} at {:.1}, blew {blew}", end.id, end.why, end.at);
        if blew {
            blast(&mut game, seat, end.at, time.elapsed_secs_f64(), &mut bridges, &mut blasts, &mut fed, &mut commands);
        }
        over.write(CarOver {
            seat,
            id: end.id,
            at: end.at,
            blew,
        });
    }
}

/// The blast of `seat`'s car at `at`, in this device's own game (the
/// server's `Game::rc_blast`, over again).
#[allow(clippy::too_many_arguments)]
fn blast(
    game: &mut Game,
    seat: usize,
    at: Vec3,
    now: f64,
    bridges: &mut crate::bridge::Bridges,
    blasts: &mut MessageWriter<Blast>,
    fed: &mut MessageWriter<Fed>,
    commands: &mut Commands,
) {
    let team = arena_team(seat);
    let nav = game.brains.as_deref_mut().map(|brains| &mut brains.nav);
    let holed = crate::dynamite::blow_within(bridges, nav, false, at.xz(), RC_PLANKS, seat as u8, now);
    if !holed.taken.is_empty() {
        info!("seat {seat}'s car took {} planks", holed.taken.len());
    }
    game.snares.blast(at, RC_PLANKS);
    let anchors = game.layout().anchors;
    for (other, &anchor) in anchors.iter().enumerate().take(ARENA_TEAMS) {
        let foot = game.brains.as_deref().and_then(|brains| brains.nav.ground(anchor)).unwrap_or(crate::island::LAND_TOP_OF_THE_ISLANDS);
        if other == usize::from(team) || game.anchors[other] <= 0.0 || !reaches_anchor(at, anchor, foot) {
            continue;
        }
        game.outfits.reveal(seat);
        game.anchors[other] = (game.anchors[other] - RC_DAMAGE).max(0.0);
        game.wards.struck(other);
        spawn_number(commands, Vec3::new(anchor.x, 1.2, anchor.y), RC_DAMAGE);
        info!("seat {seat}'s car took {RC_DAMAGE} off team {other}'s anchor");
        if game.anchors[other] <= 0.0 {
            fed.write(Fed(Feed::AnchorBroken {
                team: other as u8,
                by: seat as u8,
            }));
        }
    }
    blasts.write(Blast {
        at,
        radius: RC_RADIUS,
        team,
        by: seat,
        damage: RC_DAMAGE,
        with: Weapon::RcBomb,
        knocks: true,
    });
    crate::fire::burst(commands, at + Vec3::Y * 0.4, game.venue());
}
