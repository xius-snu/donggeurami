//! Standing in a house in House Builder, whatever stands between the camera
//! and you is drawn see-through, and a tap goes through it to what is behind;
//! and standing in one of the town's houses (`build::TownHouse`, since
//! 2026-10-30, Hajun: "when the player goes inside one of the houses in
//! roundtownmap it does the similar transparent thing as in the build
//! minigame"), whatever of that house does, and nothing else of the town.
//! Nowhere else is anything (Hajun, 2026-10-25: "only happen when the player
//! is inside the home in the home build battle game, not anywhere else"): in
//! the town out of its houses, on one of its buses, at home, in the lobby, or
//! on a plot outside its house, whatever stands between the camera and you
//! stays as it is, and hides you. From 2026-10-09 until then it was so
//! everywhere. The house you stand in is the one marked [`YouAreIn`], once
//! it is down.
//!
//! The camera stands where you turned and zoomed it, walls or no walls
//! (`follow_camera`): in a house, zoomed out, it is outside the house looking
//! in. Every frame you are in one, the straight lines from it to points all
//! over you, from your legs to the top of your head and out to your sides
//! ([`RINGS`]), are tried against everything drawn on your island, and
//! whatever any of them goes through fades to a quarter of itself, as
//! Roblox's Invisicam fades it, and back once none does. So whatever hides
//! any of you, however little, is out of the way (Hajun, 2026-10-13); until
//! then only what hid the middle of your body, your chest or your head was
//! (2026-10-09). Zoomed all the way in, through your own eyes, there is
//! nothing between.
//!
//! **Furniture does not fade** (Hajun, 2026-11-24: "i dont think the
//! furnitures need to be turned invisible, like couch, chair, bed, etc. they
//! can remain solid even if it hides the player from view"): whatever of the
//! shop's stands on the floor ([`furniture`]: a bed, a chair, a table, a
//! desk, the couch, a lamp) stays as it is between the camera and you, hides
//! of you what it hides, and is tapped like anything else in sight. It is
//! the house that opens: its walls, with the doors, windows and hangings in
//! them, and its ceiling. What is said of furniture below is how it faded
//! from 2026-10-09 until then, kept behind a switch ([`FURNITURE`]).
//!
//! **Nothing in the town is see-through, since 2026-11-25** (Hajun: "turn
//! off autotransparency for everything in the main lobby"): neither in one
//! of its own houses nor in a house on a plot, where what is said here of
//! them was so until then, kept behind a switch ([`IN_THE_TOWN`]). A house
//! of House Builder, and the town's houses on Blend In's venue, are as
//! they were.
//!
//! A piece of furniture, a door, a window, a town object or one of the
//! town's buses fades whole, the bus to three quarters of itself rather than
//! a quarter ([`BUS_SEEN`]); what is said here of the town, its objects and
//! its buses is how they faded until 2026-10-25, kept should fading come
//! back to them. A house, and the island itself, fade a part at a
//! time, each part as it was modelled in Blender: a
//! wall, the roof, a floor, a tree's leaves. Whatever is in a part fades with
//! it, so that no door stands solid in a wall you see through
//! ([`inside_of`]): the doors, windows and sign of a house in the
//! town, and the doors, windows and hangings in a wall of a house built in
//! House Builder. A door or a window in one of those walls, glass and all, is
//! in the way as its wall is ([`in_a_wall`]): seen through one, the wall goes
//! see-through with everything in it. Standing in a house, any of its walls
//! in the way of you takes the house's ceiling with it ([`over_your_head`]),
//! and the ceiling in the way of a camera looking down into the room at a
//! slant takes the walls on the camera's side ([`on_the_camera_side`]).
//! Bodies never fade, nor the eyes and the mouth hung on a head, which are
//! meshes of their own ([`of_a_body`]), nor water and any other glass for being in the way, as
//! they are see-through already, nor a piece being put down, nor whatever
//! the edit menu is open on, nor the ground ([`ground`]).
//!
//! Something a tap can reach (`editor::Editable`) is out of its reach for as
//! long as any of it is see-through ([`InTheWay`]): a tap goes through it, so
//! that from outside a house you can reach in and tap what is in there with
//! you. Only what is not in the way of you can be tapped.
//!
//! A part is drawn see-through with a copy of its own material, drawn with
//! alpha to coverage, so that it is one even pane however its parts overlap
//! ([`see_through`]), on both platforms alike (`RENDERING.md`).

use std::collections::{HashMap, HashSet};

use bevy::camera::primitives::Aabb;
use bevy::gltf::GltfMeshName;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use bevy::render::render_resource::Face;

use crate::build::{Ghost, Mount, OnWall, Piece, TownHouse, Wall, YouAreIn};
use crate::car::Car;
use crate::editor::{EditMenu, EditSystems, Editable};
use crate::island::{self, Faces, Venue};
use crate::map::MapObject;
use crate::{Player, ThirdPersonCamera};

/// How much of something in the way of you is drawn: a quarter of it, as
/// much as Roblox's Invisicam leaves of what it fades. None of it was tried
/// on 2026-10-13, and Hajun found that too much; what they minded in a
/// quarter was the edges of a part showing through it, which drawing it
/// with alpha to coverage takes away ([`see_through`]).
const SEEN: f32 = 0.25;
/// How much of one of the town's buses is drawn while it is in the way of
/// you: three quarters of it, more than of anything else ([`SEEN`]), so that
/// the bus is still plainly there with you seen through it (Hajun,
/// 2026-10-24: "the bus should become transparent just not that much as the
/// other ones so slightly higher opacity but still transparent"; then, of
/// half, "increase the bus opacity slightly more"). Drawn with alpha to
/// coverage and the camera's 4x MSAA, a pixel shows it in one, two or three
/// of its four samples: anything between, a GPU makes up by showing it in
/// more samples in some pixels than in the ones beside them, if it does that
/// at all. This PC's does: at 0.65 the bus came out a checkerboard,
/// neighbouring pixels 16 levels of red apart on average, where at a half
/// and at three quarters they were smooth (measured the same day). So the
/// next step up from half is three quarters. Since 2026-10-25 nothing in
/// the town fades, a bus with it ("not on the bus"): this is how much of one
/// would be drawn, should that come back.
const BUS_SEEN: f32 = 0.75;
/// Whether furniture in the way of you fades, as a wall does: turned off on
/// 2026-11-24 (Hajun: "i dont think the furnitures need to be turned
/// invisible, like couch, chair, bed, etc. they can remain solid even if it
/// hides the player from view"). Off, a piece that stands on the floor
/// ([`furniture`]) is never looked at for being in the way, so it is drawn
/// as it is and a tap lands on it; on, it fades whole and a tap goes through
/// it, as from 2026-10-09 until then.
const FURNITURE: bool = false;
/// Whether anything goes see-through in the main lobby, Round Town: in one
/// of the map's own houses (`build::TownHouse`) or in a house on a plot
/// (`stand`). Turned off on 2026-11-25 (Hajun: "turn off autotransparency for
/// everything in the main lobby", the first step of a rework of the camera
/// in a house: "it doesnt rly make sense for your camera to be outside the
/// building when you are inside the house, and transparency doesnt rly make
/// sense either for when ur inside the house"). Off, whatever stands between
/// the camera and you in the town stays as it is and hides you, in a house
/// as out of one, and a tap lands on what is drawn; on, it is as from
/// 2026-10-30 until then. Off the town nothing changes: the town's houses
/// on Blend In's venue go see-through as they did.
const IN_THE_TOWN: bool = false;
/// Whether anything goes see-through in a house of House Builder's: turned
/// off on 2026-11-29 (Hajun: "the camera should be similar camera mechanic
/// as lobby too where the camera stays within the border of the house and
/// nothing become transparent"), the camera kept in there with you as in
/// the town (`indoors::IN_HOUSE_BUILDER`). On, it is as it was until then.
const IN_HOUSE_BUILDER: bool = false;
/// How long something takes to fade, and to come back, in seconds.
const FADE_SECS: f32 = 0.15;
/// What of you the camera has to see: rings round you at these heights over
/// your feet, each as wide across you and as deep front to back as you are
/// there, the middle of each ring and points round it ([`ROUND`]). Whatever
/// hides any of them is in the way: until 2026-10-13 only the middle of you
/// counted, at 1.15, 1.4 and 1.65 m, and a wall that hid your side or your
/// legs stayed as it was.
///
/// Each is a little inside the model (`playercharacter.glb`, `lobby::MODEL`,
/// as Hajun had it on the evening of 2026-11-01; `limbperson.glb` until that
/// day, 0.42 m across at the legs, 0.78 at the body and 0.41 at the head),
/// so that a wall you stand against is not in the way of a camera on your
/// side of it: legs 0.3 m across at the shoes and 0.28 at the knees, stood
/// in under the body (`LEG_SPLAY`: as modelled they splay to 0.35 and 0.3),
/// 0.1 deep, in dark trousers to 0.66 m, then a body 0.26 across and 0.12 deep
/// in a blue top to 1.09, 0.35 across the shoulders, with the arms hanging
/// at its sides, and a round head 0.53 across from 1.11 m to 1.64, its
/// middle at 1.38, the eyes and mouth on its front. The legs' rings are no
/// wider than the legs reach (`LEG_RADIUS`), and the lowest is higher than
/// any edge the legs stand over without stepping up onto it (`EDGE_RISE`),
/// so that the step you are on is never in the way; the shoes, under it, are
/// not tried. Something thinner than the gaps between the points, about a
/// fifth of a metre, like a bar across a window, can cross you unseen.
const RINGS: [(f32, f32, f32); 8] = [
    (0.2, 0.09, 0.04),
    (0.42, 0.08, 0.04),
    (0.62, 0.1, 0.06),
    (0.85, 0.1, 0.05),
    (1.05, 0.12, 0.035),
    (1.25, 0.18, 0.18),
    (1.38, 0.2, 0.2),
    (1.55, 0.15, 0.15),
];
/// How many points round each ring of [`RINGS`], besides its middle.
const ROUND: usize = 8;
/// The top of your head, as high as the camera has to see of you.
const CROWN: f32 = 1.62;
/// How far out of the box round a part of a house or of the island something
/// else of it can reach and still be in it, and go with it, in metres.
const IN_IT: f32 = 0.05;
/// How steeply the camera has to look down on the house you are in, its
/// ceiling see-through, for the room to be open to it by the ceiling alone:
/// from straight overhead to this, only the ceiling goes; any less steep, the
/// walls on the camera's side go with it ([`on_the_camera_side`]). Over 75°
/// a 5 m wall hides less than a metre and a half of the floor along it.
const STRAIGHT_DOWN_DEG: f32 = 75.0;
/// How far round from the way the camera looks a wall's way in can be, as
/// the cosine of the angle, for the wall to be on the camera's side: 60°.
const ON_THE_CAMERA_SIDE: f32 = 0.5;

