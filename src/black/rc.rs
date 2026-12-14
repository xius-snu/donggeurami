//! An RC Bomb as this device draws and hears it (since 2026-12-13; the frame
//! `bmcore`'s, filled by the `rc` lane), in a game the server runs or this
//! device's own (what it does offline is `arena/black/rc.rs`'s, online
//! `server/src/arena/black/rc.rs`'s; Hajun's words for it are at the head
//! of `roundtown_net::bridge_wars::black::rc`). Its picture is
//! `hud/black.rs`'s, its words and colours `ui.ron`'s `black.rc`.
//!
//! - **Its car** is a unit of kind `Car` (`arena::units`: a place in the
//!   world with its team, its health and its bar): here Hajun's
//!   `rcbombcar.glb` is hung on each, as big as he made it ([`fit_out`]),
//!   its `carbody` in its team's colour, his four ([`paint`]), and the light
//!   on its aerial, `antennaballlight`, blinking red, faster as its clock
//!   runs out ([`blink`]); and round it, for everyone to see, the red ring
//!   its blast reaches ([`RC_RADIUS`]).
//! - **What the server says of it** ([`hear`], `Tell::Rc`): a car out
//!   ([`CarOut`]), put back ([`CarPutBack`]), over ([`CarOver`]; its blast
//!   drawn as a fireball's), and its blast knocking you, harder than a
//!   fireball's. Offline `arena/black/rc.rs` says the same three.
//!
//! Your own car's driving is `arena/black/rc/drive.rs`'s.

use std::collections::HashMap;

use bevy::gltf::GltfMaterialName;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::world_serialization::{WorldAsset, WorldAssetRoot};
use roundtown_net::bridge_wars::black::rc::{RC_RADIUS, RC_SECS, Told, knock_of};
use roundtown_net::bridge_wars::units::UnitKind;
use roundtown_net::chat::Weapon;
use roundtown_net::{ARENA_TEAMS, Tell, UnitSeen, arena_team};

use crate::clock::TownClock;
use crate::island::{Venue, is_material};
use crate::range;
use crate::ui::{UiChanged, ui};
use crate::{Player, PlayerJump, Shove};

/// Hajun's model of the car (`rcbombcar.blend`), at the size he made it:
/// about 0.9 m across, 1.6 m long and 0.75 m to its roof, its aerial up
/// from its back to about 1.6 m, and two sticks of dynamite on its roof.
const MODEL: &str = "rcbombcar.glb";
/// The parts of it painted: its body in its team's colour, and the light
/// on its aerial's tip, which blinks.
const BODY: &str = "carbody";
/// How far the model is stood up over the car's ground, in metres: its
/// origin is at its axles in Hajun's model, its wheels 0.2 m round.
const ON_ITS_WHEELS: f32 = 0.2;
const LIGHT: &str = "antennaballlight";
/// How bright the light is lit, as many times its colour (an emissive is
/// not exposed: a glow is so many times its colour; mine: at 8 the
/// tonemapping drew it a pale peach from overhead, not red).
const GLOW: f32 = 3.0;
/// How long a blink of the light is, on and off, in seconds, by how many
/// seconds the car has left: once a second, twice under 10 s, four times
/// under 5 s and eight times under 2 s (mine; Hajun: "the antenna blinks
/// red light").
const BLINKS: [(f32, f32); 4] = [(2.0, 0.125), (5.0, 0.25), (10.0, 0.5), (f32::INFINITY, 1.0)];
/// How far over the car's ground its ring lies, in metres, clear of the
/// ground under it.
const RING_OVER: f32 = 0.04;

/// A car is out: whoever is in `seat` has driven the unit numbered `id`
/// out at `at` facing `yaw`, and it blows up of itself at `until` by the
/// town's clock. Online from the server (`Told::Out`), offline from this
/// device's own game.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct CarOut {
    pub(crate) seat: usize,
    pub(crate) id: u32,
    pub(crate) at: Vec3,
    pub(crate) yaw: f32,
    pub(crate) until: f64,
}

/// A car is gone: `seat`'s, numbered `id`, at `at`, blown up if `blew`.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct CarOver {
    pub(crate) seat: usize,
    pub(crate) id: u32,
    pub(crate) at: Vec3,
    pub(crate) blew: bool,
}

/// The server did not take a move of your car's: it is at `at` facing
/// `yaw`.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct CarPutBack {
    pub(crate) id: u32,
    pub(crate) at: Vec3,
    pub(crate) yaw: f32,
}

