//! **The Lifeline** as this device flies and draws it (since 2026-12-15;
//! Hajun: "instead of making ur teammate teleport to you, you teleport to
//! your teammate, after a shrinking timer effect like the potion effect").
//! All of what is below holds with the two of them the other way round:
//! a pull's `seat` is whoever is carried, since then whoever used it, and
//! its `by` the teammate they come to, so the body flown is the one that
//! asked, the bubble is round them and the ribbon runs from their teammate
//! to them. What is new here is [`Reach`]: whether there is anyone for
//! yours to carry you to, which its button's wait asks (`utility`).
//!
//! A Life Grip as this device flies and draws it (since 2026-12-13; Hajun's
//! sheet: "it pulls your teammate through the air wherever they are to in
//! front of you ... no collision ... pull shouldnt be instant, but like
//! transition time similar to the time it takes for lifeweaver to pull
//! you, similar visual effects and mechanism"). What it does is the
//! host's: online the server's (`server/src/arena/black/grip.rs`), offline
//! this device's own game's (`arena/black/grip.rs`); its rules
//! `roundtown_net::bridge_wars::black::grip`'s.
//!
//! Every pull begun is [`Seen`] here: told by the server to everyone in
//! the game (`Tell::Grip`), or written by this device's own game offline.
//! **A body is flown by the device that moves it** ([`Flight`]): online
//! your own, the server having put you back where it has you first
//! (`Tell::PutBack`); offline anyone's, the computer's players' and yours.
//! It goes along the pull's own arc ([`Pull::at`]), through everything,
//! deaf to the stick (`Frozen`), sending nothing to the server meanwhile,
//! which has you where the arc has you; a bridge being built is let go of
//! as it begins and building is on again as you come down. Whoever is seen
//! pulled has, on every device, a ribbon of light in their team's colour
//! from the one who pulled them to them, wavering along, and a bubble round
//! them ([`Ribbon`], [`Bubble`]; the integrator's, after Lifeweaver's), for
//! the pull's length and a moment after, fading. Each a thing in the world,
//! unlit and see-through, on the fight's venue and gone with it.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy_replicon::prelude::Remote;
use roundtown_net::bridge_wars::black::grip::{Pull, teammate};
use roundtown_net::{Member, Tell, Venue, arena_team};

use crate::arena::{Fighting, InArena, Resources};
use crate::bridge::Bridging;
use crate::lobby::Seat;
use crate::ui::ui;
use crate::{Dead, Frozen, Player, PlayerJump, Shove, WalkCycle, range};

/// How high over the feet the ribbon runs, at each end, in metres: about
/// a body's middle. Mine.
const CHEST: f32 = 1.0;
/// How wide the ribbon's glow is, and its bright middle, in metres. Mine.
const RIBBON_WIDE: f32 = 0.6;
const RIBBON_CORE: f32 = 0.16;
/// How far the ribbon wavers to either side of the straight way, in
/// metres, how long each wave along it is (a short one has one wave all
/// the same), and how fast they run from the one who pulls to the one
/// pulled, in waves a second; and how long a twist of it is. Mine.
const WAVER: f32 = 0.35;
const WAVE_LENGTH: f32 = 7.0;
const WAVE_SPEED: f32 = 2.5;
const TWIST_LENGTH: f32 = 10.0;
/// How far in from either end the ribbon narrows to a quarter of itself,
/// in metres: a long one is as wide by the bodies as a short one, all of
/// it on the screen overhead. Mine.
const TAPER: f32 = 2.5;
/// How long each piece the ribbon is drawn in is, in metres, and how few
/// and how many pieces it has at most.
const PIECE: f32 = 0.5;
const PIECES_LEAST: usize = 24;
const PIECES_MOST: usize = 240;
/// How see-through the ribbon's glow is, its middle, the bubble and the
/// bubble's rim, at their brightest. Mine.
const GLOW_ALPHA: f32 = 0.7;
const CORE_ALPHA: f32 = 0.95;
const BUBBLE_ALPHA: f32 = 0.28;
const RIM_ALPHA: f32 = 0.9;
/// How far the ribbon's and the rim's middle colour is drawn toward
/// `black.grip.core` from the team's. Mine.
const CORE_SHARE: f32 = 0.45;
/// The bubble round the one pulled: how far out, in metres, and how high
/// its middle is over their feet; how long it takes to swell to that, and
/// how much it breathes in and out, how many times a second. Mine.
const BUBBLE: f32 = 1.0;
const BUBBLE_UP: f32 = 0.9;
const BUBBLE_SWELL: f32 = 0.15;
const BUBBLE_BREATH: f32 = 0.05;
const BUBBLE_BREATHS: f32 = 3.0;
/// How long after a pull's own end what is drawn of it stays, in seconds,
/// for everyone else's copy of the one pulled, two updates behind, to have
/// come down too, and then how long it takes to fade. Mine.
const LINGER: f32 = 0.15;
const FADE: f32 = 0.3;

