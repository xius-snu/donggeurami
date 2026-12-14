//! The town's cars, driving round its roads by themselves, which anyone can
//! get on and ride (Hajun, 2026-10-23): two buses since 2026-10-24.
//!
//! The cars are Hajun's models, [`CARS`], and each is the shape of its
//! model: what bodies stand on and bump into is every triangle of it, read
//! once it has spawned ([`Hull`]), and carried round with it as an island of
//! its own that moves. Seats, windows and a roof put in a model are seats to
//! stand on, windows to bump into and a roof over your head, as a house's
//! are. A car's front is the end of its longer side that is Blender's -Y,
//! Blender's front, as the bus and every other model faces, or -X, as the
//! first car was modelled.
//!
//! Where they go is the town's roads, every lane of them they can drive
//! gently, their back wheels following their front ones, read
//! off the town's model (`roads`), one after the other round the same loop.
//! Where each is goes by the town's clock (`clock`), as the fountain's jet
//! does: the loop takes a whole number of seconds, and a car is that far into
//! it at every moment, by the seconds since 1970, less how far behind the
//! first it goes ([`place_at`]). Online the town's clock is the server's, so
//! that everyone in the town sees each car in the same place with nothing
//! about the cars going over the network but the time. `RT_CAR_AT` (seconds
//! into the loop) stops them there, for trying things out.
//!
//! Standing on a car, or in the air off it, a body is carried along with it
//! (`crate::move_bodies`, `crate::Riding`): every move it makes, the body
//! makes with it, turning as it turns, until the body comes down on anything
//! else. Online, where a rider is goes to everyone else as a place on the car
//! (`roundtown_net::Spot::aboard`), which goes by its number, and they put
//! the rider on the car as they see it (`net`): two people riding one are
//! seen riding it, and nobody is seen gliding along the road beside it.
//!
//! **And more of the bus drive round the middle of Bridge Wars' map**
//! (since 2026-11-16; Hajun: "in the bridge wars minigame map, i want 2
//! buses to go 2x normal speed around the road"; four since 2026-11-17,
//! one to each lane, which stopped short of a crossing anyone was on
//! until 2026-12-13, and stop for nobody since;
//! [`Lapping`]): cars like the town's in everything but where they go,
//! which is no road read off a map but a lane round the ring, as the game
//! has them going (`roundtown_net::bridge_wars::Buses`, [`ArenaBuses`]),
//! which online is the server's, because there a bus runs over whoever is
//! in front of it (`arena::squash`), and the server has no map to read a
//! road off. They are numbered on from the town's
//! (`roundtown_net::bridge_wars::FIRST_BUS`), stood on and ridden as the
//! town's are, and stand on Bridge Wars' first map, the one with roads
//! ([`ROAD`]; Hajun's second, Mars, has none).

use std::f32::consts::TAU;

use bevy::ecs::system::SystemParam;
use bevy::gltf::GltfMaterialName;
use bevy::math::Affine3A;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use bevy::world_serialization::WorldInstanceReady;

use roundtown_net::bridge_wars::{BUSES, Bus, BusLog, FIRST_BUS, LANES};

use crate::clock::TownClock;
use crate::island::{self, Island, Islands, Venue};
use crate::roads::{self, Paint, Route};

/// The town's cars, Hajun's models under `assets/`, each going by the number
/// it has here: four of their bus, 12.5 m long, on the one way round, each
/// a quarter of it behind the one before (Hajun, 2026-10-24: "remove the car
/// and car2 from the circlemap and put 2 bus instead"; 2026-11-01: "4 buses
/// in the map rather than 2"). Their first car and their
/// Roadster, `car.glb` and `car2.glb`, which drove the roads from 2026-10-23,
/// are still in `assets/mybuilds/`, left out of the APK. Every device online
/// has to have the same cars in the same order, as a rider is sent as a place
/// on one, by its number.
pub(crate) const CARS: [&str; 4] = [
    "mybuilds/bus.glb",
    "mybuilds/bus.glb",
    "mybuilds/bus.glb",
    "mybuilds/bus.glb",
];

/// What the car's wheels are called in its model: every part with it in its
/// name, but a steering wheel. Each wheel turns about its own middle as the
/// car goes, however many of them are one object in Blender.
const WHEEL: &str = "wheel";

/// Whether a part called `name` is one of the car's wheels.
pub(crate) fn is_wheel(name: &str) -> bool {
    let name = name.to_lowercase();
    name.contains(WHEEL) && !name.contains("steering")
}

/// A car: the number it goes by online, its place in [`CARS`].
#[derive(Component)]
pub(crate) struct Car {
    pub(crate) number: u8,
}

impl Car {
    /// Its model, under `assets/`: one of the town's, by its number, or,
    /// numbered past them, Bridge Wars' bus.
    fn model(&self) -> &'static str {
        CARS.get(usize::from(self.number)).copied().unwrap_or(ARENA_BUS)
    }
}

/// The bus that drives round the middle of Bridge Wars' map: the town's
/// own, Hajun's. The rules have its length and width, and the road it
/// drives, as numbers (`roundtown_net::bridge_wars::BUS_HALF_LENGTH` and
/// the rest), since the server has no model to read: the tests hold them
/// to this file.
pub(crate) const ARENA_BUS: &str = "mybuilds/bus.glb";

/// The island Bridge Wars' buses go round, the one map of its two with a
/// road round its middle (`roundtown_net::Layout::buses`): Hajun's first,
/// `pvptownmap.glb`.
pub(crate) const ROAD: Venue = Venue::Arena(roundtown_net::ArenaMap::Town);

/// How Bridge Wars' buses are going in the game you are in, and how they
/// have gone the last few seconds (since 2026-11-17,
/// `roundtown_net::bridge_wars::Buses`): online as the server sends it,
/// offline as this device has its own game's go (`arena::squash`). What
/// they are put where they are by ([`drive`]); nothing before a game has
/// had any.
#[derive(Resource, Default)]
pub(crate) struct ArenaBuses(pub(crate) BusLog);

/// One of the buses that go round the middle of Bridge Wars' map: which,
/// from 0, and where the game has it this frame and had it the frame
/// before ([`Bus`], [`ArenaBuses`]), by the same clock it is drawn by, for whoever asks
/// whether its front has come to them (`arena::squash`); and that clock,
/// in seconds since 1970, as of this frame, for whoever else is to go by
/// the very same (the computer's players of a game played offline). On a
/// [`Car`] numbered `FIRST_BUS` and on.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Lapping {
    pub(crate) bus: usize,
    pub(crate) now: Bus,
    pub(crate) then: Bus,
    pub(crate) clock: f64,
}

