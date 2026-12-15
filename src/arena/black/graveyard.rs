//! A Graveyard in a game this device runs, offline (since 2026-12-13; the
//! `minions` lane's): what the server does online
//! (`server/src/arena/black/graveyard.rs`), by the same rules
//! (`roundtown_net::bridge_wars::black::graveyard`). And, online and off,
//! its zombies painted as sudden death's are ([`paint`]).
//!
//! Yours (`arena::use_things`) and the computer's players'
//! (`arena::drive_bots`, `Order::black`) come here as a `black::BlackUsed`
//! with `Use::Graveyard { heading, far }`, once `black::may_use` has allowed
//! it: [`used`] reads them, and refuses as the server does. The ring lies
//! in [`Offline`]; what rises in it and how it walks is `walkers.rs`'s.

use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;
use roundtown_net::bridge_wars::black::graveyard::{graveyard_until, has_ground, ring_at};
use roundtown_net::bridge_wars::units::UnitKind;
use roundtown_net::{UnitSeen, Use, Utility};

use super::super::{Dead, Game, Painted, ZOMBIE_PAINT};
use super::BlackUsed;
use super::walkers::{Offline, Ring};
use crate::Squashed;
use crate::clock::TownClock;
use crate::island::is_material;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (used, paint));
}

/// Each Graveyard used, by whoever is in `seat` with their feet at `at`,
/// `heading` (radians, as a plank heads) and `far` metres off, in this
/// device's own game: its ring put down where a stick of dynamite thrown so
/// comes down, and one spent off their buttons. Refused, and nothing spent,
/// as the server refuses one (`Game::use_black`, `use_graveyard`): the
/// fight not on, the one in `seat` dead or lying down, or the ring with no
/// ground under it.
fn used(
    mut used: MessageReader<BlackUsed>,
    game: Option<ResMut<Game>>,
    town: Res<TownClock>,
    mut offline: ResMut<Offline>,
    bodies: Query<(Has<Dead>, Has<Squashed>)>,
) {
    let Some(mut game) = game.filter(|game| !game.online) else {
        used.clear();
        return;
    };
    for BlackUsed { seat, at, used } in used.read().copied() {
        let Use::Graveyard { heading, far } = used else {
            continue;
        };
        let able = game
            .bodies
            .get(seat)
            .copied()
            .flatten()
            .and_then(|body| bodies.get(body).ok())
            .is_some_and(|(dead, lying)| !dead && !lying);
        if !game.playing() || !able {
            continue;
        }
        let Some(nav) = game.brains.as_deref().map(|brains| &brains.nav) else {
            continue;
        };
        let ring = ring_at(nav, at, heading, far);
        if !has_ground(nav, ring) || !game.outfits.spend(seat, Utility::Graveyard) {
            debug!("seat {seat}'s Graveyard at {ring:.1} is refused");
            continue;
        }
        info!("seat {seat} put a Graveyard down at {ring:.1}");
        let until = graveyard_until(game.elapsed);
        offline.rings.push(Ring {
            seat,
            at: ring,
            heading,
            since: town.now(),
            age: 0.0,
            risen: 0,
            until,
        });
        // Its button counting from the throw, before anything has risen
        // (since 2026-12-15): kept with none left on it from now, whatever
        // runs first this frame (`walkers::walk` keeps it after).
        if let Some(kit) = game.outfits.kits.get_mut(seat)
            && kit.graveyard_until < until
        {
            kit.graveyard_until = until;
        }
    }
}

/// Every Graveyard's zombie, online and off, painted as sudden death's
/// zombies are (`arena::paint_zombies`, its colours): green skin and hair
/// on the zombie's own look ("sudden death's zombie's look"). Once its
/// model is there, which is a frame or two after it.
#[allow(clippy::type_complexity)]
fn paint(
    ghouls: Query<(Entity, &UnitSeen), Without<Painted>>,
    children: Query<&Children>,
    parts: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut paints: Local<[Option<Handle<StandardMaterial>>; 2]>,
    mut commands: Commands,
) {
    for (ghoul, seen) in &ghouls {
        if seen.kind != UnitKind::Ghoul {
            continue;
        }
        let mut painted = false;
        for part in children.iter_descendants(ghoul) {
            let Ok((name, worn)) = parts.get(part) else {
                continue;
            };
            let Some(which) = ZOMBIE_PAINT.iter().position(|(called, _)| is_material(&name.0, called)) else {
                continue;
            };
            let green = paints[which]
                .get_or_insert_with(|| {
                    let mut look = materials.get(&worn.0).cloned().unwrap_or_default();
                    look.base_color = ZOMBIE_PAINT[which].1;
                    materials.add(look)
                })
                .clone();
            commands.entity(part).insert(MeshMaterial3d(green));
            painted = true;
        }
        if painted {
            commands.entity(ghoul).insert(Painted);
        }
    }
}
