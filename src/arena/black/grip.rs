//! **The Lifeline** in a game this device runs, offline (since 2026-12-15;
//! Hajun: "instead of making ur teammate teleport to you, you teleport to
//! your teammate"): all of what is below with the two of them the other
//! way round (`rules::carried`, `rules::LIFELINE`), whoever uses it the
//! one flown, to by where their teammate stands, and refused with no
//! ground by the teammate. It comes here when its wait has run out
//! (yours `utility::drink`'s, a computer's player's its brain's).
//!
//! A Life Grip in a game this device runs, offline (since 2026-12-13;
//! the frame `bmcore`'s), as the server does it online
//! (`server/src/arena/black/grip.rs`): its rules are
//! `roundtown_net::bridge_wars::black::grip`'s; what is flown and drawn of
//! it, either way, `black/grip.rs`'s.
//!
//! Yours (`arena::use_things`) and the computer's players'
//! (`arena::drive_bots`, `Order::black`) come here as a `black::BlackUsed`
//! with `Use::Grip`, once `black::may_use` has allowed it: [`used`] works
//! out where the teammate comes down (by the map and every bridge as the
//! computer's players know them, `Brains::nav`) and how long it takes,
//! spends it, lets go of them if a trap held them, spares their health
//! meanwhile (`Health::spare`) and has the pull seen (`black::grip::Seen`):
//! their body is flown along it (`black::grip::Flight`; the computer's
//! players' brains not stepped meanwhile, `arena::drive_bots`; no trap,
//! `arena::snares_offline`, nor bus, `squash::run_over`, taking them), and
//! the ribbon and bubble drawn. As they come down ([`landed`]) their health
//! can be hurt again, and one of the computer's stands where it came,
//! finding its way on from there (`Squad::carried`).
//!
//! Refused, nothing spent: while the teammate is dead or out, or is being
//! pulled, or the one who pressed it is, or lies flat (as the server).

use bevy::prelude::*;
use roundtown_net::bridge_wars::black::grip::{self as rules, Pull};
use roundtown_net::{ARENA_SEATS, Use, Utility, Venue};

use super::super::{Game, Health, yaw_of};
use super::BlackUsed;
use crate::black::grip::{CameDown, Flight, Seen};
use crate::lobby::Seat;
use crate::{Dead, Squashed, WalkCycle};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (used, landed));
}

/// Each Lifeline used, by whoever is in `seat` with their feet at `at`, in
/// this device's own game: they carried to in front of their teammate, or
/// beside them, and it spent (as the Life Grip, until 2026-12-15, the
/// teammate to them: `rules::carried`); or, refused, nothing.
#[allow(clippy::type_complexity)]
fn used(
    mut used: MessageReader<BlackUsed>,
    game: Option<ResMut<Game>>,
    mut bodies: Query<(&Transform, &Venue, &Seat, Has<Dead>, Has<Squashed>, Has<Flight>, Option<&mut Health>), With<WalkCycle>>,
    mut seen: MessageWriter<Seen>,
) {
    let Some(mut game) = game else {
        used.clear();
        return;
    };
    for BlackUsed { seat, at, used } in used.read().copied() {
        let Use::Grip = used else {
            continue;
        };
        if game.online || !game.playing() {
            continue;
        }
        let Some(mate) = rules::teammate(seat).filter(|mate| *mate < ARENA_SEATS && *mate < game.seats.len()) else {
            continue;
        };
        // Whoever pressed it, standing and not being pulled; and their
        // teammate's body, alive, in the game and not being pulled.
        let find = |wanted: usize| {
            bodies
                .iter()
                .find(|(_, venue, at, ..)| venue.is_arena() && at.0 == wanted)
                .map(|(transform, _, _, dead, flat, flying, _)| (*transform, dead, flat, flying))
        };
        let Some((by, by_dead, by_flat, by_flying)) = find(seat) else {
            continue;
        };
        let Some((them, dead, _, flying)) = find(mate) else {
            continue;
        };
        if by_dead || by_flat || by_flying || dead || flying || game.out[mate] {
            debug!("seat {seat}'s Lifeline refused: seat {mate} is not to be come to");
            continue;
        }
        let Some(brains) = game.brains.as_deref() else {
            continue;
        };
        // Who is carried, and to whom: whoever used it to their teammate
        // (since 2026-12-15), each where their body stands, facing as it
        // faces.
        let (flier, host) = rules::carried(seat, mate);
        let stood = |who: usize| if who == seat { (at, yaw_of(by.rotation)) } else { (them.translation, yaw_of(them.rotation)) };
        // Nowhere by the one they come to to put anyone down: refused,
        // nothing spent, as the server refuses it (`rules::landing`).
        let nav = &brains.nav;
        let (host_at, host_yaw) = stood(host);
        let Some(to) = rules::landing(host_at, host_yaw, &|spot| rules::standing_on(nav, spot)) else {
            debug!("seat {seat}'s Lifeline refused: no ground by seat {host} for seat {flier}");
            continue;
        };
        let pull = Pull::new(host, flier, stood(flier).0, to);
        if !game.outfits.spend(seat, Utility::Grip) {
            continue;
        }
        if game.snares.release(flier) {
            debug!("seat {flier} is out of the trap, carried");
        }
        game.snares.moved(flier);
        if let Some((.., Some(mut health))) = bodies.iter_mut().find(|(_, venue, at, ..)| venue.is_arena() && at.0 == flier) {
            health.spare(true);
        }
        info!(
            "seat {seat} used the Lifeline: seat {flier} carried to seat {host}, {:.1} m to {to:.1} in {:.2} s",
            pull.from().distance(to),
            pull.secs
        );
        seen.write(Seen(pull));
    }
}

/// Whoever this device flew has come down where their pull was to, or
/// been let go of with the fight over: hurt as anyone is again; and come
/// down, over nothing they flew across, and one of the computer's standing
/// there in its brain, facing as it faced.
fn landed(mut down: MessageReader<CameDown>, mut game: Option<ResMut<Game>>, mut bodies: Query<(&Transform, Option<&mut Health>)>) {
    for &CameDown { seat, body, to, landed } in down.read() {
        let Ok((transform, health)) = bodies.get_mut(body) else {
            continue;
        };
        if let Some(mut health) = health {
            health.spare(false);
        }
        let Some(game) = game.as_deref_mut().filter(|game| landed && !game.online && seat < ARENA_SEATS) else {
            continue;
        };
        game.snares.moved(seat);
        let (computer, elapsed) = (seat != game.me || game.watched, game.elapsed);
        if computer && let Some(brains) = game.brains.as_deref_mut() {
            brains.squad.carried(seat, to, yaw_of(transform.rotation), elapsed);
        }
        debug!("seat {seat} came down at {to:.1}, pulled");
    }
}