/// A pull begun, seen here: the server's word online (`Tell::Grip`), this
/// device's own game's offline (`arena/black/grip.rs`).
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Seen(pub(crate) Pull);

/// A body flown along a pull by this device ([`fly`]): yours online,
/// anyone's offline. `froze`: held still by it (`Frozen`), yours, and
/// offline the computer's players' too;
/// `building`: you were building as it began, and are again once down;
/// `was`: what held it still as the pull began and holds it again once
/// down (the integrator's, at the merge, 2026-12-14: whoever drives an RC
/// car stands frozen while they do, `arena::black::rc::drive`, and pulled
/// to their teammate they drive on).
#[derive(Component, Debug)]
pub(crate) struct Flight {
    pub(crate) pull: Pull,
    froze: bool,
    building: bool,
    was: Option<Frozen>,
}

/// A body this device flew has come down where its pull was to
/// (`landed`), or been let go of out of the fight: offline for its game to
/// stand it there and hurt it again (`arena/black/grip.rs`).
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct CameDown {
    pub(crate) seat: usize,
    pub(crate) body: Entity,
    pub(crate) to: Vec3,
    pub(crate) landed: bool,
}

/// The ribbon of light drawn for a pull, from the one who pulled to the
/// one pulled, its mesh made afresh every frame it is drawn.
#[derive(Component)]
pub(crate) struct Ribbon {
    pull: Pull,
    age: f32,
    mesh: Handle<Mesh>,
}

/// The bubble round whoever is pulled, and its rim (`rim`).
#[derive(Component)]
pub(crate) struct Bubble {
    pull: Pull,
    age: f32,
    rim: bool,
}

/// What every pull's ribbon and bubble are drawn with, made once.
#[derive(Resource)]
struct Shapes {
    ball: Handle<Mesh>,
    rim: Handle<Mesh>,
}

/// Whether there is anyone for your Lifeline to carry you to, as this
/// device sees it ([`reach`]): your teammate's body in the fight, not dead
/// (out for good is dead here too). Its button's wait is not begun
/// without, and is put down as they go (`utility::buttons`, `drink`):
/// the host would refuse it at the wait's end all the same, nothing
/// spent. Mine.
#[derive(Resource, Default, PartialEq, Eq, Clone, Copy, Debug)]
pub(crate) struct Reach(pub(crate) bool);

/// The metres of bridge you had while you were last alive: online, a fall
/// counted dead here an instant before the server's word that you were
/// pulled out of it ([`start`]) gives them back.
#[derive(Resource, Default)]
struct Kept(f32);

pub(crate) fn plugin(app: &mut App) {
    app.add_message::<Seen>()
        .add_message::<CameDown>()
        .init_resource::<Kept>()
        .init_resource::<Reach>()
        .add_systems(Startup, make)
        .add_systems(Update, reach.before(crate::arena::ArenaSystems))
        .add_systems(
            Update,
            (keep, hear, start, fly, draw_ribbons, draw_bubbles)
                .chain()
                .after(crate::move_bodies)
                .before(crate::follow_camera),
        );
}

fn make(mut meshes: ResMut<Assets<Mesh>>, mut commands: Commands) {
    commands.insert_resource(Shapes {
        ball: meshes.add(Sphere::new(1.0).mesh().ico(3).expect("a sphere")),
        rim: meshes.add(Torus::new(0.96, 1.04)),
    });
}

/// Keeps the metres of bridge you have while you are alive ([`Kept`]).
fn keep(me: Query<(), (With<Player>, Without<Dead>)>, stock: Res<Resources>, mut kept: ResMut<Kept>) {
    if !me.is_empty() && kept.0 != stock.bridge_metres {
        kept.0 = stock.bridge_metres;
    }
}

/// Online, a pull the server says has begun (`Tell::Grip`), in a game of
/// Bridge Wars here.
fn hear(mut tells: MessageReader<Tell>, fighting: Res<Fighting>, mut seen: MessageWriter<Seen>) {
    for tell in tells.read() {
        if let Tell::Grip(pull) = tell
            && fighting.online
            && fighting.venue.is_some_and(|venue| venue.is_arena())
            && pull.sane()
        {
            seen.write(Seen(*pull));
        }
    }
}

