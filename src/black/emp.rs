//! An EMP as this device draws it (since 2026-12-13; Hajun's sheet: "a
//! faint purpleish 12m radius circle around you forms that everyone can
//! see for 8 seconds ... just can put a red "X" text above each trap and
//! sentry and anchor laser location to indicate its disabledness"), in a
//! game the server runs or this device's own: what it does is
//! `arena/black/emp.rs`'s offline and the server's online, and what of it
//! there is to draw, where, is said here by that file as [`Seen`], the
//! same either way.
//!
//! - **The ring** round each presser, for everyone: a disc lying on the
//!   ground [`EMP_RADIUS`] round their feet, as the dynamite's blast is
//!   drawn (`range::disc`), a faint purple fill, a paler outline just
//!   inside its edge and a dark rim just outside it, riding with them
//!   until its time is up or they die.
//! - **A red "X"** lying flat over each sentry, trap and anchor that is
//!   off, for everyone, until it is on again: a thing in the world (the
//!   dynamite's landing mark, `range::cross`), never words laid over the
//!   screen, big and plain from the camera 15.5 m over the fight. Mine:
//!   the "X" a mark rather than a letter of a font, which from up there is
//!   the same and needs no picture.
//! - **A trap that is off** is drawn for everyone, not only its own team
//!   (Hajun: "the traps become visible too for the duration"): `snare`
//!   draws one whose number [`Seen::traps_off`] has as it draws its own
//!   team's, faint.
//!
//! Colours are `ui.ron`'s `black.emp`; sizes here. Each drawn thing is
//! `InArena`, on the fight's venue, and goes with the game.

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use roundtown_net::bridge_wars::black::emp::EMP_RADIUS;
use roundtown_net::bridge_wars::jams::Jam;

use crate::arena::InArena;
use crate::island::Venue;
use crate::range;
use crate::ui::{UiChanged, ui};

/// How wide the ring's outline is, just inside its edge, in metres: a line
/// that reads from 15.5 m up round a ring 24 m across, where the dynamite's
/// 0.1 m (`range`) is lost (mine).
const RING_LINE: f32 = 0.35;
/// How many sides the ring's outline has: round at that size.
const RING_SIDES: u32 = 128;

/// How far each stroke of the "X" over a sentry, a trap and an anchor
/// reaches from its middle, in metres, and how thick a stroke is either
/// side of its own middle: about as wide as each is seen from over it, a
/// sentry 0.7 m, a trap 2.5, an anchor's block 1.7 (mine).
const OFF_REACH_SENTRY: f32 = 0.8;
const OFF_REACH_SNARE: f32 = 1.0;
const OFF_REACH_ANCHOR: f32 = 1.3;
const OFF_THICK: f32 = 0.16;
/// How high over the ground under it the "X" lies, in metres: over the top
/// of a sentry's ball (0.98 m) and of a trap's jaws (0.5), so that neither
/// hides it (mine). Over an anchor it is [`OFF_OVER_ANCHOR`] up from the
/// ground of its island, over its laser's eye (`arena::laser`, 3.3).
pub(crate) const OFF_OVER_SENTRY: f32 = 1.3;
pub(crate) const OFF_OVER_SNARE: f32 = 0.7;
pub(crate) const OFF_OVER_ANCHOR: f32 = 3.6;

/// What of the EMPs is to be drawn now, on this device: each ring, by its
/// presser's seat, round their feet (`at`); each thing switched off, by
/// what it is, with where its "X" lies; and the traps off, by their
/// numbers, which everyone sees meanwhile. Written by the game this
/// device follows or runs (`arena::black::emp`) only as it changes; and
/// the fight's venue, for what is drawn to be on it.
#[derive(Resource, Default, PartialEq, Debug)]
pub(crate) struct Seen {
    pub(crate) venue: Option<Venue>,
    pub(crate) rings: Vec<(u8, Vec3)>,
    pub(crate) off: Vec<(Jam, Vec3)>,
    pub(crate) traps_off: Vec<u32>,
}

/// Where what is to be drawn is said ([`Seen`], by `arena::black::emp`):
/// it is drawn after, in the same frame.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Said;

/// The meshes and materials everything here is drawn with: the ring's
/// three, the "X" of each size, filled and rimmed.
#[derive(Resource)]
struct Look {
    ring: [Handle<Mesh>; 3],
    ring_paint: [Handle<StandardMaterial>; 3],
    marks: [[Handle<Mesh>; 2]; 3],
    mark_paint: [Handle<StandardMaterial>; 2],
}

/// What is drawn now: the ring round each seat, and the "X" over each
/// thing off, each an entity (with the parts of it under it).
#[derive(Resource, Default)]
struct Drawn {
    rings: Vec<(u8, Entity)>,
    off: Vec<(Jam, Entity)>,
}

/// A ring drawn here, round whoever is in that seat.
#[derive(Component)]
struct Ring;

/// An "X" drawn here, over what is off.
#[derive(Component)]
struct Off;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Seen>()
        .init_resource::<Drawn>()
        .add_systems(Startup, load)
        .add_systems(Update, (draw.after(Said), recolour));
}

