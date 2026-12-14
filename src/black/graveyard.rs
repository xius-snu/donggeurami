//! A Graveyard as this device draws it (since 2026-12-13; the `minions`
//! lane's): its ring, purple, lying where it was let go for everyone in the
//! game to see (Hajun: "the circular radius should be purplish design like
//! clash of clans graveyard spell effect that everyone can see, that fades
//! a bit after all 4 zombie spawn"), spreading out as it is put down, whole
//! until the fourth zombie is up, half for two seconds after, and gone
//! (`roundtown_net::bridge_wars::black::graveyard::ring_strength`).
//!
//! Which rings lie is the server's online (`Graveyards`, on its game's own
//! entity) and this device's own game's offline ([`Rings`], which
//! `arena/black/walkers.rs` keeps); each is drawn by its age on the town's
//! clock, so that one sent late is drawn as far on as it is. The zombies
//! themselves are bodies (`arena::units`), painted as sudden death's are
//! (`arena/black/graveyard.rs`); what it does offline is
//! `arena/black/graveyard.rs`'s, online `server/src/arena/black/
//! graveyard.rs`'s. Its picture is `hud/black.rs`'s, its words and colours
//! `ui.ron`'s `black.graveyard`.

use std::collections::HashMap;

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy_replicon::prelude::Remote;
use roundtown_net::bridge_wars::black::graveyard::{GRAVEYARD_RADIUS, Graveyards, RING_LASTS, ring_spread, ring_strength};

use crate::Player;
use crate::clock::TownClock;
use crate::island::Venue;
use crate::range;
use crate::ui::ui;

/// How high over the ground under its middle the ring lies, in metres
/// (mine): clear of the ground's own small bumps, seen from overhead.
const RING_OVER: f32 = 0.06;

/// The rings of this device's own game, offline: each by its thrower's
/// seat, its middle, and when it was put down by the town's clock. Kept by
/// `arena/black/walkers.rs`; none online, where the server says.
#[derive(Resource, Default, PartialEq, Debug)]
pub(crate) struct Rings(pub(crate) Vec<(u8, Vec3, f64)>);

/// A ring drawn: which (its thrower's seat and when it was put down, to the
/// bit), its two sheets' own looks, and how strong and how far spread it
/// was last drawn.
#[derive(Component)]
struct RingOf {
    key: (u8, u64),
    fill: Handle<StandardMaterial>,
    outline: Handle<StandardMaterial>,
    drawn: (f32, f32),
}

/// The ring's two sheets, made once: its fill and its outline.
#[derive(Resource)]
struct Sheets {
    fill: Handle<Mesh>,
    outline: Handle<Mesh>,
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Rings>().add_systems(Startup, make_sheets).add_systems(Update, draw);
}

fn make_sheets(mut meshes: ResMut<Assets<Mesh>>, mut commands: Commands) {
    let (fill, outline, _) = range::disc(GRAVEYARD_RADIUS);
    commands.insert_resource(Sheets {
        fill: meshes.add(fill),
        outline: meshes.add(outline),
    });
}

/// Every ring lying drawn, online the server's and offline this device's
/// game's: each spawned as it comes, on the game's island with you, spread
/// and faded by its age, written only as that changes, and despawned as
/// it goes or once it has faded out.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw(
    town: Res<TownClock>,
    offline: Res<Rings>,
    told: Query<&Graveyards, With<Remote>>,
    me: Query<&Venue, With<Player>>,
    sheets: Option<Res<Sheets>>,
    mut drawn: Query<(Entity, &mut RingOf, &mut Transform)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let Some(sheets) = sheets else {
        return;
    };
    let now = town.now();
    let lying: Vec<(u8, Vec3, f64)> = match told.iter().find(|rings| !rings.0.is_empty()) {
        Some(rings) => rings.0.iter().map(|&(seat, at, since)| (seat, Vec3::from_array(at), since)).collect(),
        None => offline.0.clone(),
    };
    let mut wanted: HashMap<(u8, u64), (Vec3, f32)> = lying
        .iter()
        .map(|&(seat, at, since)| ((seat, since.to_bits()), (at, (now - since) as f32)))
        .filter(|(_, (_, age))| *age < RING_LASTS)
        .collect();
    let colours = &ui().black.graveyard;
    for (entity, mut ring, mut place) in &mut drawn {
        let Some((_, age)) = wanted.remove(&ring.key) else {
            commands.entity(entity).despawn();
            continue;
        };
        let strength = ring_strength(age.max(0.0));
        let spread = ring_spread(age.max(0.0)).max(0.05);
        let scale = Vec3::new(spread, 1.0, spread);
        if place.scale != scale {
            place.scale = scale;
        }
        if (ring.drawn.0 - strength).abs() > 0.01 || ring.drawn.1 != spread {
            ring.drawn = (strength, spread);
            for (handle, colour) in [(&ring.fill, colours.ring_fill), (&ring.outline, colours.ring_outline)] {
                if let Some(mut material) = materials.get_mut(handle) {
                    material.base_color = range::bright(colour.with_alpha(colour.alpha() * strength));
                }
            }
        }
    }
    let Ok(&venue) = me.single() else {
        return;
    };
    for (key, (at, age)) in wanted {
        let strength = ring_strength(age.max(0.0));
        let spread = ring_spread(age.max(0.0)).max(0.05);
        let fill = materials.add(range::look(colours.ring_fill.with_alpha(colours.ring_fill.alpha() * strength)));
        let outline = materials.add(range::look(colours.ring_outline.with_alpha(colours.ring_outline.alpha() * strength)));
        commands
            .spawn((
                Name::new("Graveyard ring"),
                RingOf {
                    key,
                    fill: fill.clone(),
                    outline: outline.clone(),
                    drawn: (strength, spread),
                },
                Transform::from_translation(at + Vec3::Y * RING_OVER).with_scale(Vec3::new(spread, 1.0, spread)),
                Visibility::default(),
                venue,
            ))
            .with_children(|ring| {
                ring.spawn((Mesh3d(sheets.fill.clone()), MeshMaterial3d(fill), Transform::default(), NotShadowCaster, NotShadowReceiver));
                ring.spawn((
                    Mesh3d(sheets.outline.clone()),
                    MeshMaterial3d(outline),
                    Transform::from_xyz(0.0, 0.002, 0.0),
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            });
    }
}