/// Out of a tap's reach, while some of it is see-through for standing between
/// the camera and you: a tap goes through it to whatever is behind (`editor`).
#[derive(Component)]
pub(crate) struct InTheWay;

/// A part drawn see-through, while it is in the way of you or fading back now
/// that it is not.
#[derive(Component)]
pub(crate) struct SeeThrough {
    /// Its own material, which it is drawn with again once it is solid.
    solid: Handle<StandardMaterial>,
    /// The see-through copy of it that it is drawn with meanwhile.
    look: Handle<StandardMaterial>,
    /// How solid its own material is: 1, or less for glass and water.
    alpha: f32,
    /// How much of that it is drawn with, from 1, as it is, down to `seen`.
    shown: f32,
    /// How much of it is drawn in the way of you: [`SEEN`], or [`BUS_SEEN`].
    seen: f32,
    /// What it is part of that a tap could reach, if anything.
    owner: Option<Entity>,
}

/// The parts that hide you from the camera this frame, and those that fade
/// along with them, each with what it is part of that a tap could reach, and
/// how much of it is drawn while it is in the way.
#[derive(Resource, Default)]
struct Hiding(HashMap<Entity, (Option<Entity>, f32)>);

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Hiding>().add_systems(
        Update,
        (find_what_hides_you, fade_what_hides_you)
            .chain()
            .after(crate::follow_camera)
            .before(EditSystems),
    );
}

/// How long what was found in the way of you is taken as found, with you
/// and the camera where they were, in seconds: what moves by itself, a
/// door's leaf, is seen to be in the way, or out of it, no later than this.
/// A part fades in [`FADE_SECS`], a little less.
const LOOK_AGAIN: f32 = 0.2;

/// What the camera's sight of you was last looked along for: the house you
/// stood in, where you and the camera were, what the edit menu was open
/// on, and when.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Looked {
    house: Entity,
    you: Transform,
    eye: Transform,
    target: Option<Entity>,
    at: f32,
}

impl Looked {
    /// Whether what was found then still holds `now`: nothing of it has
    /// changed, and it is not long since.
    fn still_good(&self, now: &Looked) -> bool {
        self.house == now.house
            && self.you == now.you
            && self.eye == now.eye
            && self.target == now.target
            && (0.0..LOOK_AGAIN).contains(&(now.at - self.at))
    }
}

/// Every part of the world that is drawn and might be in the way: everything
/// with a mesh and a material of its own, but a body.
type Parts<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Mesh3d,
        &'static MeshMaterial3d<StandardMaterial>,
        &'static Aabb,
        &'static GlobalTransform,
        &'static InheritedVisibility,
        Option<&'static SeeThrough>,
    ),
    Without<SkinnedMesh>,
>;

/// What a part is part of, looked for up the hierarchy from it.
type Lineage<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static ChildOf>,
        Has<GltfMeshName>,
        Option<&'static Piece>,
        Has<MapObject>,
        Has<Editable>,
        Has<Ghost>,
        Has<Car>,
    ),
>;