impl Lapping {
    /// The place of the bus's model with the rules' bus at `bus`: its
    /// footprint's middle on the lane and its wheels on the road
    /// (`Bus::stands`), which is where the server has anyone riding it
    /// (`Bus::carries`). The model is made about the middle of its
    /// footprint, facing -Z, its wheels' bottoms at its own height 0,
    /// which the tests keep it to.
    fn place(bus: &Bus) -> Place {
        let (at, turn) = bus.stands();
        Place { at, turn }
    }
}

/// The car's shape, read off its model once it has spawned, in its own space.
#[derive(Component)]
pub(crate) struct Hull {
    /// Every triangle of it, to stand on and bump into.
    pub(crate) shape: Island,
    /// Which way its front faces, in its own space, across the ground.
    front: Vec2,
    /// The middle of its footprint, in its own space, across the ground: what
    /// goes down the middle of its lane.
    middle: Vec2,
    /// How high the lowest of it is, in its own space: the bottoms of its
    /// wheels, which stand on the road.
    lowest: f32,
    /// How far from its own middle any of it reaches, across the ground.
    pub(crate) reach: f32,
    /// Half its length and half its width, along its front and across it:
    /// the room it takes on the road.
    half: Vec2,
    /// How far apart its front and back wheels are, along its front: both
    /// keep to its way round (`roads::Footprint`).
    base: f32,
    /// How far ahead of its footprint's middle the middle of its wheels is,
    /// along its front: the bus's front wheels are 3.8 m ahead of its middle,
    /// and its back ones 2.8 m behind.
    wheels_ahead: f32,
    /// Half the length and half the width of the box round its wheels, along
    /// its front and across it, about the middle of its wheels: the room they
    /// take on the road, which they keep to turning where all of it cannot
    /// (`roads::turning`).
    wheels: Vec2,
}

impl Hull {
    /// The room it takes on the road, as its way round is worked out.
    fn footprint(&self) -> roads::Footprint {
        roads::Footprint {
            base: self.base,
            half: self.half,
            ahead: -self.wheels_ahead,
            wheels: self.wheels,
        }
    }

    /// Which way it faces across the ground, in the world, standing at
    /// `place`: for the camera to come round behind while you ride it
    /// (`assist_camera`).
    pub(crate) fn facing(&self, place: &Place) -> Vec2 {
        (place.turn * Vec3::new(self.front.x, 0.0, self.front.y)).xz()
    }
}

/// Where something stands and which way it is turned about the upright.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Place {
    pub(crate) at: Vec3,
    pub(crate) turn: Quat,
}

impl Default for Place {
    fn default() -> Self {
        Self {
            at: Vec3::ZERO,
            turn: Quat::IDENTITY,
        }
    }
}

impl Place {
    /// Where `point`, in the world, is in this place's own space.
    pub(crate) fn inward(&self, point: Vec3) -> Vec3 {
        self.turn.inverse() * (point - self.at)
    }

    /// Where `point`, in this place's own space, is in the world.
    pub(crate) fn outward(&self, point: Vec3) -> Vec3 {
        self.at + self.turn * point
    }

    /// `transform`, in the world, as it stands in this place's own space.
    pub(crate) fn local(&self, transform: &Transform) -> Transform {
        Transform::from_translation(self.inward(transform.translation))
            .with_rotation((self.turn.inverse() * transform.rotation).normalize())
    }

    /// `transform`, in this place's own space, as it stands in the world.
    pub(crate) fn world(&self, transform: &Transform) -> Transform {
        Transform::from_translation(self.outward(transform.translation))
            .with_rotation((self.turn * transform.rotation).normalize())
    }
}

/// Where the car stands this frame and where it stood the frame before, and
/// the clock it was placed by: a body on it moves as it did between them.
#[derive(Component, Clone, Copy, Default)]
pub(crate) struct Driven {
    pub(crate) now: Place,
    pub(crate) then: Place,
    /// The seconds since 1970 it was placed by this frame, by the town's
    /// clock.
    seconds: f64,
    /// How far it has come since 1970, for its wheels.
    distance: f64,
    placed: bool,
}

/// The clock the car goes by: the town's (`clock`), in seconds since 1970, or
/// stopped at one point of its way round, from `RT_CAR_AT`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub(crate) struct CarClock {
    stopped: Option<f64>,
}

impl CarClock {
    fn from_env() -> Self {
        Self {
            stopped: std::env::var("RT_CAR_AT")
                .ok()
                .and_then(|said| said.trim().parse().ok()),
        }
    }

    /// The seconds the car goes by now, `town` being the town's clock.
    fn now(&self, town: &TownClock) -> f64 {
        self.stopped.unwrap_or_else(|| town.now())
    }

    /// The seconds it went by `ago` seconds before `now`: the same, if it is
    /// stopped.
    fn before(&self, now: f64, ago: f64) -> f64 {
        if self.stopped.is_some() { now } else { now - ago }
    }
}

/// What the town's model has to say about its roads, kept from the moment it
/// spawns until its shape and every car's have been read too, and the cars'
/// way round can be worked out.
#[derive(Resource)]
struct TownRoads {
    road: Vec<[Vec3; 3]>,
    markings: Vec<Vec<[Vec3; 3]>>,
}

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(CarClock::from_env())
        .init_resource::<ArenaBuses>()
        .add_observer(read_roads)
        .add_systems(Startup, spawn_cars)
        .add_systems(PreUpdate, drive)
        .add_systems(Update, (plan_the_way, planned, turn_wheels).chain());
}

/// Reads the town's roads out of its model once it has spawned: their
/// surfaces, and the paint down their middles, each mesh of it on its own.
fn read_roads(
    ready: On<WorldInstanceReady>,
    venues: Query<&Venue, Without<Car>>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, &GltfMaterialName), Without<SkinnedMesh>>,
    placement: TransformHelper,
    meshes: Res<Assets<Mesh>>,
    route: Option<Res<Route>>,
    mut commands: Commands,
) {
    if route.is_some() || venues.get(ready.entity).ok() != Some(&Venue::Town) {
        return;
    }
    let mut road = Vec::new();
    let mut markings = Vec::new();
    for entity in children.iter_descendants(ready.entity) {
        let Ok((mesh, material)) = parts.get(entity) else {
            continue;
        };
        let (Some(mesh), Ok(place)) = (meshes.get(&mesh.0), placement.compute_global_transform(entity)) else {
            continue;
        };
        if island::is_material(&material.0, roads::ROAD) {
            island::add_mesh(&mut road, mesh, &place);
        } else if island::is_material(&material.0, roads::MARKING) {
            let mut corners = Vec::new();
            island::add_mesh(&mut corners, mesh, &place);
            markings.push(corners);
        }
    }
    // The town's players stand on it too, each a model of their own, with no
    // roads in it.
    if road.is_empty() || markings.is_empty() {
        return;
    }
    commands.insert_resource(TownRoads { road, markings });
}

