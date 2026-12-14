//! A Ground Slam in a game this device runs, offline (since 2026-12-13;
//! Hajun's sheet: "ur player character will jump/lunge toward the center
//! of where u aimed it at and on landing, it will flatten every enemy
//! character in that radius for 2 seconds. you cannot escape by jumping,
//! but u can escape if u used leap potion and jumped"; and later that
//! night, "groundslam should deal some damage too like maybe 20dmg"):
//! what it does, here as the server does it online
//! (`server/src/arena/black/slam.rs`). Its rules are
//! `roundtown_net::bridge_wars::black::slam`'s; what is drawn of it,
//! either way, `black/slam.rs`'s, which flies the body.
//!
//! Yours (`arena::use_things`) and the computer's players'
//! (`arena::drive_bots`, `Order::black`) come here as a `black::BlackUsed`
//! with `Use::Slam { heading, far }`, once `black::may_use` has allowed it:
//! [`used`] refuses it, nothing spent, to whoever is dead, lying flat or
//! asleep, held by a trap, drinking, driving an RC car or in the air on
//! one already, or fallen so far under where it would come down that it
//! climbs too far (`Leap::climbs_too_far`, as the server refuses it; the
//! slam checker's, 2026-12-13); and otherwise spends one, works the leap
//! out over the
//! computer's own map of the ground and the bridges (`nav`), and has the
//! body fly ([`Leapt`]). [`land`] keeps each in the air by the game's own
//! time, carries a computer's player's brain along with its body
//! (`Squad::carried`), and as it comes down lays down whoever is there
//! ([`slam::lands_on`]): the 20 off each player through their shield, the
//! slammer's kill, flat 2 s, whoever slept woken and flat instead; sudden
//! death's zombies flat and unhurt; the walking units of other teams hurt
//! and flat. A slammer killed or laid down in the air lays nobody down.

use bevy::prelude::*;
use roundtown_net::bridge_wars::black::slam::{self, Leap, SLAM_DAMAGE, SLAM_FLAT};
use roundtown_net::bridge_wars::Down;
use roundtown_net::bridge_wars::units::UnitKind;
use roundtown_net::chat::Weapon;
use roundtown_net::{ARENA_SEATS, Use, Utility, arena_team};

use super::super::{Fed, Game, Health, offline_fight, spawn_number, squash};
use super::BlackUsed;
use crate::black::slam::Leapt;
use crate::island::{Island, Islands, Venue};
use crate::lobby::Seat;
use crate::{Dead, Drinking, Squashed, WalkCycle};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Flights>()
        .add_systems(Update, used)
        .add_systems(Update, land.after(crate::move_bodies).before(super::super::reap));
}

/// Every Ground Slam in the air in this device's own game: whose, its way,
/// and how long it has been going, in seconds.
#[derive(Resource, Default)]
struct Flights(Vec<(usize, Leap, f32)>);

/// Each Ground Slam used, by whoever is in `seat` with their feet at `at`,
/// `heading` (radians, as a plank heads) and `far` (metres, within
/// `SLAM_NEAREST` to `SLAM_FURTHEST`, as the button clamps it), in this
/// device's own game: refused, nothing spent, as the server refuses it
/// (and drinking, which the server cannot know of and the button puts
/// down, `utility`); otherwise one spent, and off they go.
#[allow(clippy::type_complexity)]
fn used(
    mut used: MessageReader<BlackUsed>,
    game: Option<ResMut<Game>>,
    islands: Res<Islands>,
    bodies: Query<(&Seat, &Venue, Has<Dead>, Has<Squashed>, Has<Drinking>), With<WalkCycle>>,
    mut flights: ResMut<Flights>,
    mut leapt: MessageWriter<Leapt>,
) {
    if !offline_fight(&game) {
        used.clear();
        if !flights.0.is_empty() {
            flights.0.clear();
        }
        return;
    }
    let mut game = game.expect("checked");
    let game = &mut *game;
    for BlackUsed { seat, at, used } in used.read().copied() {
        let Use::Slam { heading, far } = used else {
            continue;
        };
        let Some((_, &venue, ..)) = bodies
            .iter()
            .find(|&(on, venue, dead, flat, drinking)| on.0 == seat && venue.is_arena() && !dead && !flat && !drinking)
        else {
            continue;
        };
        if flights.0.iter().any(|&(flying, ..)| flying == seat)
            || game.snares.hold(seat).is_some()
            || !game.units.owned(seat, UnitKind::Car).is_empty()
        {
            continue;
        }
        let leap = {
            let nav = game.brains.as_deref().map(|brains| &brains.nav);
            let island = islands.get(venue);
            Leap::aimed(at, heading, far, |across| match nav {
                Some(nav) => nav.ground(across),
                None => island.and_then(|island| island.floor(across, at.y + slam::SLAM_HIGH)),
            })
        };
        if leap.climbs_too_far() || !game.outfits.spend(seat, Utility::Slam) {
            continue;
        }
        info!("seat {seat} leapt from {:.1} to {:.1}, {:.2} s", leap.from, leap.to, leap.secs);
        flights.0.push((seat, leap, 0.0));
        leapt.write(Leapt { seat, leap });
    }
}

