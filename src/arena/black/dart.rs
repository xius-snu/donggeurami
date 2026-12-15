//! A Sleep Dart in a game this device runs, offline (since 2026-12-13;
//! Hajun's sheet: "the first enemy hit falls asleep for 5 second"): here
//! as the server does it online (`server/src/arena/black/dart.rs`), by the
//! same rules (`roundtown_net::bridge_wars::black::dart`), its numbers
//! first; what is drawn of it, either way, is `black/dart.rs`'s.
//!
//! Yours (`arena::use_things`) and the computer's players'
//! (`arena::drive_bots`, `Order::black`) come here as a `black::BlackUsed`
//! with `Use::Dart { heading }`, once `black::may_use` has allowed it:
//! [`used`] throws it, refusing as the server does what that does not
//! look at (the dead, and anyone lying down, flat or asleep), and spends
//! one off their buttons. [`fly_offline`] flies every dart this device
//! throws, over the map's own land past its standing anchors, and the
//! first enemy character on its line sleeps: a body of another team's
//! (`squash::lay_down`) or a walking unit (`Units::lay`).

use bevy::prelude::*;
use roundtown_net::bridge_wars::Down;
use roundtown_net::bridge_wars::black::dart::{DART_SLEEP, Dart, Stop, standing_anchors};
use roundtown_net::nav::Grid;
use roundtown_net::{ARENA_SEATS, Use, Utility, arena_team};

use super::super::{Fighting, Game, squash};
use super::BlackUsed;
use crate::black::dart::{Flying, Look, throw};
use crate::island::Venue;
use crate::lobby::Seat;
use crate::{Dead, Squashed, WalkCycle};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (used, fly_offline.before(crate::black::dart::fly)).chain());
}

/// Whom a dart may put to sleep offline: a body, or a walking unit, by its
/// number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sleeper {
    Body(Entity),
    Unit(u32),
}

/// Each Sleep Dart used, by whoever is in `seat` with their feet at `at`,
/// `heading` (radians, as a plank heads), in this device's own game:
/// thrown from [`Dart::thrown`] and one spent off their buttons, as the
/// server has it; nothing for a seat that is not a player's, nor for
/// anyone dead or lying down (flat or asleep), nor out of the fight.
/// Yours heard as it leaves your hand.
#[allow(clippy::too_many_arguments)]
fn used(
    mut used: MessageReader<BlackUsed>,
    game: Option<ResMut<Game>>,
    look: Option<Res<Look>>,
    fighting: Res<Fighting>,
    bodies: Query<(Has<Dead>, Option<&Squashed>)>,
    mut commands: Commands,
) {
    let (Some(mut game), Some(look)) = (game, look) else {
        used.clear();
        return;
    };
    for BlackUsed { seat, at, used } in used.read().copied() {
        let Use::Dart { heading } = used else {
            continue;
        };
        if game.online || !game.playing() || seat >= ARENA_SEATS.min(game.seats.len()) || !heading.is_finite() || !at.is_finite() {
            continue;
        }
        let Some(Ok((dead, lying))) = game.bodies.get(seat).copied().flatten().map(|body| bodies.get(body)) else {
            continue;
        };
        if dead || lying.is_some_and(|lying| lying.left > 0.0) {
            info!("seat {seat}'s Sleep Dart refused: dead {dead}, lying {lying:?}", lying = lying.map(|lying| lying.kind));
            continue;
        }
        if !game.outfits.spend(seat, Utility::Dart) {
            continue;
        }
        info!("seat {seat} threw a Sleep Dart, heading {heading:.2}");
        throw(&mut commands, &look, Dart::thrown(at, heading), seat, None, None, true, game.venue());
        if seat == game.me && !game.watched && fighting.seat.is_some() {
            crate::sound::effects::play(&crate::sound::effects::SWORD);
        }
    }
}

/// Flies every Sleep Dart this device threw on for the frame, by the rules
/// ([`Dart::fly`]): over the map's land, past its anchors still standing,
/// toward everyone of another team than its thrower's who is alive (a body
/// in the fight, not sudden death's zombies) and every walking unit of
/// another team's. The first it meets sleeps for [`DART_SLEEP`]; whoever
/// threw it unseen is seen again; and where it stopped is kept for it to
/// be drawn going there (`black::dart::fly`).
#[allow(clippy::type_complexity)]
fn fly_offline(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut darts: Query<&mut Flying>,
    bodies: Query<(Entity, &Transform, &Venue, &Seat, Option<&Squashed>), (With<WalkCycle>, Without<Dead>)>,
    mut commands: Commands,
) {
    let Some(mut game) = game.filter(|game| !game.online && game.playing()) else {
        return;
    };
    // Nothing is looked up nor listed on a frame with no dart of this
    // device's in the air (the checker's finding 4, mended at the merge).
    if darts.iter().all(|flying| !flying.hosted || flying.end.is_some()) {
        return;
    }
    let dt = time.delta_secs();
    let grid = Grid::arena(game.map);
    let anchors = standing_anchors(&game.layout().anchors, &game.anchors, Some(&grid), 0.0);
    for mut flying in &mut darts {
        if !flying.hosted || flying.end.is_some() {
            continue;
        }
        let thrower = flying.seat;
        let team = arena_team(thrower);
        let mut characters: Vec<(Sleeper, Vec3)> = bodies
            .iter()
            .filter(|(_, _, venue, seat, _)| venue.is_arena() && seat.0 < ARENA_SEATS && arena_team(seat.0) != team)
            .map(|(body, place, ..)| (Sleeper::Body(body), place.translation))
            .collect();
        characters.extend(
            game.units
                .all()
                .iter()
                .filter(|unit| unit.kind.walks() && unit.team() != team)
                .map(|unit| (Sleeper::Unit(unit.id), unit.at())),
        );
        let Some(stop) = flying.dart.fly(dt, Some(&grid), &anchors, &characters) else {
            continue;
        };
        flying.end = Some(flying.dart.flown);
        let Stop::Slept(sleeper) = stop else {
            info!("seat {thrower}'s Sleep Dart stopped on {stop:?} {:.1} m out", flying.dart.flown);
            continue;
        };
        let slept = match sleeper {
            Sleeper::Body(body) => {
                let lying = bodies.get(body).ok().and_then(|(.., lying)| lying);
                let slept = squash::lay_down(&mut commands, body, lying, Down::Asleep, DART_SLEEP);
                // A hand in their harm, for an assist (since 2026-12-15,
                // mine: `black::skulls::HELD_COUNTS`).
                if slept && let Ok((_, _, _, seat, _)) = bodies.get(body) {
                    let now = game.elapsed;
                    game.skulls.held(seat.0, thrower, now);
                }
                slept
            }
            Sleeper::Unit(id) => game.units.lay(id, Down::Asleep, DART_SLEEP),
        };
        game.outfits.reveal(thrower);
        info!("seat {thrower}'s Sleep Dart met {sleeper:?} {:.1} m out, who sleeps: {slept}", flying.dart.flown);
    }
}