/// The cars' way round the town, being worked out away from the frames,
/// which it would hold up for a second on a phone: every turn at every join
/// is tried, a few hundred ways each (`roads::Route::read`).
#[derive(Resource)]
struct Planning(Task<Option<Route>>);

/// Whether the cars' way round the town is still to come: its roads read
/// and waiting to be worked out, or being worked out. The opening keeps
/// its cover up until it has (`intro`), so that no bus comes onto the road
/// a moment after the town is first seen.
#[derive(SystemParam)]
pub(crate) struct Planned<'w> {
    roads: Option<Res<'w, TownRoads>>,
    planning: Option<Res<'w, Planning>>,
}

impl Planned<'_> {
    pub(crate) fn pending(&self) -> bool {
        self.roads.is_some() || self.planning.is_some()
    }
}

/// Works out the cars' way round the town once its roads, its shape and the
/// shape of every car have been read, in the background: turning, none of
/// any of them is to go off the road.
fn plan_the_way(
    roads: Option<Res<TownRoads>>,
    islands: Res<Islands>,
    hulls: Query<&Hull, (With<Car>, Without<Lapping>)>,
    mut commands: Commands,
) {
    let Some(roads) = roads else {
        return;
    };
    let Some(land) = islands.corners(Venue::Town) else {
        return;
    };
    if hulls.iter().count() < CARS.len() {
        return;
    }
    // Worked out for the longest of them, which has the least room to turn.
    let Some(car) = hulls.iter().max_by(|a, b| a.half.x.total_cmp(&b.half.x)).map(Hull::footprint) else {
        return;
    };
    commands.remove_resource::<TownRoads>();
    let (road, markings) = (roads.road.clone(), roads.markings.clone());
    let land = land.to_vec();
    let task = AsyncComputeTaskPool::get().spawn(async move {
        let started = std::time::Instant::now();
        let (land, road) = (Island::new(&land), Island::new(&road));
        let paint = Paint {
            land: &land,
            road: &road,
            markings: &markings,
        };
        let route = Route::read(&paint, &car, CARS.len());
        match &route {
            Some(route) => {
                let behind: Vec<f64> = (0..CARS.len() as u8).map(|number| route.behind(number)).collect();
                info!(
                    "the cars' way round the town: {} lanes, {:.0} m, in {} s, each car {:?} s behind the first \
                     (worked out in {} ms for {car:?})",
                    route.lanes(),
                    route.length(),
                    route.lap(),
                    behind,
                    started.elapsed().as_millis()
                );
            }
            None => warn!("no way round the town's roads, so no car drives them"),
        }
        route
    });
    commands.insert_resource(Planning(task));
}

/// Puts the cars' way round the town to use once it has been worked out.
fn planned(planning: Option<ResMut<Planning>>, mut commands: Commands) {
    let Some(mut planning) = planning else {
        return;
    };
    let Some(route) = check_ready(&mut planning.0) else {
        return;
    };
    commands.remove_resource::<Planning>();
    if let Some(route) = route {
        commands.insert_resource(route);
    }
}

/// Every car, from the start: nowhere, until its shape has been read, the
/// way round worked out and it is put on the road (`drive`), and from then
/// on the town, drawn there and met there.
fn spawn_cars(assets: Res<AssetServer>, mut commands: Commands) {
    for (number, model) in (0..).zip(CARS) {
        commands
            .spawn((
                Name::new("Car"),
                Car { number },
                Driven::default(),
                WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(model))),
                Transform::default(),
                Visibility::Hidden,
            ))
            .observe(read_car);
    }
    // And Bridge Wars' four, numbered on from the town's.
    for bus in 0..BUSES {
        let nowhere = Bus::on(&LANES[bus], 0.0);
        commands
            .spawn((
                Name::new("Bridge Wars bus"),
                Car {
                    number: FIRST_BUS + bus as u8,
                },
                Lapping {
                    bus,
                    now: nowhere,
                    then: nowhere,
                    clock: 0.0,
                },
                Driven::default(),
                WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(ARENA_BUS))),
                Transform::default(),
                Visibility::Hidden,
            ))
            .observe(read_car);
    }
}

/// Reads the car's shape out of its model once it has spawned, every mesh of
/// it in the car's own space, and gives each of its wheels a middle of its
/// own to turn about.
///
/// Each object in Blender is one part of its shape, all its materials
/// together, as the glTF loader makes a mesh of each: the body is closed only
/// as a whole, and its paint alone, round the seats sunk into it, would be a
/// box with no top over them, and the seats taken for the inside of it
/// (`Island::blocked`).
#[allow(clippy::too_many_arguments)]
fn read_car(
    ready: On<WorldInstanceReady>,
    cars: Query<&Car>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, Option<&MeshMaterial3d<StandardMaterial>>), Without<SkinnedMesh>>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    placement: TransformHelper,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let car = ready.entity;
    let (Ok(model), Ok(root)) = (cars.get(car).map(Car::model), placement.compute_global_transform(car)) else {
        return;
    };
    let into_car = root.affine().inverse();
    // Each object's triangles, by the object.
    let mut pieces: Vec<(Option<Entity>, Vec<[Vec3; 3]>)> = Vec::new();
    let mut wheels: Vec<WheelPart> = Vec::new();
    // The box round all its wheels.
    let mut wheel_box: Option<(Vec3, Vec3)> = None;
    for part in children.iter_descendants(car) {
        let Ok((mesh, material)) = parts.get(part) else {
            continue;
        };
        let Ok(place) = placement.compute_global_transform(part) else {
            continue;
        };
        let in_car = GlobalTransform::from(into_car * place.affine());
        let object = parents.get(part).ok().map(ChildOf::parent);
        let mut corners = Vec::new();
        let read = meshes
            .get(&mesh.0)
            .is_some_and(|asset| island::add_mesh(&mut corners, asset, &in_car));
        if !read {
            warn!("{model}: could not read one of its meshes, so bodies will pass through it");
            continue;
        }
        // A wheel is a mesh of an object called that in Blender.
        let is_wheel = [Some(part), object].into_iter().flatten().any(|entity| {
            names
                .get(entity)
                .is_ok_and(|name| is_wheel(name.as_str()))
        });
        if is_wheel {
            wheels.push((part, mesh.0.clone(), material.map(|m| m.0.clone()), in_car.affine()));
            wheel_box = corners.iter().flatten().fold(wheel_box, |reach, &corner| {
                Some(reach.map_or((corner, corner), |(low, high)| (low.min(corner), high.max(corner))))
            });
        }
        match pieces.iter_mut().find(|(of, _)| *of == object) {
            Some((_, triangles)) => triangles.extend(corners),
            None => pieces.push((object, corners)),
        }
    }
    let all: Vec<Vec3> = pieces.iter().flat_map(|(_, triangles)| triangles.iter().flatten()).copied().collect();
    if all.is_empty() {
        warn!("{model} has nothing in it to stand on");
        return;
    }
    let (low, high) = all
        .iter()
        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), &corner| {
            (low.min(corner), high.max(corner))
        });
    let parts: Vec<&[[Vec3; 3]]> = pieces.iter().map(|(_, triangles)| triangles.as_slice()).collect();
    let turning = split_wheels(&wheels, &mut meshes);
    let (front, middle) = (front(low, high), ((low + high) * 0.5).xz());
    let (base, wheels_ahead) = axles(turning.iter().map(|wheel| (wheel.middle.xz() - middle).dot(front)));
    let hull = Hull {
        shape: Island::of_parts(&parts),
        front,
        middle,
        lowest: low.y,
        reach: all.iter().map(|corner| corner.xz().length()).fold(0.0, f32::max),
        half: half(low, high),
        base,
        wheels_ahead,
        wheels: wheel_room(low, high, wheel_box),
    };
    let across = hull.front.perp();
    let axle = Vec3::new(across.x, 0.0, across.y);
    // A bus's front wheels do not steer: it is placed on the road whole.
    hang_wheels(&mut commands, car, turning, &wheels, axle, |_| false);
    commands.entity(car).insert(hull);
}