/// What the car looks like: the model, its body's paint for each team (a
/// copy of the model's own, made as it is first wanted), and its ring's
/// shape and colours.
#[derive(Resource)]
struct Look {
    model: Handle<WorldAsset>,
    bodies: [Option<Handle<StandardMaterial>>; ARENA_TEAMS],
    ring: [Handle<Mesh>; 3],
    ring_looks: [Handle<StandardMaterial>; 3],
}

/// Until when each car out goes, by the town's clock, by its number: as
/// the server or this device's own game said ([`CarOut`]).
#[derive(Resource, Default)]
struct Clocks(HashMap<u32, f64>);

/// A car with its model on it: which model, whether it has been painted,
/// its own light (a copy of the model's, blinking by itself) and whether it
/// is lit, and when it was first seen here, by the town's clock (its clock
/// went from then if nobody said otherwise).
#[derive(Component)]
struct Fitted {
    model: Entity,
    painted: bool,
    light: Option<Handle<StandardMaterial>>,
    lit: bool,
    since: f64,
}

pub(crate) fn plugin(app: &mut App) {
    app.add_message::<CarOut>()
        .add_message::<CarOver>()
        .add_message::<CarPutBack>()
        .init_resource::<Clocks>()
        .add_systems(Startup, load)
        .add_systems(Update, (hear, keep_clocks, fit_out, paint, blink).chain())
        .add_systems(Update, recolour);
}

fn load(assets: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut commands: Commands) {
    let file = &ui().black.rc;
    let (fill, outline, rim) = range::disc(RC_RADIUS);
    commands.insert_resource(Look {
        model: assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL)),
        bodies: Default::default(),
        ring: [meshes.add(rim), meshes.add(fill), meshes.add(outline)],
        ring_looks: [
            materials.add(range::look(file.ring_rim)),
            materials.add(range::look(file.ring_fill)),
            materials.add(range::look(file.ring_outline)),
        ],
    });
}

/// What the server says of a car (`Tell::Rc`), online: each of the three
/// passed on ([`CarOut`], [`CarPutBack`], [`CarOver`]), a blast drawn where
/// it went off, as a fireball's is; and its blast knocking you, from where
/// it went off, harder than a fireball's ([`knock_of`]), whatever you were
/// reeling from.
#[allow(clippy::too_many_arguments)]
fn hear(
    mut tells: MessageReader<Tell>,
    mut me: Query<(&Transform, &Venue, &mut Shove, &mut PlayerJump), With<Player>>,
    mut out: MessageWriter<CarOut>,
    mut back: MessageWriter<CarPutBack>,
    mut over: MessageWriter<CarOver>,
    mut commands: Commands,
) {
    for tell in tells.read() {
        let Tell::Rc(told) = tell else {
            continue;
        };
        match *told {
            Told::Out { seat, id, at, yaw, until } => {
                out.write(CarOut {
                    seat: usize::from(seat),
                    id,
                    at: Vec3::from_array(at),
                    yaw,
                    until,
                });
            }
            Told::PutBack { id, at, yaw } => {
                back.write(CarPutBack { id, at: Vec3::from_array(at), yaw });
            }
            Told::Over { seat, id, at, blew } => {
                let at = Vec3::from_array(at);
                if blew && let Ok((_, &venue, ..)) = me.single() {
                    crate::fire::burst(&mut commands, at + Vec3::Y * 0.4, venue);
                }
                over.write(CarOver {
                    seat: usize::from(seat),
                    id,
                    at,
                    blew,
                });
            }
            Told::Knocked { from } => {
                if let Ok((place, _, mut shove, mut jump)) = me.single_mut() {
                    let (away, up) = knock_of(Weapon::RcBomb);
                    shove.hurt = 0.0;
                    shove.knock_by(&mut jump, Vec3::from_array(from).xz(), place.translation.xz(), false, away, up);
                }
            }
        }
    }
}

/// Keeps until when each car goes ([`Clocks`]), as each comes out, and
/// forgotten as it goes, or once its time is well past (a game left with
/// a car out).
fn keep_clocks(town: Res<TownClock>, mut out: MessageReader<CarOut>, mut over: MessageReader<CarOver>, mut clocks: ResMut<Clocks>) {
    for car in out.read() {
        clocks.0.insert(car.id, car.until);
    }
    for car in over.read() {
        clocks.0.remove(&car.id);
    }
    let now = town.now();
    if clocks.0.values().any(|until| *until < now - 5.0) {
        clocks.0.retain(|_, until| *until >= now - 5.0);
    }
}