fn load(mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut commands: Commands) {
    let file = ui();
    let colours = &file.black.emp;
    let (fill, _, rim) = range::disc(EMP_RADIUS);
    // Its outline a band of its own, lying flat (an `Annulus` is made
    // standing, facing +Z).
    let outline = Annulus::new(EMP_RADIUS - RING_LINE, EMP_RADIUS)
        .mesh()
        .resolution(RING_SIDES)
        .build()
        .rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
    let mark = |meshes: &mut Assets<Mesh>, reach: f32| {
        let (fill, rim) = range::cross(reach, OFF_THICK);
        [meshes.add(fill), meshes.add(rim)]
    };
    let marks = [
        mark(&mut meshes, OFF_REACH_SENTRY),
        mark(&mut meshes, OFF_REACH_SNARE),
        mark(&mut meshes, OFF_REACH_ANCHOR),
    ];
    commands.insert_resource(Look {
        ring: [meshes.add(fill), meshes.add(outline), meshes.add(rim)],
        ring_paint: [colours.ring_fill, colours.ring_outline, colours.ring_rim].map(|colour| materials.add(range::look(colour))),
        marks,
        mark_paint: [colours.off, colours.off_rim].map(|colour| materials.add(range::look(colour))),
    });
}

/// Which of the "X"s is the size for `jam`: a sentry's, a trap's or an
/// anchor's. (A blindness trap's is never drawn: it is the server's
/// alone, and nothing of it stands anywhere.)
fn size_of(jam: Jam) -> usize {
    match jam {
        Jam::Sentry(_) => 0,
        Jam::Snare(_) => 1,
        Jam::Laser(_) | Jam::Blind(_) => 2,
    }
}

/// Keeps a ring round each presser and an "X" over each thing off, as
/// [`Seen`] says: each made as it comes, moved as it moves, and gone as
/// it goes. Nothing written unless [`Seen`] has changed, and then only
/// what differs.
fn draw(
    seen: Res<Seen>,
    look: Option<Res<Look>>,
    mut drawn: ResMut<Drawn>,
    mut places: Query<&mut Transform, Or<(With<Ring>, With<Off>)>>,
    mut commands: Commands,
) {
    if !seen.is_changed() {
        return;
    }
    let Some(look) = look else {
        return;
    };
    let drawn = &mut *drawn;
    let venue = seen.venue;
    // Gone, or on another venue: away.
    drawn.rings.retain(|(seat, entity)| {
        let keep = venue.is_some() && seen.rings.iter().any(|(wanted, _)| wanted == seat);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    drawn.off.retain(|(jam, entity)| {
        let keep = venue.is_some() && seen.off.iter().any(|(wanted, _)| wanted == jam);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    let Some(venue) = venue else {
        return;
    };
    for &(seat, at) in &seen.rings {
        let place = Transform::from_translation(at + Vec3::Y * range::HEIGHT);
        if let Some((_, entity)) = drawn.rings.iter().find(|(drawn, _)| *drawn == seat) {
            if let Ok(mut transform) = places.get_mut(*entity) {
                transform.set_if_neq(place);
            }
            continue;
        }
        let entity = commands
            .spawn((Ring, InArena, venue, Name::new("EMP ring"), place, Visibility::Hidden))
            .with_children(|parts| {
                // Nothing of it casts a shadow: the sun under a sheet 24 m
                // across darkened the whole island grey.
                for (mesh, paint) in look.ring.iter().zip(&look.ring_paint) {
                    parts.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(paint.clone()), Transform::default(), NotShadowCaster, NotShadowReceiver));
                }
            })
            .id();
        drawn.rings.push((seat, entity));
    }
    for &(jam, at) in &seen.off {
        let place = Transform::from_translation(at);
        if let Some((_, entity)) = drawn.off.iter().find(|(drawn, _)| *drawn == jam) {
            if let Ok(mut transform) = places.get_mut(*entity) {
                transform.set_if_neq(place);
            }
            continue;
        }
        let [fill, rim] = &look.marks[size_of(jam)];
        let entity = commands
            .spawn((Off, InArena, venue, Name::new("Switched off by an EMP"), place, Visibility::Hidden))
            .with_children(|parts| {
                // The rim a hair under the fill, so that the two never fight.
                parts.spawn((
                    Mesh3d(rim.clone()),
                    MeshMaterial3d(look.mark_paint[1].clone()),
                    Transform::from_xyz(0.0, -0.01, 0.0),
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
                parts.spawn((Mesh3d(fill.clone()), MeshMaterial3d(look.mark_paint[0].clone()), Transform::default(), NotShadowCaster, NotShadowReceiver));
            })
            .id();
        drawn.off.push((jam, entity));
    }
}

/// Takes the file's colours again as it changes, on desktop.
fn recolour(changed: Res<UiChanged>, look: Option<Res<Look>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    if !changed.is_changed() || changed.is_added() {
        return;
    }
    let Some(look) = look else {
        return;
    };
    let file = ui();
    let colours = &file.black.emp;
    let paints = look.ring_paint.iter().zip([colours.ring_fill, colours.ring_outline, colours.ring_rim]);
    for (handle, colour) in paints.chain(look.mark_paint.iter().zip([colours.off, colours.off_rim])) {
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color = range::bright(colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thing_off_has_an_x_of_its_own_size() {
        assert_eq!(size_of(Jam::Sentry(3)), 0);
        assert_eq!(size_of(Jam::Snare(3)), 1);
        assert_eq!(size_of(Jam::Laser(1)), 2);
        let reaches = [OFF_REACH_SENTRY, OFF_REACH_SNARE, OFF_REACH_ANCHOR];
        assert!(reaches.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