/// Finds what stands between the camera and you, while you stand in a house
/// in House Builder: whatever the lines from the camera to you go through,
/// and what fades along with it. Anywhere else, nothing.
#[allow(clippy::too_many_arguments)]
fn find_what_hides_you(
    me: Query<(&Transform, &Visibility, Option<&crate::rest::Resting>, &Venue), With<Player>>,
    cameras: Query<&Transform, (With<ThirdPersonCamera>, Without<Player>)>,
    parts: Parts,
    lineage: Lineage,
    children: Query<&Children>,
    on_walls: Query<(Entity, &OnWall)>,
    walls: Query<(Entity, &ChildOf, &Wall)>,
    house_you_are_in: Query<(Entity, &GlobalTransform, Has<TownHouse>), (With<YouAreIn>, Without<Ghost>)>,
    bodies: Query<(), With<crate::lobby::Seat>>,
    (menu, time): (Res<EditMenu>, Res<Time>),
    meshes: Res<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    mut changed: MessageReader<AssetEvent<Mesh>>,
    (mut shapes, mut inside, mut last): (Local<HashMap<AssetId<Mesh>, Faces>>, Local<HashMap<Entity, Vec<Entity>>>, Local<Option<Looked>>),
    mut hiding: ResMut<Hiding>,
) {
    let mut stale = false;
    // A mesh changed since it was read, like a wall with a new hole in it, is
    // read again the next time it is asked about.
    for event in changed.read() {
        if let AssetEvent::Modified { id } | AssetEvent::Removed { id } = *event {
            shapes.remove(&id);
            stale = true;
        }
    }
    // Only in a house that is down, not one still a ghost, and not in the
    // town ([`IN_THE_TOWN`]) nor on a plot of House Builder's
    // ([`IN_HOUSE_BUILDER`]): anywhere else, whatever is between the camera
    // and you hides you, and what was faded comes back. Through your eyes,
    // or so near them that you are not drawn, there is nothing between the
    // camera and you.
    let looked_from = house_you_are_in.single().ok().zip(me.single().ok().zip(cameras.single().ok()));
    let Some(((house, house_place, in_town), ((you, _, resting, _), eye))) = looked_from.filter(|(_, ((_, drawn, _, venue), _))| {
        **drawn != Visibility::Hidden
            && (IN_THE_TOWN || **venue != Venue::Town)
            && (IN_HOUSE_BUILDER || !matches!(**venue, Venue::Plot(_)))
    }) else {
        hiding.0.clear();
        *last = None;
        return;
    };
    // With you and the camera where they were, in the house you were in,
    // what was in the way still is, but for what has itself moved since, a
    // door swinging, a chair being carried: so it is looked for again only
    // every so often ([`Looked::still_good`]). Standing in a house, which is
    // where people stand and talk, it was looked for every frame, through
    // every part of the town, a tenth of all the world's thread did.
    let now = Looked {
        house,
        you: *you,
        eye: *eye,
        target: menu.target(),
        at: time.elapsed_secs(),
    };
    if !stale && last.as_ref().is_some_and(|then| then.still_good(&now)) {
        return;
    }
    *last = Some(now);
    hiding.0.clear();
    let resting_on = resting.and_then(crate::rest::Resting::on);
    let from = eye.translation;
    let points = points_on(you);
    // The box round every line, which nearly everything is nowhere near.
    let (reach_low, reach_high) = points
        .iter()
        .fold((from, from), |(low, high), &point| (low.min(point), high.max(point)));
    let mut found = Vec::new();
    let mut near = Vec::with_capacity(points.len());
    for (part, mesh, material, bounds, place, shown, see_through) in &parts {
        if !shown.get() {
            continue;
        }
        let (low, high) = world_box(bounds, place);
        if low.cmpgt(reach_high).any() || high.cmplt(reach_low).any() || ground(part, high.y, &lineage) {
            continue;
        }
        // In one of the town's houses, only the house: the rest of the town,
        // its other houses among it, stays as it is.
        if in_town && model_of(part, &lineage) != house {
            continue;
        }
        // Only what is drawn solid, or is see-through already for being in
        // the way: water and glass are see-through as they are. But a door
        // or a window, glass and all, is in the way as the wall it is in
        // would be (Hajun, 2026-10-16): seen through one, the wall goes
        // see-through, and what is in it with it.
        let own = see_through.map_or(&material.0, |see| &see.solid);
        let Some(look) = materials.get(own) else {
            continue;
        };
        let stands_for = match in_a_wall(part, &lineage, &on_walls) {
            Some(wall) => wall,
            None if drawn_solid(look) => part,
            None => continue,
        };
        // Then the lines that go through the box round it.
        near.clear();
        near.extend(
            points
                .iter()
                .copied()
                .filter(|&to| line_meets_box(from, to, low, high)),
        );
        if near.is_empty() {
            continue;
        }
        // Nor anything of a body: its eyes and its mouth are meshes of
        // their own, hung on its head, and hid your own face from you.
        if of_a_body(part, &lineage, &bodies) {
            continue;
        }
        // Nor furniture (Hajun, 2026-11-24): a bed, a chair or the couch
        // between the camera and you stays as it is, and hides you.
        if !FURNITURE && furniture(part, &lineage) {
            continue;
        }
        // Nor the chair, the sofa or the bed you rest on (`rest`): sat in
        // it, its back and its arms are round you, and it is not to fade
        // from under you. (With no furniture fading, [`FURNITURE`], that is
        // so of all of it already.)
        if resting_on.is_some_and(|on| model_of(part, &lineage) == on) {
            continue;
        }
        let Some(shape) = shape_of(mesh, &meshes, &mut shapes) else {
            continue;
        };
        let into = place.affine().inverse();
        let start = into.transform_point3(from);
        if near
            .iter()
            .any(|&to| shape.crosses(start, into.transform_point3(to)))
        {
            found.push(stands_for);
        }
    }
    let ceiling_of_it = |part: Entity| {
        !walls.contains(part)
            && model_of(part, &lineage) == house
            && parts.get(part).is_ok_and(|(.., bounds, place, _, _)| {
                over_your_head(world_box(bounds, place).0.y, you)
            })
    };
    // The house's ceiling in the way of a camera looking down into the room
    // at a slant takes the walls on the camera's side with it, so that the
    // room is open the way the camera looks in; looking from straight
    // overhead, the ceiling goes alone (Hajun, 2026-10-16).
    if found.iter().any(|&part| ceiling_of_it(part)) {
        let look = eye.forward().as_vec3();
        let near: Vec<Entity> = walls
            .iter()
            .filter(|(_, of, wall)| {
                of.parent() == house
                    && on_the_camera_side(
                        look,
                        house_place.affine().transform_vector3(wall.way_in()),
                    )
            })
            .map(|(wall, ..)| wall)
            .collect();
        found.extend(near);
    }
    // Any of its walls in the way of you takes its ceiling with it, so that
    // the room you are in is open to the camera from above as well (Hajun,
    // 2026-10-16).
    if found
        .iter()
        .any(|&part| walls.get(part).is_ok_and(|(_, of, _)| of.parent() == house))
    {
        let ceiling: Vec<Entity> = children
            .iter_descendants(house)
            .filter(|&part| ceiling_of_it(part))
            .collect();
        found.extend(ceiling);
    }
    let target = menu.target();
    for part in found {
        if hiding.0.contains_key(&part) {
            continue;
        }
        let Some((fellows, owner)) = fades_with(part, &lineage, &children, &parts, &on_walls, target) else {
            continue;
        };
        let seen = if of_the_car(part, &lineage) { BUS_SEEN } else { SEEN };
        // What goes with it: what is inside it, which is read once, as what
        // is in a part of a house or of the island stays in it; and if it is
        // a wall, whatever is in the wall now.
        let within = inside
            .entry(part)
            .or_insert_with(|| inside_of(&fellows, &lineage, &children, &parts));
        let along: Vec<Entity> = within
            .iter()
            .copied()
            .chain(
                on_walls
                    .iter()
                    .filter(|(_, on)| fellows.contains(&on.wall))
                    .map(|(piece, _)| piece),
            )
            .collect();
        hiding.0.extend(fellows.into_iter().map(|fellow| (fellow, (owner, seen))));
        for other in along {
            if hiding.0.contains_key(&other) {
                continue;
            }
            if let Some((fellows, owner)) = fades_with(other, &lineage, &children, &parts, &on_walls, target) {
                hiding.0.extend(fellows.into_iter().map(|fellow| (fellow, (owner, seen))));
            }
        }
    }
}

/// What has to fade along with `fellows`, a part of a house or of the island
/// fading as a whole, so that nothing of it is left standing solid in it:
/// whatever else of the same house or island is inside the box round it,
/// like the doors, windows and sign of a house in the town, which are
/// objects of their own in the model. Nothing, for anything else, which
/// fades whole already. (What is in a wall of a house built in House Builder
/// fades with it too, by `build::OnWall`.)
fn inside_of(
    fellows: &[Entity],
    lineage: &Lineage,
    children: &Query<&Children>,
    parts: &Parts,
) -> Vec<Entity> {
    let mut inside = Vec::new();
    let Some(&first) = fellows.first() else {
        return inside;
    };
    let model = model_of(first, lineage);
    let whole = lineage
        .get(model)
        .is_ok_and(|(_, _, piece, town_object, _, _, car)| {
            town_object || car || piece.is_some_and(|piece| piece.def.mount != Mount::House)
        });
    if whole {
        return inside;
    }
    let Some((low, high)) = fellows
        .iter()
        .filter_map(|&fellow| parts.get(fellow).ok())
        .map(|(_, _, _, bounds, place, ..)| world_box(bounds, place))
        .reduce(|(low, high), (l, h)| (low.min(l), high.max(h)))
    else {
        return inside;
    };
    let (low, high) = (low - IN_IT, high + IN_IT);
    for inner in children.iter_descendants(model) {
        let Ok((.., bounds, place, _, _)) = parts.get(inner) else {
            continue;
        };
        let (l, h) = world_box(bounds, place);
        if !fellows.contains(&inner)
            && l.cmpge(low).all()
            && h.cmple(high).all()
            && model_of(inner, lineage) == model
        {
            inside.push(inner);
        }
    }
    inside
}