/// The body of whoever is in `seat` here, if there is one in the fight:
/// yours by [`Player`]; online everyone else's by their member's id, as
/// the server sends them; offline the computer's players' by their seat.
#[allow(clippy::type_complexity)]
fn body_of(
    seat: usize,
    fighting: &Fighting,
    bodies: &Query<(Entity, &Transform, &Venue, Option<&Seat>, Option<&Member>, Has<Player>, Has<Remote>, &InheritedVisibility), With<WalkCycle>>,
) -> Option<Entity> {
    let mine = fighting.seat.map(usize::from) == Some(seat) && !fighting.watched;
    let id = fighting.members.get(seat).copied().filter(|id| *id != 0);
    bodies
        .iter()
        .find(|(_, _, venue, at, member, you, remote, _)| {
            if !venue.is_arena() {
                return false;
            }
            if mine {
                *you
            } else if fighting.online {
                *remote && !*you && member.is_some_and(|member| Some(member.id) == id)
            } else {
                !*remote && at.is_some_and(|at| at.0 == seat)
            }
        })
        .map(|(body, ..)| body)
}

/// Says whether your Lifeline has anyone to carry you to ([`Reach`]),
/// while a fight of Bridge Wars is on that is yours to play: written only
/// as it changes.
#[allow(clippy::type_complexity)]
fn reach(
    fighting: Res<Fighting>,
    bodies: Query<(Entity, &Transform, &Venue, Option<&Seat>, Option<&Member>, Has<Player>, Has<Remote>, &InheritedVisibility), With<WalkCycle>>,
    dead: Query<(), With<Dead>>,
    mut reach: ResMut<Reach>,
) {
    let open = fighting.playing
        && !fighting.watched
        && fighting.venue.is_some_and(|venue| venue.is_arena())
        && fighting
            .seat
            .and_then(|seat| teammate(usize::from(seat)))
            .and_then(|mate| body_of(mate, &fighting, &bodies))
            .is_some_and(|body| !dead.contains(body));
    reach.set_if_neq(Reach(open));
}

/// Each pull seen: its ribbon and bubble drawn on every device, and the
/// one pulled flown here if this device moves their body: yours online,
/// put back on its feet if a fall had counted you dead here an instant
/// before (the server going by the pull, which came first); anyone's
/// offline.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn start(
    mut seen: MessageReader<Seen>,
    fighting: Res<Fighting>,
    bodies: Query<(Entity, &Transform, &Venue, Option<&Seat>, Option<&Member>, Has<Player>, Has<Remote>, &InheritedVisibility), With<WalkCycle>>,
    dead: Query<(), With<Dead>>,
    // What holds each body still already, whether it is in the air on a
    // Ground Slam (`black::slam`), and the pull this device still flies it
    // on, if another came before this one was down.
    held: Query<(Option<&Frozen>, Has<crate::black::slam::Flying>, Option<&Flight>)>,
    shapes: Option<Res<Shapes>>,
    (mut bridging, mut stock, kept): (ResMut<Bridging>, ResMut<Resources>, Res<Kept>),
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut commands: Commands,
) {
    let Some(venue) = fighting.venue.filter(|venue| venue.is_arena()) else {
        seen.clear();
        return;
    };
    for &Seen(pull) in seen.read() {
        let seat = usize::from(pull.seat);
        info!("seat {seat} is carried to seat {}, {:.1} s", pull.by, pull.secs);
        if let Some(shapes) = shapes.as_deref() {
            draw(&mut commands, shapes, &mut meshes, &mut materials, pull, venue);
        }
        let Some(body) = body_of(seat, &fighting, &bodies) else {
            continue;
        };
        let (_, _, _, _, _, you, remote, _) = bodies.get(body).expect("found");
        if remote {
            continue;
        }
        let (frozen, slamming, before) = held.get(body).map_or((None, false, None), |(frozen, slamming, before)| {
            (frozen.copied(), slamming, before.map(|flight| (flight.building, flight.was)))
        });
        // Held still by this device while it flies it: yours; and offline
        // everyone's (the grip's checker's finding 3, the integrator's at
        // the merge: a computer's player was stepped on by `move_bodies`
        // under what it last meant, falling faster each frame before `fly`
        // put it back on its arc, and could be counted dead as a rescue
        // began near the bottom of its fall).
        let froze = you || !fighting.online;
        let (building, was) = match before {
            // Pulled again while this device still flies the pull before
            // (a second grip pressed as the first came down on the server;
            // the checker's finding 4): what that one set aside, this one
            // gives back, the building and what held the body alike. (Read
            // afresh, what holds it now is the first pull's own hold, and
            // would have been put back for good.)
            Some(kept) => kept,
            None => {
                let building = you && bridging.0;
                if building {
                    bridging.0 = false;
                }
                (building, frozen.filter(|_| !slamming))
            }
        };
        let mut flown = commands.entity(body);
        // In the air on a Ground Slam, it is the slam's no longer, which
        // comes down nowhere (the integrator's, at the merge of the two,
        // 2026-12-14; the server's `Game::slam_cut`, and offline
        // `arena::black::slam`'s `land`): both would have flown the one
        // body. What held it still was the slam's, and goes with it.
        if slamming {
            flown.try_remove::<(crate::black::slam::Flying, Frozen, crate::Carried)>();
        }
        flown.insert(Flight { pull, froze, building, was });
        if froze {
            flown.insert(Frozen { placed: true });
        }
        if you && fighting.online && dead.contains(body) {
            info!("pulled out of the void as it was counted a fall");
            flown.remove::<Dead>();
            if stock.bridge_metres != kept.0 {
                stock.bridge_metres = kept.0;
            }
        }
    }
}