/// A mesh of one of a car's wheel parts, as found in its model: the part,
/// its mesh and material, and where it stands in the car's own space.
pub(crate) type WheelPart = (Entity, Handle<Mesh>, Option<Handle<StandardMaterial>>, Affine3A);

/// Hangs each of `wheels` on `car` as a copy of its own meshes, made about
/// its middle, to turn about `axle`, a line across the car ([`Turns`]), the
/// ones `in_front` steering too, as the front wheels of the car you drive do
/// (`drive`); and hides the wheels as modelled, `parts`, which are drawn no
/// more: their turning copies are.
pub(crate) fn hang_wheels(
    commands: &mut Commands,
    car: Entity,
    wheels: Vec<Wheel>,
    parts: &[WheelPart],
    axle: Vec3,
    in_front: impl Fn(&Wheel) -> bool,
) {
    for wheel in wheels {
        let front = in_front(&wheel);
        let Wheel { middle, radius, meshes } = wheel;
        let pivot = commands
            .spawn((
                Name::new("Car wheel"),
                Turns { axle, radius, front },
                Transform::from_translation(middle),
                Visibility::Inherited,
                ChildOf(car),
            ))
            .id();
        for (mesh, material) in meshes {
            let mut part = commands.spawn((Mesh3d(mesh), Transform::default(), ChildOf(pivot)));
            if let Some(material) = material {
                part.insert(MeshMaterial3d(material));
            }
        }
    }
    for (part, ..) in parts {
        commands.entity(*part).insert(Visibility::Hidden);
    }
}

/// Which way the front of a car whose model fits between `low` and `high`, in
/// its own space, faces across the ground: along its longer side, toward
/// Blender's -X, the hood of Hajun's first car, or -Y, Blender's front, the
/// bus's windscreen, whichever it is longer along. Blender's -X is +x here
/// and its -Y is -z: the glTF loader turns models half round
/// (`GltfConvertCoordinates`).
pub(crate) fn front(low: Vec3, high: Vec3) -> Vec2 {
    let size = high - low;
    if size.x >= size.z { Vec2::X } else { Vec2::NEG_Y }
}

/// Half the length and half the width of a car whose model fits between
/// `low` and `high`, in its own space: along its front ([`front`]) and across.
pub(crate) fn half(low: Vec3, high: Vec3) -> Vec2 {
    let size = (high - low) * 0.5;
    if front(low, high) == Vec2::X { Vec2::new(size.x, size.z) } else { Vec2::new(size.z, size.x) }
}

/// Half the length and half the width of the box round the wheels of a car
/// whose model fits between `low` and `high`, in its own space, and whose
/// wheels fit in `wheels`: along its front, as long as they are from the
/// front of the front ones to the back of the back ones, and across it, as
/// far out from its middle as they go. With no wheels, all of it.
fn wheel_room(low: Vec3, high: Vec3, wheels: Option<(Vec3, Vec3)>) -> Vec2 {
    let Some((wheels_low, wheels_high)) = wheels else {
        return half(low, high);
    };
    let middle = (low + high) * 0.5;
    let long = (wheels_high - wheels_low) * 0.5;
    let out = (wheels_high - middle).abs().max((wheels_low - middle).abs());
    if front(low, high) == Vec2::X { Vec2::new(long.x, out.z) } else { Vec2::new(long.z, out.x) }
}

/// How far apart a car's front and back wheels are, and how far ahead of its
/// footprint's middle the middle of them is, from how far ahead of it each of
/// its wheels' middles is (`ahead`), along its front: the front ones the
/// furthest ahead, the back ones the furthest behind. With no wheels, its
/// wheels are all in its middle.
pub(crate) fn axles(ahead: impl IntoIterator<Item = f32>) -> (f32, f32) {
    let (back, front) = ahead
        .into_iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(back, front), at| (back.min(at), front.max(at)));
    if front < back { (0.0, 0.0) } else { (front - back, (front + back) * 0.5) }
}

/// Where the car numbered `number` is, and which way it is turned, `seconds`
/// since 1970: its front and back wheels on the middle of its lane, its front
/// facing from the one to the other, and its wheels on the road. With how far
/// it has come.
pub(crate) fn place_at(route: &Route, hull: &Hull, number: u8, seconds: f64) -> (Place, f64) {
    let (on_road, way, distance) = route.on_wheels(seconds - route.behind(number), hull.base);
    let turn = Quat::from_rotation_y(heading(way) - heading(hull.front));
    let wheels = hull.middle + hull.front * hull.wheels_ahead;
    let at = on_road - turn * Vec3::new(wheels.x, 0.0, wheels.y) - Vec3::Y * hull.lowest;
    (Place { at, turn }, distance)
}

/// The turn about the upright that has -z face `way`, across the ground.
pub(crate) fn heading(way: Vec2) -> f32 {
    (-way.x).atan2(-way.y)
}