/// The wall that `part` is a part of a door, a window or a hanging in, if it
/// is (`build::OnWall`, on it or what it is in): of a house built in House
/// Builder, its glass as well as its frame, or one of the town's houses. In
/// the way, it is the wall that is.
fn in_a_wall(part: Entity, lineage: &Lineage, on_walls: &Query<(Entity, &OnWall)>) -> Option<Entity> {
    let mut at = Some(part);
    while let Some(entity) = at {
        if let Ok((_, on)) = on_walls.get(entity) {
            return Some(on.wall);
        }
        at = lineage.get(entity).ok().and_then(|(parent, ..)| parent).map(ChildOf::parent);
    }
    None
}

/// What `part` is part of: the piece, town object or bus it is in, or else
/// the island it is on.
fn model_of(part: Entity, lineage: &Lineage) -> Entity {
    let mut at = part;
    loop {
        let Ok((parent, _, piece, town_object, _, _, car)) = lineage.get(at) else {
            return at;
        };
        match parent {
            _ if piece.is_some() || town_object || car => return at,
            Some(parent) => at = parent.parent(),
            None => return at,
        }
    }
}

/// Whether `part` is part of a piece of furniture: something of the shop's
/// that stands on the floor (`Mount::Floor`), a bed, a chair, a table, a
/// desk, the couch, a street lamp. Not a house, and not a door, a window or
/// a hanging, which are in a wall and go see-through with it. Furniture in
/// the way of you stays as it is ([`FURNITURE`]).
fn furniture(part: Entity, lineage: &Lineage) -> bool {
    lineage
        .get(model_of(part, lineage))
        .is_ok_and(|(_, _, piece, ..)| piece.is_some_and(|piece| piece.def.mount == Mount::Floor))
}

/// Fades out what has come between the camera and you, and back in what has
/// gone from between, and puts out of a tap's reach whatever any of that is
/// part of, for as long as any of it is see-through.
fn fade_what_hides_you(
    time: Res<Time>,
    hiding: Res<Hiding>,
    looks: Query<&MeshMaterial3d<StandardMaterial>>,
    mut fading: Query<(Entity, &mut SeeThrough)>,
    marked: Query<Entity, With<InTheWay>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let mut out_of_reach: HashSet<Entity> = HashSet::new();
    // Just come in the way: from now on drawn with a see-through copy of its
    // own material, as solid as it was, to fade from there.
    for (&part, &(owner, seen)) in &hiding.0 {
        out_of_reach.extend(owner);
        if fading.contains(part) {
            continue;
        }
        let Ok(own) = looks.get(part) else {
            continue;
        };
        let Some((solid, alpha)) = materials
            .get(&own.0)
            .and_then(|solid| Some((solid.clone(), own_alpha(solid)?)))
        else {
            continue;
        };
        let look = materials.add(see_through(solid, alpha));
        commands.entity(part).try_insert((
            SeeThrough {
                solid: own.0.clone(),
                look: look.clone(),
                alpha,
                shown: 1.0,
                seen,
                owner,
            },
            MeshMaterial3d(look),
        ));
    }
    // Each a step nearer as much of it as should be drawn: as little as is
    // drawn of it while it is in the way, all of it once it is not, and then
    // its own material back. However little of it that is, it takes
    // [`FADE_SECS`] to fade, and as long to come back.
    for (part, mut see) in &mut fading {
        let goal = match hiding.0.get(&part) {
            Some(&(_, seen)) => {
                see.seen = seen;
                seen
            }
            None => 1.0,
        };
        let step = time.delta_secs() / FADE_SECS * (1.0 - see.seen);
        let shown = if see.shown < goal {
            (see.shown + step).min(goal)
        } else {
            (see.shown - step).max(goal)
        };
        // All of it, and no longer in the way: its own material back, and
        // within a tap's reach again. **Whether or not it had begun to
        // fade**: in the way for a single frame, it is all there still the
        // frame after, when it is in the way no more, and until 2026-11-22
        // was left like that for good, never its own material again and
        // whatever it is part of out of a tap's reach until the app was
        // opened again (Hajun: "some objects become unclickable (like a
        // sofa) ... the seat part of the chair suddenly disappear + become
        // an unclickale chair until i reopen the app").
        if shown >= 1.0 && goal >= 1.0 {
            let mut solid = commands.entity(part);
            // Unless something else has given it a material of its own since.
            if looks.get(part).is_ok_and(|drawn| drawn.0 == see.look) {
                solid.try_insert(MeshMaterial3d(see.solid.clone()));
            }
            solid.try_remove::<SeeThrough>();
            continue;
        }
        out_of_reach.extend(see.owner);
        if shown == see.shown {
            continue;
        }
        see.shown = shown;
        if let Some(mut look) = materials.get_mut(&see.look) {
            look.base_color.set_alpha(see.alpha * shown);
        }
    }
    for owner in &marked {
        if !out_of_reach.contains(&owner) {
            commands.entity(owner).try_remove::<InTheWay>();
        }
    }
    for owner in out_of_reach {
        if !marked.contains(owner) {
            commands.entity(owner).try_insert(InTheWay);
        }
    }
}

/// Whether `material` is drawn solid, and so can be in the way: not water,
/// glass, a ghost or the sky, which are blended already. (The glass of a
/// door or a window is in the way all the same, as its wall: [`in_a_wall`].)
fn drawn_solid(material: &StandardMaterial) -> bool {
    matches!(material.alpha_mode, AlphaMode::Opaque)
}

/// How solid something drawn with `material` is, if it can fade: 1 for
/// anything solid, and its own alpha for glass and water, which fade along
/// with what they are in. `None` for anything else, like the sun's glow,
/// which is added to what is behind it.
fn own_alpha(material: &StandardMaterial) -> Option<f32> {
    match material.alpha_mode {
        AlphaMode::Opaque => Some(1.0),
        AlphaMode::Blend => Some(material.base_color.alpha()),
        _ => None,
    }
}

/// `solid` as a part in the way is drawn: in its own colours, only the side
/// of it facing the camera, and starting as solid as it was, `alpha`.
///
/// What is solid is drawn with alpha to coverage: with the camera's 4x MSAA,
/// a quarter of it covers one of the four samples in each pixel, writes its
/// depth there, and leaves the other three to what is behind. Whatever of it
/// is nearest the camera in a pixel hides the rest of it there, so a house
/// in the way is one even pane, however its parts overlap. Blended, as it
/// was until 2026-10-13, every face of it over another added another layer,
/// and the edges of its parts showed through each other, darker, which
/// Hajun found dirty. Glass and water stay blended, as they are drawn, and
/// so does anything with a texture, whose alpha Bevy sharpens to all or
/// nothing under alpha to coverage (`pbr_fragment.wgsl`): of the shop's
/// pieces, the Soft Couch was the one, until its palette picture was taken
/// out of its model for a plain blue on 2026-11-24, and none is now.
fn see_through(mut look: StandardMaterial, alpha: f32) -> StandardMaterial {
    look.alpha_mode = if look.alpha_mode == AlphaMode::Blend || look.base_color_texture.is_some() {
        AlphaMode::Blend
    } else {
        AlphaMode::AlphaToCoverage
    };
    look.base_color.set_alpha(alpha);
    look.cull_mode = Some(Face::Back);
    look.double_sided = false;
    look
}

/// The triangles of `mesh`, in its own space, read the first time they are
/// asked for. `None` until it has loaded.
fn shape_of<'a>(
    mesh: &Mesh3d,
    meshes: &Assets<Mesh>,
    shapes: &'a mut HashMap<AssetId<Mesh>, Faces>,
) -> Option<&'a Faces> {
    let id = mesh.id();
    if !shapes.contains_key(&id) {
        let mut corners = Vec::new();
        island::add_mesh(&mut corners, meshes.get(id)?, &GlobalTransform::IDENTITY);
        shapes.insert(id, Faces::of(&corners));
    }
    shapes.get(&id)
}