/// Each Ground Slam in the air goes on by the game's own time, a computer's
/// player's brain carried along with its body; and each that comes down
/// lays down whoever is there. One whose slammer has died or been laid
/// down is over where they are.
#[allow(clippy::type_complexity)]
fn land(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    islands: Res<Islands>,
    mut flights: ResMut<Flights>,
    mut bodies: Query<
        (Entity, &Transform, &Venue, &Seat, Option<&mut Health>, Option<&Squashed>, Has<Dead>),
        (With<WalkCycle>, Without<roundtown_net::UnitSeen>),
    >,
    // Whoever a Life Grip pulls (`black::grip`): their slam is over.
    pulled: Query<&Seat, With<crate::black::grip::Flight>>,
    mut fed: MessageWriter<Fed>,
    mut commands: Commands,
) {
    if flights.0.is_empty() || !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    let game = &mut *game;
    let dt = time.delta_secs();
    let (me, watched, elapsed) = (game.me, game.watched, game.elapsed);
    for (seat, leap, mut age) in std::mem::take(&mut flights.0) {
        let Some((_, place, &venue, _, _, flat, dead)) = bodies.iter().find(|(.., on, _, _, _)| on.0 == seat) else {
            continue;
        };
        let computers = seat != me || watched;
        // Pulled out of the air by a Life Grip: the pull has them, and
        // this comes down on nobody (the integrator's, at the merge of the
        // two, 2026-12-14; the pull's own end tells the brain where it is).
        if pulled.iter().any(|on| on.0 == seat) {
            continue;
        }
        if dead || flat.is_some() {
            if computers && let Some(brains) = game.brains.as_deref_mut() {
                brains.squad.carried(seat, place.translation, leap.heading(), elapsed);
            }
            continue;
        }
        age += dt;
        let down = leap.down(age);
        if computers && let Some(brains) = game.brains.as_deref_mut() {
            brains.squad.carried(seat, leap.at(age), leap.heading(), elapsed);
        }
        if !down {
            flights.0.push((seat, leap, age));
            continue;
        }
        // Down: whoever is there, by the one rule.
        let team = arena_team(seat);
        let at = leap.to;
        let island = islands.get(venue);
        let mut laid = 0;
        let mut hurt: Vec<(Entity, usize, Vec3, bool)> = Vec::new();
        for (body, place, venue, on, health, _, dead) in &bodies {
            let victim = on.0;
            if victim == seat || dead || !venue.is_arena() {
                continue;
            }
            let zombie = victim >= ARENA_SEATS;
            let feet = place.translation;
            let leaping = !zombie && game.outfits.kit(victim).leaping(elapsed);
            let their = (!zombie).then(|| arena_team(victim));
            if slam::lands_on(team, at, their, feet, leaping, ground(game, island, feet)) {
                hurt.push((body, victim, feet, zombie || health.is_none()));
            }
        }
        for (body, victim, feet, unhurt) in hurt {
            let Ok((.., health, lying, _)) = bodies.get_mut(body) else {
                continue;
            };
            if !unhurt && let Some(mut health) = health {
                let damage = game.outfits.through(victim, SLAM_DAMAGE);
                game.outfits.reveal(victim);
                health.take(damage);
                if let Some(said) = game.struck(victim, seat, Weapon::Slam, feet, health.gone()) {
                    fed.write(said);
                }
                spawn_number(&mut commands, feet, damage);
                if health.gone() {
                    let dead = game.die(victim);
                    commands.entity(body).insert(dead);
                    laid += 1;
                    continue;
                }
            }
            if squash::lay_down(&mut commands, body, lying, Down::Slammed, SLAM_FLAT) {
                laid += 1;
            }
        }
        // The walking units of other teams (a Knight, a Graveyard's
        // zombie), as the server lays them down.
        let walkers: Vec<(u32, u8, Vec3, bool)> = game
            .units
            .all()
            .iter()
            .filter(|unit| unit.kind.walks())
            .map(|unit| {
                let leaping = unit.kind == UnitKind::Knight && game.outfits.kit(usize::from(unit.owner)).leaping(elapsed);
                (unit.id, unit.team(), unit.at(), leaping)
            })
            .collect();
        for (id, their, feet, leaping) in walkers {
            if !slam::lands_on(team, at, Some(their), feet, leaping, ground(game, island, feet)) {
                continue;
            }
            laid += 1;
            if game.units.hurt(id, SLAM_DAMAGE, Some(seat)).is_none_or(|hurt| hurt.ended) {
                continue;
            }
            game.units.lay(id, Down::Slammed, SLAM_FLAT);
            if let Some(unit) = game.units.get_mut(id) {
                unit.body.shove = Vec2::ZERO;
                unit.body.lift = unit.body.lift.min(0.0);
            }
        }
        if laid > 0 {
            game.outfits.reveal(seat);
        }
        info!("seat {seat}'s slam came down at {at:.1}, laying down {laid}");
    }
}

/// The ground under `feet`, as this device's game has it: the computer's
/// own map of the ground and the bridges, as the server's is, or with none
/// the island's floor within half a metre under them.
fn ground(game: &Game, island: Option<&Island>, feet: Vec3) -> Option<f32> {
    match game.brains.as_deref() {
        Some(brains) => brains.nav.ground(feet.xz()),
        None => island.and_then(|island| island.floor(feet.xz(), feet.y + 0.5)),
    }
}