/// Hangs the model on each car as it comes (online once it has a place,
/// `net::track_cars`), and the ring round it.
#[allow(clippy::type_complexity)]
fn fit_out(
    look: Res<Look>,
    town: Res<TownClock>,
    fresh: Query<(Entity, &UnitSeen), (With<Transform>, Without<Fitted>)>,
    mut commands: Commands,
) {
    for (car, seen) in &fresh {
        if seen.kind != UnitKind::Car {
            continue;
        }
        let model = commands
            .spawn((
                Name::new("RC Bomb, its model"),
                WorldAssetRoot(look.model.clone()),
                Transform::from_xyz(0.0, ON_ITS_WHEELS, 0.0),
                Visibility::Inherited,
                ChildOf(car),
            ))
            .id();
        for (mesh, material, over) in [(0, 0, 0.0), (1, 1, 0.0), (2, 2, 0.002)] {
            commands.spawn((
                Name::new("RC Bomb, its ring"),
                Mesh3d(look.ring[mesh].clone()),
                MeshMaterial3d(look.ring_looks[material].clone()),
                Transform::from_xyz(0.0, RING_OVER + over, 0.0),
                Visibility::Inherited,
                NotShadowCaster,
                NotShadowReceiver,
                ChildOf(car),
            ));
        }
        commands.entity(car).insert(Fitted {
            model,
            painted: false,
            light: None,
            lit: false,
            since: town.now(),
        });
    }
}

/// Puts each car's body in its team's colour, a copy of the model's own
/// material with everything of it but its colour kept, one for each team
/// and shared by its cars; and gives its light a copy of its own, to blink
/// by itself. Not until its model is there, a frame or two after it.
#[allow(clippy::type_complexity)]
fn paint(
    mut cars: Query<(&UnitSeen, &mut Fitted)>,
    children: Query<&Children>,
    parts: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut look: ResMut<Look>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    for (seen, mut fitted) in &mut cars {
        if fitted.painted {
            continue;
        }
        let team = usize::from(arena_team(usize::from(seen.owner))) % ARENA_TEAMS;
        let mut painted = false;
        for part in children.iter_descendants(fitted.model) {
            let Ok((name, worn)) = parts.get(part) else {
                continue;
            };
            let paint = if is_material(&name.0, BODY) {
                look.bodies[team]
                    .get_or_insert_with(|| {
                        let mut copy = materials.get(&worn.0).cloned().unwrap_or_default();
                        copy.base_color = ui().black.rc.body(team);
                        materials.add(copy)
                    })
                    .clone()
            } else if is_material(&name.0, LIGHT) {
                fitted
                    .light
                    .get_or_insert_with(|| {
                        let mut copy = materials.get(&worn.0).cloned().unwrap_or_default();
                        copy.emissive = LinearRgba::BLACK;
                        materials.add(copy)
                    })
                    .clone()
            } else {
                continue;
            };
            if worn.0 != paint {
                commands.entity(part).insert(MeshMaterial3d(paint));
            }
            painted = true;
        }
        if painted {
            fitted.painted = true;
        }
    }
}

/// Whether a car's light is lit with `left` seconds to go before it blows
/// up of itself: on for the first half of each blink, a blink shorter as
/// the time runs out ([`BLINKS`]); lit at the very end.
fn lit(left: f32) -> bool {
    let left = left.max(0.0);
    let blink = BLINKS.iter().find(|(under, _)| left < *under).map_or(1.0, |(_, blink)| *blink);
    (left / blink).fract() >= 0.5 || left == 0.0
}

/// Blinks each car's light, by how long it has to go ([`lit`]): its
/// material written only as it goes on or off.
fn blink(
    town: Res<TownClock>,
    clocks: Res<Clocks>,
    mut cars: Query<(&UnitSeen, &mut Fitted)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let now = town.now();
    let light = LinearRgba::from(ui().black.rc.light) * GLOW;
    for (seen, mut fitted) in &mut cars {
        let Some(handle) = fitted.light.clone() else {
            continue;
        };
        let until = clocks.0.get(&seen.id).copied().unwrap_or(fitted.since + f64::from(RC_SECS));
        let on = lit((until - now) as f32);
        if on == fitted.lit {
            continue;
        }
        fitted.lit = on;
        if let Some(mut material) = materials.get_mut(&handle) {
            material.emissive = if on { light } else { LinearRgba::BLACK };
        }
    }
}