/// Puts each car where the clock says it is, keeping where it was the frame
/// before for whoever is riding it, and on the town, the first time. Only
/// what has changed is written.
///
/// One of Bridge Wars' buses ([`Lapping`]) is put where the game has it
/// going ([`ArenaBuses`]) by the town's clock itself, whatever `RT_CAR_AT`
/// says and whether or not the town's way round has been worked out, and
/// on Bridge Wars' map: while you are on it, there being nobody to move
/// them for otherwise, and once a game has had any.
pub(crate) fn drive(
    clock: Res<CarClock>,
    town: Res<TownClock>,
    buses: Res<ArenaBuses>,
    route: Option<Res<Route>>,
    me: Query<&Venue, With<crate::Player>>,
    mut cars: Query<(Entity, &Car, &Hull, &mut Transform, &mut Driven, Option<&mut Lapping>, Option<&Venue>), Without<crate::Player>>,
    mut commands: Commands,
) {
    let seconds = clock.now(&town);
    // Bridge Wars' buses are moved only while you are on their map: with
    // nobody there to see or meet them they are where the clock has them
    // all the same, the moment anyone is.
    let in_the_arena = me.single().is_ok_and(|venue| *venue == ROAD);
    for (entity, car, hull, mut transform, mut driven, lapping, on) in &mut cars {
        let (place, distance, seconds, venue) = match lapping {
            Some(_) if !in_the_arena && on.is_some() => {
                if driven.placed {
                    driven.placed = false;
                }
                continue;
            }
            Some(mut lapping) => {
                let seconds = town.now();
                let Some((round, _)) = buses.0.going(lapping.bus, seconds) else {
                    continue;
                };
                let now = Bus::on(&LANES[lapping.bus], round);
                let then = if driven.placed { lapping.now } else { now };
                *lapping = Lapping {
                    bus: lapping.bus,
                    now,
                    then,
                    clock: seconds,
                };
                (Lapping::place(&now), round, seconds, ROAD)
            }
            None => {
                let Some(route) = route.as_ref() else {
                    continue;
                };
                let (place, distance) = place_at(route, hull, car.number, seconds);
                (place, distance, seconds, Venue::Town)
            }
        };
        let then = if driven.placed { driven.now } else { place };
        *driven = Driven {
            now: place,
            then,
            seconds,
            distance,
            placed: true,
        };
        transform.set_if_neq(Transform::from_translation(place.at).with_rotation(place.turn));
        if on != Some(&venue) {
            commands.entity(entity).insert(venue);
        }
    }
}

/// One of the car's wheels: where its middle is in the car's own space, how
/// big round it is, and its meshes, one to each material, made about its
/// middle.
pub(crate) struct Wheel {
    pub(crate) middle: Vec3,
    pub(crate) radius: f32,
    meshes: Vec<(Handle<Mesh>, Option<Handle<StandardMaterial>>)>,
}

/// A wheel's turning, about its axle, a line across the car through its
/// middle, as fast as the car goes over its radius; and, one of the front
/// wheels of the car you drive, about the upright as it steers (`drive`).
#[derive(Component)]
pub(crate) struct Turns {
    pub(crate) axle: Vec3,
    pub(crate) radius: f32,
    pub(crate) front: bool,
}

/// The car's wheels, among the meshes of its parts called [`WHEEL`]: each
/// mesh, placed in the car's own space by `in_car`, broken into the pieces
/// its triangles make, and the pieces of all of them that are round about the
/// same middle taken together as one wheel. Each gets a copy of each mesh
/// with only its own triangles in it, made about its middle.
pub(crate) fn split_wheels(parts: &[WheelPart], meshes: &mut Assets<Mesh>) -> Vec<Wheel> {
    // Each piece: which part, its triangles by their corners' numbers, and
    // the box round it in the car's space.
    let mut pieces: Vec<(usize, Vec<u32>, Vec3, Vec3)> = Vec::new();
    for (index, (_, handle, _, in_car)) in parts.iter().enumerate() {
        let Some(mesh) = meshes.get(handle) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            continue;
        };
        let points: Vec<Vec3> = positions
            .iter()
            .map(|&corner| in_car.transform_point3(Vec3::from(corner)))
            .collect();
        let order: Vec<u32> = match mesh.indices() {
            Some(indices) => indices.iter().map(|at| at as u32).collect(),
            None => (0..points.len() as u32).collect(),
        };
        for triangles in loose_pieces(&points, &order) {
            let (low, high) = triangles
                .iter()
                .map(|&corner| points[corner as usize])
                .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), p| (low.min(p), high.max(p)));
            pieces.push((index, triangles, low, high));
        }
    }
    let boxes: Vec<(Vec3, Vec3)> = pieces.iter().map(|&(_, _, low, high)| (low, high)).collect();
    gather(&boxes)
        .into_iter()
        .map(|(low, high, members)| {
            let middle = (low + high) * 0.5;
            let made = parts
                .iter()
                .enumerate()
                .filter_map(|(index, (_, handle, material, in_car))| {
                    let triangles: Vec<u32> = members
                        .iter()
                        .filter(|&&piece| pieces[piece].0 == index)
                        .flat_map(|&piece| pieces[piece].1.iter().copied())
                        .collect();
                    if triangles.is_empty() {
                        return None;
                    }
                    let mesh = meshes.get(handle)?;
                    let about = Affine3A::from_translation(-middle) * *in_car;
                    Some((meshes.add(part_of(mesh, &triangles, &about)), material.clone()))
                })
                .collect();
            Wheel {
                middle,
                radius: ((high.y - low.y) * 0.5).max(0.05),
                meshes: made,
            }
        })
        .collect()
}

/// The pieces whose boxes, from their lowest corner to their highest, are
/// `boxes`, taken together where they are about the same middle: as near to
/// it as half the size of the bigger box. Each lot as the box round it all
/// and which of the pieces it is.
fn gather(boxes: &[(Vec3, Vec3)]) -> Vec<(Vec3, Vec3, Vec<usize>)> {
    let mut lots: Vec<(Vec3, Vec3, Vec<usize>)> = Vec::new();
    for (piece, &(low, high)) in boxes.iter().enumerate() {
        let middle = (low + high) * 0.5;
        let near = lots.iter_mut().find(|(l, h, _)| {
            let size = (*h - *l).max_element().max((high - low).max_element());
            ((*l + *h) * 0.5).distance(middle) < size * 0.5
        });
        match near {
            Some((l, h, members)) => {
                *l = l.min(low);
                *h = h.max(high);
                members.push(piece);
            }
            None => lots.push((low, high, vec![piece])),
        }
    }
    lots
}