/// Every body this device flies, a frame along its pull: where the arc has
/// it, written only as it moves. Down at its end, it stands there, nothing
/// carrying it on, and is yours again (or the game's, offline:
/// [`CameDown`]); out of the fight, it is let go of where it is.
#[allow(clippy::type_complexity)]
fn fly(
    time: Res<Time>,
    fighting: Res<Fighting>,
    mut bodies: Query<(Entity, &mut Transform, &mut Flight, Option<&mut Shove>, Option<&mut PlayerJump>, Option<&Seat>, &Venue, Option<&Frozen>)>,
    mut bridging: ResMut<Bridging>,
    mut down: MessageWriter<CameDown>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let fight = fighting.venue.is_some_and(|venue| venue.is_arena());
    for (body, mut transform, mut flight, shove, jump, seat, venue, frozen) in &mut bodies {
        let landed = flight.pull.tick(dt);
        let here = flight.pull.at();
        if fight && venue.is_arena() && transform.translation != here {
            transform.translation = here;
        }
        if landed || !fight || !venue.is_arena() {
            let mut flown = commands.entity(body);
            flown.remove::<Flight>();
            // Yours again; or held as it was before the pull (an RC car's
            // driver, who drives on); or, let go of by something else
            // meanwhile (that car's end, which frees its driver), left
            // free.
            if flight.froze {
                match (frozen, flight.was) {
                    (Some(_), Some(was)) => {
                        flown.insert(was);
                    }
                    (Some(_), None) => {
                        flown.remove::<Frozen>();
                    }
                    (None, _) => {}
                }
            }
            if flight.building && fight && !bridging.0 {
                bridging.0 = true;
            }
            if let Some(mut shove) = shove {
                shove.across = Vec2::ZERO;
            }
            if let Some(mut jump) = jump {
                jump.velocity_y = 0.0;
            }
            let seat = seat.map_or(usize::from(flight.pull.seat), |seat| seat.0);
            down.write(CameDown {
                seat,
                body,
                to: flight.pull.to(),
                landed: landed && fight && venue.is_arena(),
            });
        }
    }
}

/// The ribbon, bubble and rim of a pull begun, on `venue`.
fn draw(
    commands: &mut Commands,
    shapes: &Shapes,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pull: Pull,
    venue: Venue,
) {
    let team = arena_team(usize::from(pull.by));
    let file = ui();
    let colour = file.colours.arena.team(team);
    let core = colour.mix(&file.black.grip.core, CORE_SHARE);
    let mesh = meshes.add(ribbon(pull.from() + Vec3::Y * CHEST, pull.to() + Vec3::Y * CHEST, 0.0, colour, core));
    commands.spawn((
        Ribbon { pull, age: 0.0, mesh: mesh.clone() },
        InArena,
        venue,
        Name::new("Life Grip's ribbon"),
        Mesh3d(mesh),
        MeshMaterial3d(materials.add(look(Color::WHITE))),
        Transform::IDENTITY,
        Visibility::Inherited,
        bevy::light::NotShadowCaster,
        bevy::light::NotShadowReceiver,
    ));
    for (rim, mesh, tint, alpha) in [(false, &shapes.ball, colour, BUBBLE_ALPHA), (true, &shapes.rim, core, RIM_ALPHA)] {
        commands.spawn((
            Bubble { pull, age: 0.0, rim },
            InArena,
            venue,
            Name::new("Life Grip's bubble"),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.add(look(tint.with_alpha(alpha)))),
            Transform::from_translation(pull.from() + Vec3::Y * BUBBLE_UP).with_scale(Vec3::ZERO),
            Visibility::Inherited,
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
    }
}

/// What the ribbon and the bubble are made of: unlit, see-through, as
/// bright as an unlit line is drawn (`range::bright`), seen from either
/// side.
fn look(colour: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: range::bright(colour),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    }
}