/// The points on `you` that the camera has to see ([`RINGS`]), where you
/// stand and the way you face.
fn points_on(you: &Transform) -> Vec<Vec3> {
    let (across, ahead) = (you.right().as_vec3(), you.forward().as_vec3());
    let round: [(f32, f32); ROUND] = std::array::from_fn(|step| {
        (step as f32 * std::f32::consts::TAU / ROUND as f32).sin_cos()
    });
    let mut points = Vec::with_capacity(RINGS.len() * (ROUND + 1) + 1);
    for (up, wide, deep) in RINGS {
        let middle = you.translation + Vec3::Y * up;
        points.push(middle);
        for (sin, cos) in round {
            points.push(middle + across * (wide * cos) + ahead * (deep * sin));
        }
    }
    points.push(you.translation + Vec3::Y * CROWN);
    points
}

/// Whether a part of the house you are in, whose box goes no lower than
/// `bottom`, is its ceiling over `you`: wholly over your head, like its roof
/// and gables, and downstairs the floor upstairs, but not the floor you stand
/// on, its walls or its stairs. It fades along with any of the house's walls
/// in the way of you.
fn over_your_head(bottom: f32, you: &Transform) -> bool {
    bottom > you.translation.y + CROWN
}

/// Whether a wall of the house you are in, into which is the way `way_in`,
/// goes with its see-through ceiling for a camera looking `look`: the camera
/// looking down into the room at a slant, rather than from straight overhead
/// ([`STRAIGHT_DOWN_DEG`]), and in over the wall, the wall facing no more
/// than 60° off the way it looks ([`ON_THE_CAMERA_SIDE`]). Across a corner,
/// that is both walls on the camera's side; looking square on, the one.
fn on_the_camera_side(look: Vec3, way_in: Vec3) -> bool {
    let down = -look.normalize_or_zero().y;
    let slant = down > 0.0 && down < STRAIGHT_DOWN_DEG.to_radians().sin();
    let (across, into) = (
        look.with_y(0.0).normalize_or_zero(),
        way_in.with_y(0.0).normalize_or_zero(),
    );
    slant && across.dot(into) > ON_THE_CAMERA_SIDE
}

/// Whether `part` is part of one of the town's cars, two buses (`car`), which
/// fade less than anything else in the way of you ([`BUS_SEEN`]).
fn of_the_car(part: Entity, lineage: &Lineage) -> bool {
    let mut at = Some(part);
    while let Some(entity) = at {
        let Ok((parent, .., car)) = lineage.get(entity) else {
            return false;
        };
        if car {
            return true;
        }
        at = parent.map(ChildOf::parent);
    }
    false
}

/// Whether `part` is part of someone's body, yours or anyone's. A body is
/// one skinned mesh, which is never a part that fades at all; but its eyes
/// and its mouth are meshes of their own, hung rigid on its head
/// (`lobby`), and so were in the way of you like anything else: standing
/// in a house you had no face (Hajun, 2026-11-22: "when the player is in
/// the house, the eye becomes transparent i think thats a bug. eyes and
/// mouth shouldnt become transparent").
fn of_a_body(part: Entity, lineage: &Lineage, bodies: &Query<(), With<crate::lobby::Seat>>) -> bool {
    let mut at = Some(part);
    while let Some(entity) = at {
        if bodies.contains(entity) {
            return true;
        }
        at = lineage.get(entity).ok().and_then(|(parent, ..)| parent.map(ChildOf::parent));
    }
    false
}

/// Whether `part`, whose box goes no higher than `top`, is the ground: the
/// island's own, not anything built or put on it, and no higher than a step
/// over the land, as the town's paving, roads and grass are, and a plot's.
/// The ground never fades. What it hides of you is your feet, below a kerb
/// or a step up from you, or your legs while you are in the sea, and made
/// see-through it would take the whole island with it: the town's paving is
/// one piece 140 m across.
fn ground(part: Entity, top: f32, lineage: &Lineage) -> bool {
    if top > crate::LAND_TOP + crate::LAND_STEP_UP {
        return false;
    }
    let mut at = Some(part);
    while let Some(entity) = at {
        let Ok((parent, _, piece, town_object, _, _, car)) = lineage.get(entity) else {
            break;
        };
        if piece.is_some() || town_object || car {
            return false;
        }
        at = parent.map(ChildOf::parent);
    }
    true
}

/// The box round a part standing at `place`, which fits in `bounds` in its
/// own space, from its lowest corner to its highest.
fn world_box(bounds: &Aabb, place: &GlobalTransform) -> (Vec3, Vec3) {
    let affine = place.affine();
    let middle = Vec3::from(affine.transform_point3a(bounds.center));
    let half = Vec3::from(affine.matrix3.abs() * bounds.half_extents);
    (middle - half, middle + half)
}

/// Whether the straight line from `from` to `to` goes through the box from
/// `low` to `high`, or ends in it.
fn line_meets_box(from: Vec3, to: Vec3, low: Vec3, high: Vec3) -> bool {
    let way = to - from;
    let (mut near, mut far) = (0.0f32, 1.0f32);
    for axis in 0..3 {
        if way[axis].abs() < 1e-9 {
            if from[axis] < low[axis] || from[axis] > high[axis] {
                return false;
            }
            continue;
        }
        let (a, b) = (
            (low[axis] - from[axis]) / way[axis],
            (high[axis] - from[axis]) / way[axis],
        );
        near = near.max(a.min(b));
        far = far.min(a.max(b));
        if near > far {
            return false;
        }
    }
    true
}