/// The pieces the triangles `order` make of the corners `points`, joined
/// where they share a corner, or one in the same place: each as the numbers
/// of its triangles' corners, three to a triangle.
fn loose_pieces(points: &[Vec3], order: &[u32]) -> Vec<Vec<u32>> {
    let key = |at: u32| {
        let p = (points[at as usize] * 1e4).round().as_ivec3();
        (p.x, p.y, p.z)
    };
    let triangles: Vec<&[u32]> = order.chunks_exact(3).collect();
    let mut parent: Vec<usize> = (0..triangles.len()).collect();
    fn root(parent: &mut [usize], mut at: usize) -> usize {
        while parent[at] != at {
            parent[at] = parent[parent[at]];
            at = parent[at];
        }
        at
    }
    let mut owner = std::collections::HashMap::new();
    for (index, triangle) in triangles.iter().enumerate() {
        for &corner in *triangle {
            match owner.get(&key(corner)) {
                Some(&other) => {
                    let (a, b) = (root(&mut parent, other), root(&mut parent, index));
                    parent[a.max(b)] = a.min(b);
                }
                None => {
                    owner.insert(key(corner), index);
                }
            }
        }
    }
    let mut pieces: Vec<(usize, Vec<u32>)> = Vec::new();
    for (index, triangle) in triangles.iter().enumerate() {
        let top = root(&mut parent, index);
        match pieces.iter_mut().find(|(first, _)| *first == top) {
            Some((_, corners)) => corners.extend_from_slice(triangle),
            None => pieces.push((top, triangle.to_vec())),
        }
    }
    pieces.into_iter().map(|(_, corners)| corners).collect()
}

/// A copy of `mesh` with only the triangles `order` names in it, every corner
/// moved by `about`: its points, its normals and its tangents, and whatever
/// else it has of each corner as it is.
fn part_of(mesh: &Mesh, order: &[u32], about: &Affine3A) -> Mesh {
    let mut kept: Vec<u32> = order.to_vec();
    kept.sort_unstable();
    kept.dedup();
    let renumber = |at: u32| kept.binary_search(&at).unwrap() as u32;
    // Normals go by the inverse of the turn and stretch, transposed, so that
    // a part stretched one way still has them square to its faces.
    let normals = about.matrix3.inverse().transpose();
    let mut part = Mesh::new(mesh.primitive_topology(), mesh.asset_usage);
    for (attribute, values) in mesh.attributes() {
        let picked = match values {
            VertexAttributeValues::Float32x3(all) => {
                let pick = kept.iter().map(|&at| Vec3::from(all[at as usize]));
                VertexAttributeValues::Float32x3(if attribute.id == Mesh::ATTRIBUTE_POSITION.id {
                    pick.map(|p| about.transform_point3(p).to_array()).collect()
                } else if attribute.id == Mesh::ATTRIBUTE_NORMAL.id {
                    pick.map(|n| (normals * Vec3A::from(n)).normalize_or_zero().to_array()).collect()
                } else {
                    pick.map(|value| value.to_array()).collect()
                })
            }
            VertexAttributeValues::Float32x2(all) => {
                VertexAttributeValues::Float32x2(kept.iter().map(|&at| all[at as usize]).collect())
            }
            VertexAttributeValues::Float32x4(all) => {
                let pick = kept.iter().map(|&at| all[at as usize]);
                VertexAttributeValues::Float32x4(if attribute.id == Mesh::ATTRIBUTE_TANGENT.id {
                    pick.map(|[x, y, z, w]| {
                        let way = about.transform_vector3(Vec3::new(x, y, z)).normalize_or_zero();
                        [way.x, way.y, way.z, w]
                    })
                    .collect()
                } else {
                    pick.collect()
                })
            }
            _ => continue,
        };
        part.insert_attribute(attribute.clone(), picked);
    }
    part.insert_indices(Indices::U32(order.iter().map(|&at| renumber(at)).collect()));
    part
}

/// Turns each wheel as far round as the car has gone over its radius. Only
/// what has changed is written.
fn turn_wheels(
    cars: Query<(&Driven, &Children), With<Car>>,
    mut wheels: Query<(&Turns, &mut Transform)>,
) {
    for (driven, children) in &cars {
        for child in children.iter() {
            let Ok((turns, mut transform)) = wheels.get_mut(child) else {
                continue;
            };
            let round = TAU as f64 * f64::from(turns.radius);
            let angle = (driven.distance.rem_euclid(round) / f64::from(turns.radius)) as f32;
            // Rolling forward, the top of the wheel goes the way the car does.
            let rotation = Quat::from_axis_angle(turns.axle, -angle);
            if transform.rotation != rotation {
                transform.rotation = rotation;
            }
        }
    }
}

/// The cars, for everything that has to say where a rider is on one: where
/// each is now, and where it was a moment ago.
#[derive(SystemParam)]
pub(crate) struct Cars<'w, 's> {
    route: Option<Res<'w, Route>>,
    clock: Res<'w, CarClock>,
    buses: Res<'w, ArenaBuses>,
    cars: Query<'w, 's, (Entity, &'static Car, &'static Hull, &'static Driven)>,
}

impl Cars<'_, '_> {
    /// The car numbered `number`, and where it is now, once it is on the
    /// road.
    pub(crate) fn numbered(&self, number: u8) -> Option<(Entity, Place)> {
        self.cars
            .iter()
            .find(|(_, car, _, driven)| car.number == number && driven.placed)
            .map(|(entity, .., driven)| (entity, driven.now))
    }

    /// The number of the car `entity`, and where it is now, once it is on
    /// the road.
    pub(crate) fn of(&self, entity: Entity) -> Option<(u8, Place)> {
        self.cars
            .get(entity)
            .ok()
            .filter(|(.., driven)| driven.placed)
            .map(|(_, car, _, driven)| (car.number, driven.now))
    }

    /// Where the car numbered `number` was `ago` seconds before now.
    pub(crate) fn before(&self, number: u8, ago: f64) -> Option<Place> {
        let (_, _, hull, driven) = self
            .cars
            .iter()
            .find(|(_, car, _, driven)| car.number == number && driven.placed)?;
        // One of Bridge Wars' buses was where the game had it then.
        if let Some(bus) = number.checked_sub(FIRST_BUS) {
            return self.buses.0.at(usize::from(bus), driven.seconds - ago).map(|bus| Lapping::place(&bus));
        }
        let route = self.route.as_ref()?;
        Some(place_at(route, hull, number, self.clock.before(driven.seconds, ago)).0)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// One of Hajun's cars, as its file `model` has it, in its own space:
    /// each object's triangles, and the box round them all.
    pub(crate) fn hajuns_car(model: &str) -> (Vec<Vec<[Vec3; 3]>>, Vec3, Vec3) {
        let pieces = crate::island::glb::objects(&crate::island::glb::read(model));
        let (low, high) = pieces
            .iter()
            .flatten()
            .flatten()
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), &corner| {
                (low.min(corner), high.max(corner))
            });
        (pieces, low, high)
    }