/// How much of what is drawn of a pull `age` seconds old is there, 1 to
/// nothing: all of it until its end and a moment after ([`LINGER`]), then
/// fading ([`FADE`]).
fn strength(pull: &Pull, age: f32) -> f32 {
    (1.0 - (age - pull.secs - LINGER).max(0.0) / FADE).clamp(0.0, 1.0)
}

/// Whether what is drawn of a pull `age` seconds old has gone.
fn gone(pull: &Pull, age: f32) -> bool {
    age >= pull.secs + LINGER + FADE
}

/// How many pieces a ribbon `length` metres long is drawn in.
fn pieces(length: f32) -> usize {
    ((length / PIECE).ceil() as usize).clamp(PIECES_LEAST, PIECES_MOST)
}

/// The ribbon from `from` to `to`, `age` seconds into its pull: a flat
/// strip lying across the ground's way, as the camera overhead sees it
/// best, its glow in `colour` and its middle `core`, wavering to either
/// side along its way (waves running from the one who pulls to the one
/// pulled) and narrowing to its ends, twisting as it goes. Never empty.
fn ribbon(from: Vec3, to: Vec3, age: f32, colour: Color, core: Color) -> Mesh {
    let along = to - from;
    let length = along.length();
    let across = Vec3::new(-along.z, 0.0, along.x).normalize_or(Vec3::X);
    let count = pieces(length);
    let waves = (length / WAVE_LENGTH).max(1.0);
    let twists = (length / TWIST_LENGTH).max(1.0);
    // Narrowed over the ends' metres, or to its middle if it is short.
    let taper = TAPER.min(length * 0.5).max(1e-3);
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity((count + 1) * 4);
    let mut colours: Vec<[f32; 4]> = Vec::with_capacity((count + 1) * 4);
    let mut indices: Vec<u32> = Vec::with_capacity(count * 12);
    let (glow, middle) = (colour.with_alpha(GLOW_ALPHA).to_linear().to_f32_array(), core.with_alpha(CORE_ALPHA).to_linear().to_f32_array());
    for strip in 0..2 {
        let (wide, tint, up) = if strip == 0 { (RIBBON_WIDE, glow, 0.0) } else { (RIBBON_CORE, middle, 0.01) };
        let first = positions.len() as u32;
        for piece in 0..=count {
            let share = piece as f32 / count as f32;
            let in_from_an_end = (share.min(1.0 - share) * length / taper).min(1.0);
            let swell = (FRAC_PI_2 * in_from_an_end).sin();
            let wave = (TAU * (waves * share - WAVE_SPEED * age)).sin();
            let twist = 0.35 + 0.65 * (TAU * (twists * share - 0.8 * age)).cos().abs();
            let middle = from + along * share + across * (WAVER * swell * wave) + Vec3::Y * up;
            let half = across * (0.5 * wide * (0.25 + 0.75 * swell) * twist);
            positions.push((middle - half).to_array());
            positions.push((middle + half).to_array());
            colours.push(tint);
            colours.push(tint);
        }
        for piece in 0..count as u32 {
            let a = first + piece * 2;
            indices.extend_from_slice(&[a, a + 2, a + 1, a + 1, a + 2, a + 3]);
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
}

/// Each ribbon a frame on: from the body of whoever pulled to the body of
/// whoever is pulled, as each is drawn here (where the pull has them, if
/// either is not here), fading at its end, and gone. One whose puller is
/// not to be seen here (unseen) is not drawn.
#[allow(clippy::type_complexity)]
fn draw_ribbons(
    time: Res<Time>,
    fighting: Res<Fighting>,
    bodies: Query<(Entity, &Transform, &Venue, Option<&Seat>, Option<&Member>, Has<Player>, Has<Remote>, &InheritedVisibility), With<WalkCycle>>,
    mut ribbons: Query<(Entity, &mut Ribbon, &MeshMaterial3d<StandardMaterial>, &mut Visibility), Without<WalkCycle>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let file = ui();
    for (entity, mut ribbon_of, look_of, mut shown) in &mut ribbons {
        ribbon_of.age += dt;
        let (pull, age) = (ribbon_of.pull, ribbon_of.age);
        if gone(&pull, age) {
            meshes.remove(&ribbon_of.mesh);
            materials.remove(&look_of.0);
            commands.entity(entity).despawn();
            continue;
        }
        let place = |seat: u8| body_of(usize::from(seat), &fighting, &bodies).and_then(|body| bodies.get(body).ok());
        let by = place(pull.by);
        let seen = by.is_none_or(|(.., visible)| visible.get());
        shown.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
        if !seen {
            continue;
        }
        let from = by.map_or(pull.to(), |(_, at, ..)| at.translation) + Vec3::Y * CHEST;
        let to = place(pull.seat).map_or(pull.at_age(age), |(_, at, ..)| at.translation) + Vec3::Y * CHEST;
        let colour = file.colours.arena.team(arena_team(usize::from(pull.by)));
        let core = colour.mix(&file.black.grip.core, CORE_SHARE);
        if let Some(mut mesh) = meshes.get_mut(&ribbon_of.mesh) {
            *mesh = ribbon(from, to, age, colour, core);
        }
        let wanted = range::bright(Color::WHITE.with_alpha(strength(&pull, age)));
        if materials.get(&look_of.0).is_some_and(|material| material.base_color != wanted)
            && let Some(mut material) = materials.get_mut(&look_of.0)
        {
            material.base_color = wanted;
        }
    }
}

/// Each bubble and rim a frame on: round the body of whoever is pulled, as
/// it is drawn here, swelling as it begins and breathing, fading at its
/// end, and gone; hidden while they are not to be seen here.
#[allow(clippy::type_complexity)]
fn draw_bubbles(
    time: Res<Time>,
    fighting: Res<Fighting>,
    bodies: Query<(Entity, &Transform, &Venue, Option<&Seat>, Option<&Member>, Has<Player>, Has<Remote>, &InheritedVisibility), With<WalkCycle>>,
    mut bubbles: Query<(Entity, &mut Bubble, &MeshMaterial3d<StandardMaterial>, &mut Transform, &mut Visibility), Without<WalkCycle>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let file = ui();
    for (entity, mut bubble, look_of, mut transform, mut shown) in &mut bubbles {
        bubble.age += dt;
        let (pull, age) = (bubble.pull, bubble.age);
        if gone(&pull, age) {
            materials.remove(&look_of.0);
            commands.entity(entity).despawn();
            continue;
        }
        let them = body_of(usize::from(pull.seat), &fighting, &bodies).and_then(|body| bodies.get(body).ok());
        let seen = them.is_none_or(|(.., visible)| visible.get());
        shown.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
        if !seen {
            continue;
        }
        let feet = them.map_or(pull.at_age(age), |(_, at, ..)| at.translation);
        let swell = (age / BUBBLE_SWELL).clamp(0.0, 1.0);
        let breath = 1.0 + BUBBLE_BREATH * (TAU * BUBBLE_BREATHS * age).sin();
        let wanted = Transform::from_translation(feet + Vec3::Y * BUBBLE_UP).with_scale(Vec3::splat(BUBBLE * swell * breath));
        transform.set_if_neq(wanted);
        let colour = file.colours.arena.team(arena_team(usize::from(pull.by)));
        let (tint, alpha) = if bubble.rim { (colour.mix(&file.black.grip.core, CORE_SHARE), RIM_ALPHA) } else { (colour, BUBBLE_ALPHA) };
        let wanted = range::bright(tint.with_alpha(alpha * strength(&pull, age)));
        if materials.get(&look_of.0).is_some_and(|material| material.base_color != wanted)
            && let Some(mut material) = materials.get_mut(&look_of.0)
        {
            material.base_color = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pull() -> Pull {
        Pull::new(0, 4, Vec3::new(20.0, 0.25, 5.0), Vec3::new(0.0, 0.25, -1.5))
    }

    #[test]
    fn what_is_drawn_of_a_pull_stays_its_length_and_a_moment_and_then_fades_and_goes() {
        let pull = pull();
        assert_eq!(strength(&pull, 0.0), 1.0);
        assert_eq!(strength(&pull, pull.secs + LINGER), 1.0);
        let fading = strength(&pull, pull.secs + LINGER + FADE * 0.5);
        assert!((fading - 0.5).abs() < 1e-4, "{fading}");
        assert!(!gone(&pull, pull.secs + LINGER + FADE * 0.9));
        assert!(gone(&pull, pull.secs + LINGER + FADE));
    }

    #[test]
    fn the_ribbon_runs_from_one_to_the_other_wavering_no_further_than_it_may_and_is_never_empty() {
        let (from, to) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(12.0, 1.0, 0.0));
        for age in [0.0, 0.3, 1.1] {
            let mesh = ribbon(from, to, age, Color::srgb(1.0, 0.0, 0.0), Color::WHITE);
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("positions");
            };
            let count = pieces(12.0);
            assert_eq!(positions.len(), (count + 1) * 4);
            assert_eq!(mesh.indices().map(Indices::len), Some(count * 12));
            for at in positions {
                let at = Vec3::from_array(*at);
                assert!((-1e-3..=12.0 + 1e-3).contains(&at.x), "{at}");
                assert!(at.z.abs() <= WAVER + RIBBON_WIDE * 0.5 + 1e-3, "{at}");
                assert!((at.y - 1.0).abs() <= 0.011, "{at}");
            }
            // Its ends are where the two are.
            let first = (Vec3::from_array(positions[0]) + Vec3::from_array(positions[1])) * 0.5;
            let last = (Vec3::from_array(positions[2 * count]) + Vec3::from_array(positions[2 * count + 1])) * 0.5;
            assert!(first.distance(from) < 1e-4 && last.distance(to) < 1e-4, "{first} {last}");
        }
        // A long one is as wide by either body as a short one, a few
        // metres in: what the camera overhead has of it there.
        for length in [12.0, 140.0] {
            let to = from + Vec3::X * length;
            let mesh = ribbon(from, to, 0.0, Color::WHITE, Color::WHITE);
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("positions");
            };
            let count = pieces(length);
            assert!(count >= PIECES_LEAST && count <= PIECES_MOST && (count == PIECES_MOST || length / count as f32 <= PIECE));
            let widest_near = |end: f32| {
                (0..=count)
                    .filter(|piece| (piece * 2 + 1 < positions.len()) && ((*piece as f32 / count as f32) * length - end).abs() <= TAPER)
                    .map(|piece| Vec3::from_array(positions[piece * 2]).distance(Vec3::from_array(positions[piece * 2 + 1])))
                    .fold(0.0, f32::max)
            };
            assert!(widest_near(0.0) >= RIBBON_WIDE * 0.5, "{length}: {}", widest_near(0.0));
            assert!(widest_near(length) >= RIBBON_WIDE * 0.5, "{length}: {}", widest_near(length));
        }
        // The same at no length at all: drawn, and nothing that is no number.
        let mesh = ribbon(from, from, 0.5, Color::WHITE, Color::WHITE);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("positions");
        };
        assert!(positions.iter().flatten().all(|n| n.is_finite()));
    }

    /// Offline, a body flown along a pull: where its arc has it each frame,
    /// held still while it flies, building let go of and on again once
    /// down, and its coming down said; out of the fight, let go of at once.
    #[test]
    fn a_body_flown_goes_along_its_pull_and_comes_down_where_it_was_to() {
        use std::time::Duration;

        use bevy::ecs::message::Messages;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Seen>()
            .add_message::<CameDown>()
            .add_message::<Tell>()
            .init_resource::<Kept>()
            .init_resource::<Resources>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .insert_resource(Bridging(true))
            .insert_resource(Fighting {
                seat: Some(4),
                venue: Some(Venue::Arena(roundtown_net::ArenaMap::Town)),
                ..Fighting::default()
            })
            .add_systems(Update, (keep, hear, start, fly).chain());
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / 60.0)));
        let venue = Venue::Arena(roundtown_net::ArenaMap::Town);
        let you = app
            .world_mut()
            .spawn((Player, Seat(4), venue, Transform::from_xyz(30.0, -6.0, 2.0), WalkCycle::default(), Shove::default(), PlayerJump::default(), InheritedVisibility::VISIBLE))
            .id();
        let bot = app
            .world_mut()
            .spawn((Seat(1), venue, Transform::from_xyz(5.0, 0.25, 5.0), WalkCycle::default(), InheritedVisibility::VISIBLE))
            .id();
        app.update();
        let pull = Pull::new(0, 4, Vec3::new(30.0, -6.0, 2.0), Vec3::new(0.0, 0.25, -1.5));
        app.world_mut().write_message(Seen(pull));
        app.update();
        app.update();
        assert!(app.world().get::<Flight>(you).is_some() && app.world().get::<Frozen>(you).is_some_and(|frozen| frozen.placed));
        assert!(!app.world().resource::<Bridging>().0, "building let go of as it begins");
        assert!(app.world().get::<Flight>(bot).is_none());
        let mut went = Vec::new();
        for _ in 0..200 {
            app.update();
            went.push(app.world().get::<Transform>(you).expect("you").translation);
            if app.world().get::<Flight>(you).is_none() {
                break;
            }
        }
        assert!(app.world().get::<Frozen>(you).is_none(), "yours again");
        assert!(app.world().resource::<Bridging>().0, "building on again");
        let down = *went.last().expect("flown");
        assert!(down.distance(pull.to()) < 1e-4, "{down}");
        assert!((went.len() as f32 / 60.0 - pull.secs).abs() < 0.1, "{} frames for {} s", went.len(), pull.secs);
        assert!(went.iter().all(|at| at.y >= -6.0 - 1e-3), "never under where it began");
        let said: Vec<CameDown> = app.world_mut().resource_mut::<Messages<CameDown>>().drain().collect();
        assert!(matches!(said.as_slice(), [CameDown { seat: 4, to, landed: true, .. }] if to.distance(pull.to()) < 1e-4), "{said:?}");
        // Pulled while driving an RC car, whose driver stands frozen, not
        // placed: held by the pull while it flies, and frozen as they were
        // once down, to drive on (the integrator's, at the merge).
        app.world_mut().entity_mut(you).insert(Frozen { placed: false });
        app.world_mut().write_message(Seen(pull));
        app.update();
        app.update();
        assert_eq!(app.world().get::<Frozen>(you), Some(&Frozen { placed: true }));
        for _ in 0..200 {
            app.update();
            if app.world().get::<Flight>(you).is_none() {
                break;
            }
        }
        app.update();
        assert_eq!(app.world().get::<Frozen>(you), Some(&Frozen { placed: false }), "a driver still");
        // And the car over while they fly, its driver let go of: free once
        // down, not held for good by a car that is gone.
        app.world_mut().write_message(Seen(pull));
        app.update();
        app.update();
        app.world_mut().entity_mut(you).remove::<Frozen>();
        for _ in 0..200 {
            app.update();
            if app.world().get::<Flight>(you).is_none() {
                break;
            }
        }
        app.update();
        assert!(app.world().get::<Frozen>(you).is_none(), "free, the car gone");
        // Pulled again while this device still flies the pull before:
        // free and building again once the second is down, not held for
        // good by the first pull's own hold.
        assert!(app.world().resource::<Bridging>().0);
        app.world_mut().write_message(Seen(pull));
        app.update();
        app.update();
        assert!(!app.world().resource::<Bridging>().0);
        app.world_mut().write_message(Seen(pull));
        for _ in 0..200 {
            app.update();
            if app.world().get::<Flight>(you).is_none() {
                break;
            }
        }
        app.update();
        assert!(app.world().get::<Frozen>(you).is_none(), "free after two pulls, one on the other");
        assert!(app.world().resource::<Bridging>().0, "and building again");
        // In the air on a Ground Slam: the slam's no longer as the pull
        // takes them, and theirs again once down.
        let leap = roundtown_net::bridge_wars::black::slam::Leap::aimed(Vec3::new(30.0, 0.25, 2.0), 0.0, 5.0, |_| Some(0.25));
        app.world_mut()
            .entity_mut(you)
            .insert((crate::black::slam::Flying { leap, age: 0.1 }, Frozen { placed: false }, crate::Carried));
        app.world_mut().write_message(Seen(pull));
        app.update();
        app.update();
        assert!(app.world().get::<crate::black::slam::Flying>(you).is_none(), "the slam's no longer");
        assert!(app.world().get::<crate::Carried>(you).is_none());
        assert_eq!(app.world().get::<Frozen>(you), Some(&Frozen { placed: true }), "the pull's");
        for _ in 0..200 {
            app.update();
            if app.world().get::<Flight>(you).is_none() {
                break;
            }
        }
        app.update();
        assert!(app.world().get::<Frozen>(you).is_none(), "yours again");
        let _ = app.world_mut().resource_mut::<Messages<CameDown>>().drain().count();
        // A pull of the computer's player in seat 1, and the fight over
        // as it goes: let go of where it is, not come down.
        app.world_mut().write_message(Seen(Pull::new(5, 1, Vec3::new(5.0, 0.25, 5.0), Vec3::new(0.0, 0.25, 0.0))));
        app.update();
        app.update();
        assert!(app.world().get::<Flight>(bot).is_some());
        assert_eq!(app.world().get::<Frozen>(bot), Some(&Frozen { placed: true }), "held while it flies, offline");
        app.world_mut().resource_mut::<Fighting>().venue = None;
        app.update();
        app.update();
        assert!(app.world().get::<Flight>(bot).is_none() && app.world().get::<Frozen>(bot).is_none(), "and let go of");
        let said: Vec<CameDown> = app.world_mut().resource_mut::<Messages<CameDown>>().drain().collect();
        assert!(matches!(said.as_slice(), [CameDown { seat: 1, landed: false, .. }]), "{said:?}");
    }
}
