//! The houses' shapes as the game runs (since 2026-12-06): what a change of
//! the house of your plot goes by ([`super::plan`]), read off each house's
//! model as it is spawned, the way `super::super::piece_ready` reads a
//! house that is put down, and kept.
//!
//! A house that is not standing has no model in the world to read: one is
//! spawned for the purpose, hidden and far under the world, read as its
//! model is ready, and taken away again ([`Probe`]). Each kind is read once
//! a run, the first time a change wants it ([`Looked::want`]).

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use super::super::{Bounds, Mount, PIECES, PieceDef, Stock, Wall, extent, within};
use super::Facts;
use crate::island;

/// Where a house is spawned to be read: far under the world, where nothing
/// is ever looked for and no ray goes.
const DEEP: f32 = -10_000.0;

/// The shapes of the houses read so far, by kind, and those being read.
#[derive(Resource, Default)]
pub(crate) struct Looked {
    facts: HashMap<&'static str, Facts>,
    reading: HashSet<&'static str>,
}

impl Looked {
    /// The house of `kind` as its model has it, if it has been read.
    pub(crate) fn get(&self, kind: &str) -> Option<&Facts> {
        self.facts.get(kind)
    }

    /// Whether the house of `kind` has been read: if not, and it is not
    /// being read already, its model is spawned to be read ([`Probe`]).
    /// Nothing for what is no house.
    pub(crate) fn want(&mut self, commands: &mut Commands, stock: &Stock, kind: &str) -> bool {
        if self.facts.contains_key(kind) {
            return true;
        }
        let Some(def) = PIECES.iter().find(|def| def.kind == kind && def.mount == Mount::House) else {
            return false;
        };
        if self.reading.insert(def.kind) {
            commands.spawn((
                Probe(def),
                Name::new("a house to read"),
                WorldAssetRoot(stock.scene(def)),
                Transform::from_xyz(0.0, DEEP, 0.0),
                Visibility::Hidden,
            ));
        }
        false
    }
}

/// A house spawned only to be read ([`Looked::want`]).
#[derive(Component)]
struct Probe(&'static PieceDef);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Looked>().add_observer(read);
}

/// Reads a house spawned to be read, as its model is ready, as
/// `super::super::piece_ready` reads one put down: in its own space, every
/// mesh of it by how each node of it stands in the one above, its walls
/// apart, its floors, what else is built into it against its walls, and
/// every triangle of it but its walls'. Then takes it away.
#[allow(clippy::too_many_arguments)]
fn read(
    ready: On<WorldInstanceReady>,
    probes: Query<&Probe>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    parts: Query<&Mesh3d>,
    turns: Query<&Transform>,
    meshes: Res<Assets<Mesh>>,
    mut looked: ResMut<Looked>,
    mut commands: Commands,
) {
    let root = ready.entity;
    let Ok(&Probe(def)) = probes.get(root) else {
        return;
    };
    let called = |part: Entity, prefix: &str| {
        [Some(part), parents.get(part).ok().map(ChildOf::parent)]
            .into_iter()
            .flatten()
            .any(|entity| names.get(entity).is_ok_and(|name| name.as_str().starts_with(prefix)))
    };
    let mut bounds: Option<(Vec3, Vec3)> = None;
    let (mut walls, mut floors, mut fixtures, mut shell) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for part in children.iter_descendants(root) {
        let Ok(mesh) = parts.get(part) else {
            continue;
        };
        let Some((mesh, place)) = meshes.get(&mesh.0).zip(within(part, root, &parents, &turns)) else {
            continue;
        };
        let Some((low, high)) = extent(mesh, place) else {
            continue;
        };
        bounds = Some(bounds.map_or((low, high), |(a, b)| (a.min(low), b.max(high))));
        if called(part, "Wall") {
            walls.push((low, high));
            continue;
        }
        island::add_mesh(&mut shell, mesh, &GlobalTransform::from(place));
        if called(part, "Floor") {
            floors.push((low, high));
        } else if !called(part, "Roof") && !called(part, "Gable") {
            fixtures.push((low, high));
        }
    }
    commands.entity(root).despawn();
    looked.reading.remove(def.kind);
    let Some((low, high)) = bounds else {
        warn!("{} has nothing to read", def.kind);
        return;
    };
    let against: Vec<(Vec3, Vec3)> = walls.iter().chain(&fixtures).copied().collect();
    let walls = walls.into_iter().map(|(low, high)| Wall::new(low, high, &floors, &against)).collect();
    looked.facts.insert(def.kind, Facts::new(def.kind, Bounds { low, high }, walls, floors, shell));
}