    /// The wheels of the car `model`, in its own space, as the game takes
    /// them apart ([`split_wheels`]): each one's box, the pieces of its wheel
    /// objects round one middle.
    pub(crate) fn wheels_of(model: &str) -> Vec<(Vec3, Vec3)> {
        let mut boxes: Vec<(Vec3, Vec3)> = Vec::new();
        for part in crate::island::glb::read(model).iter().filter(|part| is_wheel(&part.node)) {
            let points: Vec<Vec3> = part.triangles.iter().flatten().copied().collect();
            let order: Vec<u32> = (0..points.len() as u32).collect();
            for piece in loose_pieces(&points, &order) {
                boxes.push(
                    piece
                        .iter()
                        .map(|&at| points[at as usize])
                        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| (l.min(p), h.max(p))),
                );
            }
        }
        gather(&boxes).into_iter().map(|(low, high, _)| (low, high)).collect()
    }

    /// The car `model`'s shape, as the game reads it.
    pub(crate) fn hull_of(model: &str) -> Hull {
        let (pieces, low, high) = hajuns_car(model);
        let parts: Vec<&[[Vec3; 3]]> = pieces.iter().map(Vec::as_slice).collect();
        let (front, middle) = (front(low, high), ((low + high) * 0.5).xz());
        let wheels = wheels_of(model);
        let (base, wheels_ahead) =
            axles(wheels.iter().map(|&(low, high)| (((low + high) * 0.5).xz() - middle).dot(front)));
        let wheel_box = wheels.iter().copied().reduce(|(l, h), (a, b)| (l.min(a), h.max(b)));
        Hull {
            shape: Island::of_parts_for_tests(&parts),
            front,
            middle,
            lowest: low.y,
            reach: pieces.iter().flatten().flatten().map(|corner| corner.xz().length()).fold(0.0, f32::max),
            half: half(low, high),
            base,
            wheels_ahead,
            wheels: wheel_room(low, high, wheel_box),
        }
    }

    /// The room each of the cars takes on the road, in the order of [`CARS`].
    pub(crate) fn footprints() -> Vec<roads::Footprint> {
        CARS.iter().map(|model| hull_of(model).footprint()).collect()
    }

    #[test]
    fn the_bus_has_its_wheels_where_they_are_modelled() {
        // Its front wheels 3.77 m ahead of its middle and its back ones 2.75
        // m behind, as Hajun's export of 2026-10-24 has them, give or take a
        // centimetre for whatever is done to it after.
        let bus = hull_of("mybuilds/bus.glb").footprint();
        assert!((bus.base - 6.52).abs() < 0.3, "{bus:?}");
        assert!((bus.ahead + 0.51).abs() < 0.3, "{bus:?}");
        assert!(bus.wheels.x < bus.half.x && (bus.wheels.y - bus.half.y).abs() < 0.1, "{bus:?}");
        // A car with no wheels turns about its middle.
        assert_eq!(axles([]), (0.0, 0.0));
        assert_eq!(axles([1.5, -1.0, 1.5, -1.0]), (2.5, 0.25));
    }

    #[test]
    fn a_car_faces_along_its_longer_side() {
        // Modelled along Blender's x, as Hajun's first is, its hood at -x: +x
        // here.
        let (low, high) = (Vec3::new(-3.0, -0.3, -1.75), Vec3::new(3.0, 1.0, 1.75));
        assert_eq!(front(low, high), Vec2::X);
        assert_eq!(half(low, high), Vec2::new(3.0, 1.75));
        // Turned to face Blender's -Y, as every other model faces: -z here.
        let (low, high) = (Vec3::new(-1.75, -0.3, -3.0), Vec3::new(1.75, 1.0, 3.0));
        assert_eq!(front(low, high), Vec2::NEG_Y);
        assert_eq!(half(low, high), Vec2::new(3.0, 1.75));
        // And each of Hajun's is one or the other, whatever has been done to
        // it.
        for model in CARS {
            let (_, low, high) = hajuns_car(model);
            let size = high - low;
            let way = front(low, high);
            assert!(if way == Vec2::X { size.x >= size.z } else { size.z > size.x }, "{model}");
        }
    }

    #[test]
    fn the_cars_stand_on_the_road_facing_the_way_they_go() {
        let (land, road, markings) = crate::roads::tests::round_town();
        let hulls: Vec<Hull> = CARS.iter().map(|model| hull_of(model)).collect();
        let car = hulls.iter().max_by(|a, b| a.half.x.total_cmp(&b.half.x)).unwrap().footprint();
        let paint = Paint { land: &land, road: &road, markings: &markings };
        let route = Route::read(&paint, &car, CARS.len()).unwrap();
        // The loop, a twentieth of a second apart, and how far off it a point is.
        let line: Vec<Vec2> = (0..(route.lap() / 0.05) as usize).map(|k| route.at(k as f64 * 0.05).0.xz()).collect();
        let off_the_line = |at: Vec2| {
            (0..line.len())
                .map(|k| {
                    let (a, b) = (line[k], line[(k + 1) % line.len()]);
                    let along = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                    (a + (b - a) * along).distance(at)
                })
                .fold(f32::INFINITY, f32::min)
        };
        let back_wheels = |place: &Place, hull: &Hull| {
            let at = hull.middle + hull.front * (hull.wheels_ahead - hull.base * 0.5);
            place.outward(Vec3::new(at.x, 0.0, at.y))
        };
        for (number, hull) in (0..).zip(&hulls) {
            for step in 0..40 {
                let seconds = 1.76e9 + step as f64 * 4.9;
                let (place, _) = place_at(&route, hull, number, seconds);
                // Its front wheels on the loop, and its back ones following
                // them, on the road.
                let at = hull.middle + hull.front * (hull.wheels_ahead + hull.base * 0.5);
                let on = place.outward(Vec3::new(at.x, 0.0, at.y)).xz();
                assert!(off_the_line(on) < 0.05, "car {number}'s front wheels {} m off its way", off_the_line(on));
                let back = back_wheels(&place, hull).xz();
                assert!(road.floor(back, 1.0).is_some(), "car {number}'s back wheels off the road at {back}");
                // Its wheels on the road, at 0 in the new town.
                assert!(place.outward(Vec3::Y * hull.lowest).y.abs() < 0.03, "{place:?}");
            }
            // All the way round, its back wheels going the way it faces, as a
            // car's do, never sideways: its middle goes a little to the side
            // of the way it faces turning, as a bus's does. And never faster
            // than its top speed, but along an open road, twice that.
            let mut seconds = 0.0;
            while seconds < route.lap() {
                let (place, _) = place_at(&route, hull, number, seconds);
                let (soon, _) = place_at(&route, hull, number, seconds + 0.05);
                let ahead = place.turn * Vec3::new(hull.front.x, 0.0, hull.front.y);
                assert!(hull.facing(&place).distance(ahead.xz()) < 1e-6);
                let went = (back_wheels(&soon, hull) - back_wheels(&place, hull)).normalize_or_zero();
                assert!(went == Vec3::ZERO || ahead.dot(went) > 0.99, "car {number} facing {ahead}, its back going {went}");
                let speed = soon.at.distance(place.at) / 0.05;
                assert!(speed < roundtown_net::cars::TOP_SPEED * crate::roads::OPEN_ROAD * 1.05, "{speed} m/s");
                seconds += 0.05;
            }
        }
        // The second car where the first was, as far behind it as it goes.
        let behind = route.behind(1);
        assert!(behind > 0.0 && behind < route.lap());
        let (first, _) = place_at(&route, &hulls[0], 0, 1.76e9);
        let (second, _) = place_at(&route, &hulls[1], 1, 1.76e9 + behind);
        let middle = |place: &Place, hull: &Hull| place.outward(Vec3::new(hull.middle.x, 0.0, hull.middle.y)).xz();
        assert!(middle(&first, &hulls[0]).distance(middle(&second, &hulls[1])) < 1e-3);
    }

    #[test]
    fn bridge_wars_bus_is_as_the_rules_have_it_and_all_of_it_on_the_road_all_the_way_round() {
        use roundtown_net::bridge_wars::{BUS_HALF_LENGTH, BUS_HALF_WIDTH, BUS_ROAD, BUS_TALL};
        // The server has no model: what it goes by is the model's own
        // size, to the centimetre, made about the middle of its footprint
        // with its wheels on its own ground and its front toward -Z.
        let hull = hull_of(ARENA_BUS);
        assert_eq!(hull.front, Vec2::NEG_Y);
        assert!((hull.half.x - BUS_HALF_LENGTH).abs() < 0.01 && (hull.half.y - BUS_HALF_WIDTH).abs() < 0.01, "{:?}", hull.half);
        assert!(hull.middle.length() < 0.01 && hull.lowest.abs() < 0.01, "{:?} {}", hull.middle, hull.lowest);
        let (_, low, high) = hajuns_car(ARENA_BUS);
        // Its roof is over what a bus's front still hits, and nobody
        // jumps that high.
        assert!(high.y - low.y > BUS_TALL + 0.2 && BUS_TALL > 1.64 + 1.0);
        // Its floor is where its doorways are walked in at, a step up.
        let floor = hull.shape.floor(Vec2::new(0.0, 0.5), 1.5).expect("a floor");
        assert!((0.4..0.495).contains(&floor), "{floor}");
        // The model stands where the rules say, facing the way it goes,
        // its doorways on the kerb's side: away from the pond in the
        // outer half of the ring, toward it in the inner.
        for lane in &LANES {
            let bus = Bus::on(lane, 123.0);
            let place = Lapping::place(&bus);
            assert!(hull.facing(&place).distance(bus.way) < 1e-4);
            let nose = place.outward(Vec3::new(0.0, 0.0, -BUS_HALF_LENGTH));
            assert!(nose.xz().distance(bus.world(Vec2::new(0.0, BUS_HALF_LENGTH))) < 1e-3);
            let kerb_side = place.outward(Vec3::new(1.0, 0.0, 0.0));
            assert_eq!(kerb_side.xz().length() > place.at.xz().length(), lane.anticlockwise, "{lane:?}");
        }
        // Where the town's own way of reading a road has a bus on that
        // map is the rules' outside lane: the outside lane of the outer
        // half of the ring.
        let (land, road, markings) = crate::roads::pvp_town_tests::pvp_town();
        let paint = Paint { land: &land, road: &road, markings: &markings };
        let route = Route::read(&paint, &hull.footprint(), 2).expect("a way round");
        for step in 0..200 {
            let out = route.at(route.lap() * f64::from(step) / 200.0).0.xz().length();
            assert!((out - LANES[0].out).abs() < 0.05, "{out} m out");
        }
        // And all the way round every lane, every part of its bus is over
        // the road, level with its wheels: nothing of it over a kerb, the
        // strip down the middle, a lamp or the edge of the map.
        for step in 0..(720 * LANES.len()) {
            let lane = &LANES[step % LANES.len()];
            let bus = Bus::on(lane, f64::from(lane.length()) * (step / LANES.len()) as f64 / 720.0);
            for across in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                for along in [-1.0, -0.6, -0.2, 0.2, 0.6, 1.0] {
                    let at = bus.world(Vec2::new(across * (BUS_HALF_WIDTH + 0.1), along * (BUS_HALF_LENGTH + 0.1)));
                    assert!(road.floor(at, 1.0).is_some(), "off the road at {at}");
                    let ground = land.floor(at, BUS_ROAD + 3.0).expect("land under it");
                    assert!((ground - BUS_ROAD).abs() < 0.05, "{ground} m up at {at}");
                }
            }
        }
    }

    #[test]
    fn a_place_and_its_own_space_undo_each_other() {
        let place = Place {
            at: Vec3::new(20.0, 0.1, -4.0),
            turn: Quat::from_rotation_y(0.7),
        };
        let body = Transform::from_xyz(21.0, 1.1, -3.5).with_rotation(Quat::from_rotation_y(2.0));
        let back = place.world(&place.local(&body));
        assert!(back.translation.distance(body.translation) < 1e-5);
        assert!(back.rotation.angle_between(body.rotation) < 1e-5);
    }

    #[test]
    fn the_wheels_are_four_pieces_round_their_own_middles() {
        for model in CARS {
            let parts = crate::island::glb::read(model);
            let wheel: Vec<&crate::island::glb::Part> = parts.iter().filter(|part| is_wheel(&part.node)).collect();
            assert!(!wheel.is_empty(), "{model}");
            // Each of its meshes broken into its pieces, and the pieces about
            // the same middle taken together: four wheels, at the car's
            // corners.
            let mut boxes: Vec<(Vec3, Vec3)> = Vec::new();
            for part in &wheel {
                let points: Vec<Vec3> = part.triangles.iter().flatten().copied().collect();
                let order: Vec<u32> = (0..points.len() as u32).collect();
                for piece in loose_pieces(&points, &order) {
                    boxes.push(
                        piece
                            .iter()
                            .map(|&at| points[at as usize])
                            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| (l.min(p), h.max(p))),
                    );
                }
            }
            let wheels = gather(&boxes);
            assert_eq!(wheels.len(), 4, "{model}: {wheels:?}");
            for (low, high, _) in wheels {
                // Round, side on, and out toward a corner of the car.
                let (tall, long) = (high.y - low.y, (high.x - low.x).max(high.z - low.z));
                assert!((tall - long).abs() < tall * 0.2, "{model}: {tall} tall, {long} long");
                let middle = (low + high) * 0.5;
                assert!(middle.x.abs() > 0.5 && middle.z.abs() > 0.5, "{model}: {middle}");
            }
        }
        // Called a wheel, however else it is called, but a steering wheel.
        assert!(is_wheel("wheels") && is_wheel("Roadster wheel front left") && is_wheel("Wheel.003"));
        assert!(!is_wheel("Roadster") && !is_wheel("steering wheel") && !is_wheel("Steering_Wheel"));
    }
}