/// Takes the cars' colours again as the file changes on desktop: their
/// bodies and their rings (their lights as they next blink).
fn recolour(changed: Res<UiChanged>, look: Res<Look>, mut materials: ResMut<Assets<StandardMaterial>>) {
    if !changed.is_changed() || changed.is_added() {
        return;
    }
    let file = &ui().black.rc;
    for (team, body) in look.bodies.iter().enumerate() {
        if let Some(body) = body
            && let Some(mut material) = materials.get_mut(body)
        {
            material.base_color = file.body(team);
        }
    }
    for (handle, colour) in look.ring_looks.iter().zip([file.ring_rim, file.ring_fill, file.ring_outline]) {
        if let Some(mut material) = materials.get_mut(handle) {
            *material = range::look(colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(colour: Color) -> String {
        let colour = colour.to_srgba();
        format!(
            "{:02X}{:02X}{:02X}{:02X}",
            (colour.red * 255.0).round() as u8,
            (colour.green * 255.0).round() as u8,
            (colour.blue * 255.0).round() as u8,
            (colour.alpha * 255.0).round() as u8
        )
    }

    #[test]
    fn the_car_s_body_is_in_hajun_s_four_colours_by_team() {
        // Red, blue, green and yellow, as the teams are numbered.
        let his = ["99211FFF", "2B1F99FF", "249900FF", "99890DFF"];
        let file = &ui().black.rc;
        for (team, colour) in his.into_iter().enumerate() {
            assert_eq!(hex(file.body(team)), colour, "team {team}");
        }
    }

    #[test]
    fn its_light_blinks_faster_as_its_clock_runs_out() {
        // By whole milliseconds, so that nothing is added up wrong.
        let blinks_in = |from: f32, to: f32| {
            let mut changes = 0;
            let mut was = lit(from);
            for step in 1..=((from - to) * 1000.0).round() as u32 {
                let left = from - step as f32 / 1000.0;
                if lit(left) != was {
                    was = !was;
                    changes += 1;
                }
            }
            changes
        };
        // Once a second at first, eight times a second at the end: on
        // and off at every half of a blink, 18.5 s to 11.5 s left, and
        // 1.875 s to 0.125.
        assert_eq!(blinks_in(18.9, 11.1), 15);
        assert_eq!(blinks_in(1.9, 0.1), 29);
        assert!(lit(0.0));
    }

    #[test]
    fn the_car_s_model_is_in_the_apk_with_its_body_and_its_light_to_paint() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(root.join("assets").join(MODEL).exists(), "assets/{MODEL} is not here");
        let list = std::fs::read_to_string(root.join("mobile/android/app/assets-left-out.txt")).expect("the APK's list of what it leaves out");
        let left_out = list
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.trim_start_matches("<dir>").trim_start_matches("<file>"))
            .find(|pattern| match (pattern.strip_prefix('*'), pattern.strip_suffix('*')) {
                (Some(end), _) => MODEL.ends_with(end),
                (_, Some(start)) => MODEL.starts_with(start),
                _ => *pattern == MODEL,
            });
        assert!(left_out.is_none(), "{MODEL} is left out of the APK by `{}`", left_out.unwrap_or_default());
        let parts = crate::island::glb::read(MODEL);
        for name in [BODY, LIGHT] {
            assert!(
                parts.iter().any(|part| part.material.as_deref().is_some_and(|material| is_material(material, name))),
                "{name} in {MODEL}"
            );
        }
        // It stands on its wheels (stood up by them), its aerial's light at
        // its back (+Z, the way it faces being -Z), as a body faces.
        let points: Vec<Vec3> = parts.iter().flat_map(|part| part.triangles.iter().flatten().copied()).collect();
        let (low, high) = points.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), at| (low.min(*at), high.max(*at)));
        println!("{MODEL}: from {low} to {high}");
        assert!((low.y + ON_ITS_WHEELS).abs() < 0.05, "its wheels' foot at {}", low.y);
        let light: Vec<Vec3> = parts
            .iter()
            .filter(|part| part.material.as_deref().is_some_and(|material| is_material(material, LIGHT)))
            .flat_map(|part| part.triangles.iter().flatten().copied())
            .collect();
        let middle = light.iter().copied().sum::<Vec3>() / light.len() as f32;
        println!("its light at {middle}");
        assert!(middle.z > 0.0, "its light at {middle}, not at its back");
    }
}