/// What `part`, found in the way of you, fades along with, and what it is
/// part of that a tap could reach, if anything; or `None` if it is to stay
/// as it is, as part of a piece being put down or of whatever the edit menu
/// is open on (`menu`).
///
/// A piece of furniture (were any found in the way: none is, [`FURNITURE`]),
/// a door, a window, a town object or a bus fades
/// whole, and so do the door and each wall's window frames of one of the
/// town's houses (`build::OnWall`). A house, and the island, fade a part at a
/// time: the meshes the glTF loader made of one object in Blender, one for
/// each of its materials, and of the objects parented to it, like a door's
/// handles; or a wall the game made again (`build`).
fn fades_with(
    part: Entity,
    lineage: &Lineage,
    children: &Query<&Children>,
    parts: &Parts,
    on_walls: &Query<(Entity, &OnWall)>,
    menu: Option<Entity>,
) -> Option<(Vec<Entity>, Option<Entity>)> {
    let (parent, from_blender, ..) = lineage.get(part).ok()?;
    // The object in Blender it is a mesh of.
    let object = parent.filter(|_| from_blender).map(ChildOf::parent);
    let (mut whole, mut owner) = (None, None);
    let mut at = Some(part);
    while let Some(entity) = at {
        let Ok((parent, _, piece, town_object, editable, ghost, car)) = lineage.get(entity) else {
            break;
        };
        if ghost || (editable && menu == Some(entity)) {
            return None;
        }
        if editable && owner.is_none() {
            owner = Some(entity);
        }
        // A piece is the furthest up a part goes: a door is in its house, but
        // fades on its own.
        if piece.is_some() || town_object || car || on_walls.contains(entity) {
            if piece.is_none_or(|piece| piece.def.mount != Mount::House) {
                whole = Some(entity);
            }
            break;
        }
        at = parent.map(ChildOf::parent);
    }
    let fellows = match (whole, object) {
        (Some(whole), _) => children
            .iter_descendants(whole)
            .filter(|&fellow| parts.contains(fellow))
            .collect(),
        (None, Some(object)) => children
            .iter_descendants(object)
            .filter(|&fellow| parts.contains(fellow))
            .collect(),
        (None, None) => vec![part],
    };
    Some((fellows, owner))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A house's walls, floor and roof, 12 m square and 5 m to the top of its
    /// walls, as boxes, with you in the middle of it.
    const FLOOR: (Vec3, Vec3) = (Vec3::new(-6.0, 0.0, -6.0), Vec3::new(6.0, 0.1, 6.0));
    const FRONT: (Vec3, Vec3) = (Vec3::new(-6.0, 0.1, 5.5), Vec3::new(6.0, 5.1, 6.0));
    const BACK: (Vec3, Vec3) = (Vec3::new(-6.0, 0.1, -6.0), Vec3::new(6.0, 5.1, -5.5));
    const LEFT: (Vec3, Vec3) = (Vec3::new(-6.0, 0.1, -5.5), Vec3::new(-5.5, 5.1, 5.5));
    const ROOF: (Vec3, Vec3) = (Vec3::new(-6.2, 5.1, -6.2), Vec3::new(6.2, 5.6, 6.2));
    /// A bed in front of you, between you and the front wall: Hajun's double
    /// bed is 0.95 m high, and on a floor 0.1 m up.
    const BED: (Vec3, Vec3) = (Vec3::new(-1.5, 0.1, 1.0), Vec3::new(1.5, 1.05, 3.0));

    /// Whether the box from `low` to `high` hides any of you, standing at the
    /// origin and facing -z, from a camera at `eye`.
    fn hides(eye: Vec3, part: (Vec3, Vec3)) -> bool {
        hides_you(eye, &Transform::IDENTITY, part)
    }

    /// Whether the box from `low` to `high` hides any of `you` from a camera
    /// at `eye`: tried as a part is, against the box round it and then its
    /// triangles.
    fn hides_you(eye: Vec3, you: &Transform, (low, high): (Vec3, Vec3)) -> bool {
        let shape = Faces::of(&crate::camera_tests::boxes(&[(low, high)]));
        points_on(you)
            .into_iter()
            .any(|to| line_meets_box(eye, to, low, high) && shape.crosses(eye, to))
    }

    #[test]
    fn nothing_is_in_the_way_but_in_a_house_on_blend_in_s_venue() {
        use bevy::ecs::message::Messages;
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Hiding>();
        world.init_resource::<EditMenu>();
        world.init_resource::<Time>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<Messages<AssetEvent<Mesh>>>();
        // You at the origin, and the camera behind you with a wall between.
        let (low, high) = FRONT;
        let mesh = Mesh::from(Cuboid::from_corners(low, high)).translated_by((low + high) * 0.5);
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let me = world.spawn((Player, Transform::IDENTITY, Visibility::Visible, Venue::BlendIn)).id();
        world.spawn((ThirdPersonCamera, Transform::from_xyz(0.0, 2.0, 10.0)));
        let wall = world
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Aabb::from_min_max(low, high),
                GlobalTransform::IDENTITY,
                InheritedVisibility::VISIBLE,
            ))
            .id();
        let in_the_way = |world: &mut World| {
            world.run_system_once(find_what_hides_you).expect("it runs");
            world.resource::<Hiding>().0.contains_key(&wall)
        };
        // In the town, on a bus, at home, in the lobby or on a plot outside
        // its house, it hides you and stays as it is.
        assert!(!in_the_way(&mut world));
        // And standing in a house still being put down.
        let house = world.spawn((YouAreIn, Ghost, GlobalTransform::IDENTITY)).id();
        assert!(!in_the_way(&mut world));
        // In a house that is down, it fades; and out of it again, it does not.
        world.entity_mut(house).remove::<Ghost>();
        assert!(in_the_way(&mut world));
        // But not in a house in the town, the main lobby, for as long as
        // that is turned off (Hajun, 2026-11-25), nor in one of House
        // Builder's (2026-11-29); on Blend In's venue, the town's own map,
        // as before.
        world.entity_mut(me).insert(Venue::Town);
        assert_eq!(in_the_way(&mut world), IN_THE_TOWN);
        world.entity_mut(me).insert(Venue::Plot(0));
        assert_eq!(in_the_way(&mut world), IN_HOUSE_BUILDER);
        world.entity_mut(me).insert(Venue::BlendIn);
        assert!(in_the_way(&mut world));
        world.entity_mut(house).remove::<YouAreIn>();
        assert!(!in_the_way(&mut world));
    }

    #[test]
    fn furniture_in_the_way_stays_as_it_is_and_the_wall_behind_it_fades() {
        use bevy::ecs::message::Messages;
        use bevy::ecs::system::RunSystemOnce;
        use crate::build::PIECES;
        let mut world = World::new();
        world.init_resource::<Hiding>();
        world.init_resource::<EditMenu>();
        world.init_resource::<Time>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<Messages<AssetEvent<Mesh>>>();
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        // Something drawn, filling a box.
        let drawn = |world: &mut World, (low, high): (Vec3, Vec3)| {
            let mesh = Mesh::from(Cuboid::from_corners(low, high)).translated_by((low + high) * 0.5);
            let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
            world
                .spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material.clone()),
                    Aabb::from_min_max(low, high),
                    GlobalTransform::IDENTITY,
                    InheritedVisibility::VISIBLE,
                ))
                .id()
        };
        let of = |mount: Mount| PIECES.iter().find(|def| def.mount == mount).expect("the shop sells one");
        // You in the middle of a house that is down, the camera out through
        // its front wall and nearly level with you, and a bed between you
        // and that wall: both hide some of you.
        let eye = Vec3::new(0.0, 2.0, 10.0);
        assert!(hides(eye, FRONT) && hides(eye, BED));
        world.spawn((Player, Transform::IDENTITY, Visibility::Visible, Venue::BlendIn));
        world.spawn((ThirdPersonCamera, Transform::from_translation(eye)));
        let house = world.spawn((YouAreIn, Piece { def: of(Mount::House) }, GlobalTransform::IDENTITY)).id();
        let wall = drawn(&mut world, FRONT);
        world.entity_mut(wall).insert(ChildOf(house));
        let bed = world.spawn(Piece { def: of(Mount::Floor) }).id();
        let frame = drawn(&mut world, BED);
        world.entity_mut(frame).insert(ChildOf(bed));
        // A door is a piece of the shop's too, and no furniture.
        let door = world.spawn(Piece { def: of(Mount::Door) }).id();
        let leaf = world.spawn(ChildOf(door)).id();
        world.run_system_once(find_what_hides_you).expect("it runs");
        let hiding = &world.resource::<Hiding>().0;
        // The wall goes see-through. The bed stays, and hides your legs,
        // for as long as furniture does not fade.
        assert!(hiding.contains_key(&wall));
        assert_eq!(hiding.contains_key(&frame), FURNITURE);
        world
            .run_system_once(move |lineage: Lineage| {
                assert!(furniture(frame, &lineage) && furniture(bed, &lineage));
                for not in [wall, house, door, leaf] {
                    assert!(!furniture(not, &lineage));
                }
            })
            .unwrap();
    }

    #[test]
    fn from_outside_a_house_the_near_wall_and_the_roof_are_in_the_way() {
        // Zoomed out behind you, level and from high up: out through the
        // front wall, and up through the roof.
        let level = Vec3::new(0.0, 2.0, 10.0);
        let high = Vec3::new(0.0, 12.0, 6.0);
        assert!(hides(level, FRONT));
        assert!(!hides(level, ROOF));
        assert!(hides(high, ROOF));
        for eye in [level, high] {
            // Never what is behind you, beside you or under you.
            for (name, part) in [("back", BACK), ("left", LEFT), ("floor", FLOOR)] {
                assert!(!hides(eye, part), "{name} from {eye}");
            }
        }
        // A bed in front of you hides your legs from a camera nearly level
        // with you (and, being furniture, stays as it is: `FURNITURE`); from
        // high up it hides nothing.
        assert!(hides(level, BED));
        assert!(!hides(high, BED));
        // From in the room with you, only the bed, which you stand behind:
        // looking down past it, the camera cannot see your feet.
        let inside = Vec3::new(0.0, 2.5, 4.5);
        for part in [FLOOR, FRONT, BACK, LEFT, ROOF] {
            assert!(!hides(inside, part));
        }
        assert!(hides(inside, BED));
    }

    #[test]
    fn a_wall_that_hides_only_your_side_is_in_the_way() {
        // Between the camera and you, ending a little to the right of the
        // straight line from it to your middle: it hides the side of your
        // head, and nothing else of you (the lines to the widest of you,
        // 0.2 m out, pass it 0.14 m out; to your shoulder, 0.12, 0.084).
        let eye = Vec3::new(0.0, 2.0, 10.0);
        let wall = (Vec3::new(0.1, 0.0, 3.0), Vec3::new(5.0, 3.0, 3.3));
        let shape = Faces::of(&crate::camera_tests::boxes(&[wall]));
        for up in [0.2, 1.05, 1.4, 1.68] {
            assert!(!shape.crosses(eye, Vec3::Y * up), "your middle, {up} m up");
        }
        assert!(hides(eye, wall));
        // Turned round, facing the camera, you are as wide, and it still is.
        let turned = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI));
        assert!(hides_you(eye, &turned, wall));
        // A little further out, it hides none of you.
        let clear = (Vec3::new(0.16, 0.0, 3.0), Vec3::new(5.0, 3.0, 3.3));
        assert!(!hides(eye, clear));
    }

    #[test]
    fn a_wall_you_stand_against_is_in_the_way_only_from_its_far_side() {
        // On your right, as near as your body comes to it.
        let wall = (
            Vec3::new(crate::PLAYER_RADIUS, 0.0, -5.0),
            Vec3::new(crate::PLAYER_RADIUS + 0.5, 3.0, 5.0),
        );
        for eye in [Vec3::new(0.0, 2.0, 10.0), Vec3::new(-3.0, 5.0, 8.0), Vec3::new(0.0, 13.2, 0.0)] {
            assert!(!hides(eye, wall), "from {eye}");
        }
        assert!(hides(Vec3::new(4.0, 2.0, 9.0), wall));
        // And something under your hips beside your legs, as near as they
        // come to it.
        let low = (
            Vec3::new(crate::LEG_RADIUS, 0.0, -1.0),
            Vec3::new(1.0, crate::HIP_HEIGHT - 0.05, 1.0),
        );
        assert!(!hides(Vec3::new(0.0, 2.0, 10.0), low));
        assert!(!hides(Vec3::new(-3.0, 1.0, 8.0), low));
    }

    #[test]
    fn looking_straight_down_the_roof_is_in_the_way_and_the_floor_is_not() {
        let eye = Vec3::new(0.0, 13.2, 0.0);
        assert!(hides(eye, ROOF));
        assert!(!hides(eye, FLOOR));
        // Nor the floor you stand on from as low as the camera goes behind
        // you, looking up past you.
        assert!(!hides(Vec3::new(0.0, 0.58, 2.72), FLOOR));
    }

    #[test]
    fn standing_in_a_house_its_ceiling_is_what_is_over_your_head() {
        // On the floor of the house: its roof is, its floor and walls are not.
        let downstairs = Transform::from_xyz(0.0, FLOOR.1.y, 0.0);
        assert!(over_your_head(ROOF.0.y, &downstairs));
        for (name, part) in [("floor", FLOOR), ("front", FRONT), ("left", LEFT)] {
            assert!(!over_your_head(part.0.y, &downstairs), "{name}");
        }
        // With a floor upstairs 5 m up, as in Hajun's Two Floor House, and
        // its roof 5 m higher: downstairs both are, upstairs only the roof.
        let upper = (Vec3::new(-6.0, 4.9, -6.0), Vec3::new(4.0, 5.1, 6.0));
        let roof = ROOF.0.y + 5.0;
        assert!(over_your_head(upper.0.y, &downstairs));
        let upstairs = Transform::from_xyz(0.0, upper.1.y, 0.0);
        assert!(!over_your_head(upper.0.y, &upstairs));
        assert!(over_your_head(roof, &upstairs));
    }

    #[test]
    fn looking_down_at_a_slant_the_walls_on_the_camera_s_side_go_with_the_ceiling() {
        // In the middle of the house, the camera up over its front and
        // looking down into it at about 45°: the roof is in the way, and the
        // front wall, into which is -z, is on the camera's side; the back
        // wall and the side walls are not.
        let eye = Vec3::new(0.0, 10.0, 9.0);
        let look = Vec3::new(0.0, 1.0, 0.0) - eye;
        assert!(hides(eye, ROOF));
        assert!(on_the_camera_side(look, Vec3::NEG_Z), "the front wall");
        assert!(!on_the_camera_side(look, Vec3::Z), "the back wall");
        assert!(!on_the_camera_side(look, Vec3::X), "the left wall");
        assert!(!on_the_camera_side(look, Vec3::NEG_X), "the right wall");
        // Looking down across the front right corner, both walls there.
        let corner = Vec3::new(-6.0, -8.0, -6.0);
        assert!(on_the_camera_side(corner, Vec3::NEG_Z) && on_the_camera_side(corner, Vec3::NEG_X));
        assert!(!on_the_camera_side(corner, Vec3::Z) && !on_the_camera_side(corner, Vec3::X));
        // From straight overhead, or nearly, the ceiling alone.
        for steep in [90.0f32, 80.0, 76.0] {
            let look = Vec3::new(0.0, -steep.to_radians().sin(), -steep.to_radians().cos());
            assert!(!on_the_camera_side(look, Vec3::NEG_Z), "{steep}°");
        }
        assert!(on_the_camera_side(Vec3::new(0.0, -74f32.to_radians().sin(), -74f32.to_radians().cos()), Vec3::NEG_Z));
        // Looking level, or up, this is not what takes any wall: a wall in
        // the way is.
        assert!(!on_the_camera_side(Vec3::NEG_Z, Vec3::NEG_Z));
        assert!(!on_the_camera_side(Vec3::new(0.0, 0.3, -1.0), Vec3::NEG_Z));
    }

    #[test]
    fn every_point_on_you_is_inside_you_and_turns_with_you() {
        let feet = Vec3::new(3.0, 0.5, -2.0);
        let facing = Transform::from_translation(feet);
        let turned = facing.with_rotation(Quat::from_rotation_y(1.1));
        for you in [facing, turned] {
            let points = points_on(&you);
            assert_eq!(points.len(), RINGS.len() * (ROUND + 1) + 1);
            for point in points {
                let (up, out) = (point.y - feet.y, point.xz().distance(feet.xz()));
                // Over any edge your legs stand over, and under the top of
                // your head.
                assert!(up > crate::EDGE_RISE && up < 1.71, "{up} up");
                // Inside whatever you bump into things with at that height.
                let reach = if up < crate::HIP_HEIGHT {
                    crate::LEG_RADIUS
                } else {
                    assert!(up > crate::WAIST_HEIGHT, "{up} up, in your hips");
                    crate::PLAYER_RADIUS
                };
                assert!(out < reach, "{out} out, {up} up");
            }
        }
        // Across you, the way you face: your body is wide across and thin
        // front to back.
        let across = |you: &Transform| {
            points_on(you)
                .into_iter()
                .map(|point| (point - you.translation).dot(you.right().as_vec3()))
                .fold(0.0f32, f32::max)
        };
        assert!((across(&facing) - 0.2).abs() < 1e-5);
        assert!((across(&turned) - 0.2).abs() < 1e-5);
    }

    #[test]
    fn a_turned_part_is_tried_where_it_stands() {
        // The front wall, turned a quarter round to stand off to one side.
        let shape = Faces::of(&crate::camera_tests::boxes(&[FRONT]));
        let bounds = Aabb::from_min_max(FRONT.0, FRONT.1);
        let place = GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_y(
            std::f32::consts::FRAC_PI_2,
        )));
        let into = place.affine().inverse();
        let (low, high) = world_box(&bounds, &place);
        let tried = |eye: Vec3| {
            let to = Vec3::Y * 1.4;
            line_meets_box(eye, to, low, high)
                && shape.crosses(into.transform_point3(eye), into.transform_point3(to))
        };
        assert!(tried(Vec3::new(10.0, 2.0, 0.0)));
        assert!(!tried(Vec3::new(0.0, 2.0, 10.0)));
    }

    #[test]
    fn a_line_into_a_box_meets_it_and_one_short_of_it_does_not() {
        let (low, high) = (Vec3::splat(-1.0), Vec3::splat(1.0));
        assert!(line_meets_box(Vec3::new(5.0, 0.0, 0.0), Vec3::ZERO, low, high));
        assert!(line_meets_box(Vec3::new(5.0, 0.5, 0.5), Vec3::new(-5.0, 0.5, 0.5), low, high));
        assert!(!line_meets_box(Vec3::new(5.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0), low, high));
        assert!(!line_meets_box(Vec3::new(5.0, 2.0, 0.0), Vec3::new(-5.0, 2.0, 0.0), low, high));
        // Along an axis, in it and beside it.
        assert!(line_meets_box(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -5.0), low, high));
        assert!(!line_meets_box(Vec3::new(3.0, 0.0, 5.0), Vec3::new(3.0, 0.0, -5.0), low, high));
    }

    #[test]
    fn a_bus_fades_whole_and_less_than_anything_else() {
        use bevy::ecs::system::SystemState;
        let mut world = World::new();
        let car = world.spawn(Car { number: 0 }).id();
        let object = world.spawn(ChildOf(car)).id();
        let mesh = world.spawn(ChildOf(object)).id();
        let island = world.spawn_empty().id();
        let part = world.spawn(ChildOf(island)).id();
        let mut state: SystemState<Lineage> = SystemState::new(&mut world);
        let lineage = state.get(&world).expect("the lineage of everything");
        // Every part of it is part of the bus, which fades as one.
        for of_it in [car, object, mesh] {
            assert!(of_the_car(of_it, &lineage));
            assert_eq!(model_of(of_it, &lineage), car);
            assert!(!ground(of_it, 0.0, &lineage));
        }
        for not in [island, part] {
            assert!(!of_the_car(not, &lineage));
        }
        // See-through, but less than anything else in the way.
        assert!(SEEN < BUS_SEEN && BUS_SEEN < 1.0);
    }

    #[test]
    fn standing_still_what_is_in_the_way_is_looked_for_only_now_and_then() {
        let mut world = World::new();
        let [house, other, chair] = [(); 3].map(|_| world.spawn_empty().id());
        let then = Looked {
            house,
            you: Transform::from_xyz(1.0, 0.4, 2.0),
            eye: Transform::from_xyz(1.0, 3.0, 8.0),
            target: None,
            at: 10.0,
        };
        // The frame after, and for a fifth of a second, with nothing
        // moved: as it was found.
        assert!(then.still_good(&Looked { at: 10.008, ..then }));
        assert!(then.still_good(&Looked { at: 10.19, ..then }));
        // Then looked for again, for what may have moved by itself.
        assert!(!then.still_good(&Looked { at: 10.21, ..then }));
        // And at once as you take a step or turn, as the camera moves or
        // turns, in another house, or with the menu open on something.
        let moved = [
            Looked { you: Transform::from_xyz(1.01, 0.4, 2.0), ..then },
            Looked { you: then.you.with_rotation(Quat::from_rotation_y(0.01)), ..then },
            Looked { eye: Transform::from_xyz(1.0, 3.0, 8.01), ..then },
            Looked { eye: then.eye.with_rotation(Quat::from_rotation_x(-0.01)), ..then },
            Looked { house: other, ..then },
            Looked { target: Some(chair), ..then },
        ];
        for now in moved {
            assert!(!then.still_good(&Looked { at: 10.008, ..now }));
        }
        // A clock set back, as the game's is not: looked for again.
        assert!(!then.still_good(&Looked { at: 9.0, ..then }));
    }

    #[test]
    fn no_part_of_a_body_is_in_the_way_of_you() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        // You, with an eye hung on a bone of your head; and a chair, with
        // its seat.
        let you = world.spawn(crate::lobby::Seat(0)).id();
        let bone = world.spawn(ChildOf(you)).id();
        let eye = world.spawn(ChildOf(bone)).id();
        let chair = world.spawn_empty().id();
        let seat = world.spawn(ChildOf(chair)).id();
        world
            .run_system_once(move |lineage: Lineage, bodies: Query<(), With<crate::lobby::Seat>>| {
                assert!(of_a_body(eye, &lineage, &bodies));
                assert!(of_a_body(you, &lineage, &bodies));
                assert!(!of_a_body(seat, &lineage, &bodies));
                assert!(!of_a_body(chair, &lineage, &bodies));
            })
            .unwrap();
    }

    #[test]
    fn what_was_in_the_way_for_one_frame_is_itself_again_the_frame_after() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Hiding>();
        world.init_resource::<Assets<StandardMaterial>>();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(8));
        world.insert_resource(time);
        let own = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        // A sofa, which a tap can reach, and a part of it.
        let sofa = world.spawn_empty().id();
        let part = world.spawn(MeshMaterial3d(own.clone())).id();
        let drawn = |world: &World| world.get::<MeshMaterial3d<StandardMaterial>>(part).unwrap().0.clone();
        // In the way: drawn with a copy of its own material from here, and
        // the sofa out of a tap's reach.
        world.resource_mut::<Hiding>().0.insert(part, (Some(sofa), SEEN));
        world.run_system_once(fade_what_hides_you).unwrap();
        assert!(world.get::<SeeThrough>(part).is_some());
        assert_ne!(drawn(&world), own);
        assert!(world.get::<InTheWay>(sofa).is_some());
        // The very next frame it is in the way no more, having not begun to
        // fade: its own material again, at once, and the sofa in reach.
        world.resource_mut::<Hiding>().0.clear();
        world.run_system_once(fade_what_hides_you).unwrap();
        assert!(world.get::<SeeThrough>(part).is_none(), "left see-through for good");
        assert_eq!(drawn(&world), own);
        assert!(world.get::<InTheWay>(sofa).is_none(), "left out of a tap's reach for good");
        // In the way for longer, it fades, and comes back as it did: a step
        // at a time, and then its own material and in reach.
        world.resource_mut::<Hiding>().0.insert(part, (Some(sofa), SEEN));
        for _ in 0..4 {
            world.run_system_once(fade_what_hides_you).unwrap();
        }
        let faded = world.get::<SeeThrough>(part).unwrap().shown;
        assert!(faded < 1.0, "{faded}");
        world.resource_mut::<Hiding>().0.clear();
        world.run_system_once(fade_what_hides_you).unwrap();
        assert!(world.get::<SeeThrough>(part).is_some() && world.get::<InTheWay>(sofa).is_some());
        for _ in 0..60 {
            world.run_system_once(fade_what_hides_you).unwrap();
        }
        assert!(world.get::<SeeThrough>(part).is_none());
        assert_eq!(drawn(&world), own);
        assert!(world.get::<InTheWay>(sofa).is_none());
    }

    #[test]
    fn see_through_is_alpha_to_coverage_and_starts_solid() {
        let solid = StandardMaterial {
            base_color: Color::srgb(0.8, 0.6, 0.4),
            double_sided: true,
            cull_mode: None,
            ..default()
        };
        assert!(drawn_solid(&solid));
        assert_eq!(own_alpha(&solid), Some(1.0));
        let look = see_through(solid.clone(), 1.0);
        assert!(!drawn_solid(&look));
        assert_eq!(look.alpha_mode, AlphaMode::AlphaToCoverage);
        assert_eq!(look.base_color.alpha(), 1.0);
        assert_eq!(look.cull_mode, Some(Face::Back));
        assert_eq!(look.base_color.with_alpha(1.0), solid.base_color);
        // Glass is never in the way, but fades with the window it is in,
        // from as see-through as it is, and stays blended.
        let glass = StandardMaterial {
            base_color: Color::srgba(0.8, 0.9, 1.0, 0.2),
            alpha_mode: AlphaMode::Blend,
            ..default()
        };
        assert!(!drawn_solid(&glass));
        assert_eq!(own_alpha(&glass), Some(0.2));
        let pane = see_through(glass, 0.2);
        assert_eq!(pane.alpha_mode, AlphaMode::Blend);
        assert_eq!(pane.base_color.alpha(), 0.2);
        // Something with a texture would go all or nothing under alpha to
        // coverage, and is blended.
        let textured = StandardMaterial {
            base_color_texture: Some(Handle::default()),
            ..default()
        };
        assert_eq!(see_through(textured, 1.0).alpha_mode, AlphaMode::Blend);
        // And what is added to what is behind it does not fade at all.
        let glow = StandardMaterial {
            alpha_mode: AlphaMode::Add,
            ..default()
        };
        assert_eq!(own_alpha(&glow), None);
    }
}
