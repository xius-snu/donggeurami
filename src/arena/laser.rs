//! The anchors' lasers, drawn (since 2026-11-30, the Anchor Laser at the
//! upgrade shop, `roundtown_net::bridge_wars::Wards`): a thin bright line
//! from near the top of the anchor that shot to whoever it shot, in the
//! anchor's team's colour, with a spark where it lands, a moment bright and
//! then fading, as Last Stand's anchor beam is drawn. Online the server says
//! who was shot ([`Tell::Zapped`]), and the line goes to wherever their body
//! is here; offline this device's own game says so ([`Shot`]). What the shot
//! takes comes as health does: the number off them is the game's.

use bevy::prelude::*;
use roundtown_net::{ARENA_SEATS, ARENA_TEAMS, ArenaMap, Member, Tell, Venue};

use bevy_replicon::prelude::Remote;

use super::{Game, InArena};
use crate::Player;
use crate::lobby::Seat;
use crate::ui::ui;

/// How long a shot is seen, in seconds, the first part of that at its
/// brightest; how thick its line is, and the spark where it lands, in
/// metres; how high it leaves the anchor, a little under the top of its
/// pillar (3.75 m), and how high over the feet of whoever it shot it lands,
/// at their chest; and how many times as bright as its colour it is drawn,
/// being unlit and tonemapped. Mine, after Last Stand's beam, which is drawn
/// for the same camera straight overhead.
const SECS: f32 = 0.5;
const HOLD: f32 = 0.2;
const WIDTH: f32 = 0.14;
const SPARK: f32 = 0.42;
const FROM: f32 = 3.3;
const AT: f32 = 1.2;
const GAIN: f32 = 3.0;

/// A laser's shot, offline: `team`'s anchor has shot whoever's feet are at
/// `at`.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Shot {
    pub(crate) team: u8,
    pub(crate) at: Vec3,
}

/// A shot's line or its spark, as it fades: how long it has been seen,
/// and its colour at its brightest.
#[derive(Component)]
struct Fading {
    age: f32,
    colour: Color,
}

/// The two shapes a shot is drawn with, made once.
#[derive(Resource)]
struct Shapes {
    line: Handle<Mesh>,
    spark: Handle<Mesh>,
}

pub(super) fn plugin(app: &mut App) {
    app.add_message::<Shot>()
        .add_systems(Startup, make)
        .add_systems(Update, (hear, draw, fade).chain().after(super::ArenaSystems));
}

fn make(mut meshes: ResMut<Assets<Mesh>>, mut commands: Commands) {
    commands.insert_resource(Shapes {
        line: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        spark: meshes.add(Sphere::new(0.5).mesh().ico(2).expect("a sphere")),
    });
}

/// Online: whoever the server says an anchor shot, where their body is
/// here: yours, or whoever else's has their seat's id.
fn hear(
    mut tells: MessageReader<Tell>,
    game: Option<Res<Game>>,
    me: Query<(&Transform, &Seat), With<Player>>,
    others: Query<(&Member, &Transform), (With<Remote>, Without<Player>)>,
    mut shots: MessageWriter<Shot>,
) {
    for tell in tells.read() {
        let Tell::Zapped { team, seat } = *tell else {
            continue;
        };
        let Some(game) = game.as_deref().filter(|game| game.online) else {
            continue;
        };
        let seat = usize::from(seat);
        if seat >= ARENA_SEATS {
            continue;
        }
        let at = if seat == game.me {
            me.single().ok().map(|(at, _)| at.translation)
        } else {
            let id = game.seats.get(seat).map(|member| member.id).filter(|id| *id != 0);
            id.and_then(|id| others.iter().find(|(member, _)| member.id == id).map(|(_, at)| at.translation))
        };
        if let Some(at) = at {
            shots.write(Shot { team, at });
        }
    }
}

/// Each shot, drawn: the line from the anchor to them and the spark on
/// them, both in the anchor's team's colour, on the game's map.
fn draw(
    mut shots: MessageReader<Shot>,
    shapes: Option<Res<Shapes>>,
    game: Option<Res<Game>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let Some(shapes) = shapes else {
        shots.clear();
        return;
    };
    let map = game.as_deref().map_or(ArenaMap::Town, |game| game.map);
    for shot in shots.read() {
        let anchor = map.layout().anchors[usize::from(shot.team) % ARENA_TEAMS];
        let from = Vec3::new(anchor.x, FROM, anchor.y);
        let to = shot.at + Vec3::Y * AT;
        let along = to - from;
        let length = along.length();
        if length < 0.1 {
            continue;
        }
        let colour = bright(ui().colours.arena.anchor(usize::from(shot.team)));
        let look = materials.add(StandardMaterial {
            base_color: colour,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        commands.spawn((
            Fading { age: 0.0, colour },
            InArena,
            Venue::Arena(map),
            Mesh3d(shapes.spark.clone()),
            MeshMaterial3d(look.clone()),
            Transform::from_translation(to).with_scale(Vec3::splat(SPARK)),
            Visibility::Inherited,
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
        commands.spawn((
            Fading { age: 0.0, colour },
            InArena,
            Venue::Arena(map),
            Mesh3d(shapes.line.clone()),
            MeshMaterial3d(look),
            Transform::from_translation(from + along * 0.5)
                .looking_to(along, Vec3::Y)
                .with_scale(Vec3::new(WIDTH, WIDTH, length)),
            Visibility::Inherited,
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
    }
}

/// Each shot's line and spark, bright a moment and then fading, and gone.
fn fade(
    time: Res<Time>,
    mut shots: Query<(Entity, &mut Fading, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, mut shot, look) in &mut shots {
        shot.age += dt;
        if shot.age >= SECS {
            materials.remove(&look.0);
            commands.entity(entity).despawn();
            continue;
        }
        let left = (1.0 - (shot.age - HOLD).max(0.0) / (SECS - HOLD)).clamp(0.0, 1.0);
        // (The line and its spark share their look: whichever comes here
        // first in a frame sets it for both.)
        let wanted = shot.colour.with_alpha(left);
        if materials.get(&look.0).is_some_and(|material| material.base_color != wanted)
            && let Some(mut material) = materials.get_mut(&look.0)
        {
            material.base_color = wanted;
        }
    }
}

/// `colour` as bright as an unlit line is drawn: [`GAIN`] times it, alpha
/// as it is, which the tonemapping takes down again.
fn bright(colour: Color) -> Color {
    let linear = colour.to_linear();
    LinearRgba::new(linear.red * GAIN, linear.green * GAIN, linear.blue * GAIN, linear.alpha).into()
}
