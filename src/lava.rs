//! A map's lava, drawn as lava (since 2026-12-15; Hajun, of his volcano,
//! `pvptownmap3.glb`: "the lava just looks like a solid rock that just
//! happens to be reddish, rather than actual melting hot lava visual. try
//! to adjust either the blend file's lava material or some code graphic to
//! make it look like actual lava with minimal animation if possible as well
//! as glow/illumination that makes that region bright"). In code, his model
//! left as he made it: a part whose material is called `lava`
//! (`island::LAVA_MATERIAL`) is drawn with a shader of its own
//! ([`Molten`], `lava.wgsl`) instead of the dark red it has in Blender, its
//! glow lies on the land by it, and by night lights hang over it.
//!
//! **What it looks like** (mine, all of it, he having said what it should
//! read as and not how): a dark crust broken into plates some two and a
//! half metres across, the molten rock in the cracks between them, a deep
//! red at a crack's edge and a yellow glow down its middle; in broad
//! patches that drift across the lava the cracks open until the plates are
//! islands in it. The plates wander a little, each its own way, and each
//! plate's cracks glow to a slow beat of their own: the "minimal
//! animation", by the frame's time alone, nothing sent to the GPU from one
//! frame to the next. It is unlit and as bright by night as by day, lava
//! being its own light, where the fountain's water is dimmed at night; and
//! solid, drawn with the solid things, the phase every phone has always
//! drawn.
//!
//! **The light it gives** is two things, and why two: Hajun's basalt is
//! all but black (2% of the light that falls on it comes back) and glossy.
//! No light worth having shows on it, and one strong enough to would draw
//! everything else by the lava white.
//!
//! *Its glow on the land* ([`SPILL`], [`Survey::spill`]): a sheet laid
//! just off the land's own faces by the open lava and added to them,
//! built once as the map loads out of the map's own triangles. The tops of
//! the land are orange at the lava's edge, fading out [`SPILL_REACH`] in
//! from it; the walls that stand in the lava are bright at their foot,
//! fading up. Unlit, and the same by night as by day: by day a warm edge
//! to the rock and a lit pit, at night the brightest thing there is but
//! the lava itself.
//!
//! *Lights over it* ([`LIGHTS`], [`Survey::spots`]): point lights over the
//! open lava, where no land is over it, so placed that every stretch of
//! its shore has one near, [`MOST`] at the most, each [`LIFT`] over the
//! land round the lava rather than down on it, where it would light the
//! walls of the pit and nothing that is seen from overhead. They are for
//! what is not basalt: whoever stands by the lava, a pad, a stall, a
//! bridge over it. They are lit from dusk to dawn, as the street lamps are
//! (`lamps::by_night`): by day, beside the sun, a picture with them was
//! the picture without, and lit they would have had the camera sort
//! lights into its few thousand cells all day, which it is spared while
//! no lamp is lit (`lamps::cells`). Among the nearest `lamps::MOST_LIT` to
//! the camera as every lamp is; they cast no shadows.
//!
//! Nothing here knows the volcano: any map with a part called `lava` gets
//! all three, wherever its lava is.

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::color::ColorToComponents;
use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, PrimitiveTopology, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::{Shader, ShaderRef};
use bevy::world_serialization::WorldInstanceReady;

use crate::island::{self, LAVA_MATERIAL, Venue, WATER_MATERIAL};
use crate::{lamps, sky};

/// Whether lava is drawn by its own shader. Off, it is drawn as the model
/// has it, the dark red of Hajun's material, as it was until 2026-12-15.
pub(crate) const MOLTEN: bool = true;
/// Whether lights hang over lava by night.
pub(crate) const LIGHTS: bool = true;
/// Whether the land by lava is drawn lit by it ([`Survey::spill`]).
pub(crate) const SPILL: bool = true;

/// The crust.
const CRUST: Color = Color::srgb(0.115, 0.07, 0.065);
/// The molten rock at a crack's edge, where it is coolest, and how many
/// times its colour it is drawn; and down the middle of a crack, where it
/// is hottest. Unlit things are tonemapped as everything is
/// (`RENDERING.md`): a colour drawn at once its own comes out greyer than
/// it is, and the glow is what has to read as light.
const EMBER: (Color, f32) = (Color::srgb(0.93, 0.2, 0.04), 1.5);
const GLOW: (Color, f32) = (Color::srgb(1.0, 0.66, 0.2), 4.2);
/// How far across a plate of the crust is, in metres.
const PLATE: f32 = 2.6;
/// How wide the cracks are where the lava is coolest, as a share of a
/// plate, and where it is hottest, where the plates are islands in it.
const CRACK: (f32, f32) = (0.085, 0.62);
/// How far a crack wavers from straight, in metres.
const WAVER: f32 = 0.22;
/// How fast the plates wander, how fast the heat drifts across the lava and
/// how fast a plate's cracks beat, each in turns of its own a second or so
/// (`lava.wgsl`); and how much of a crack's glow its beat takes at its
/// lowest.
const WANDER: f32 = 0.11;
const DRIFT: f32 = 0.16;
const BEAT: f32 = 1.1;
const BEAT_TAKES: f32 = 0.28;

/// How much light each of the lava's lights gives, in lumens, and how far
/// it reaches, in metres: half a street lamp's, and under half as far
/// (`lamps::LAMP_LUMENS`, `LAMP_RANGE`). Right under one, what stands by
/// the lava is lit six times as brightly as by the moon; at [`REACH`]
/// across the ground, by that one alone, a seventh as brightly.
const LUMENS: f32 = 2_500_000.0;
const RANGE: f32 = 15.0;
/// Their colour; and how far across each is taken to be, as its radius in
/// metres, for its shine on the glossy rock: a wide soft sheen, no bright
/// dot.
const COLOR: Color = Color::srgb(1.0, 0.42, 0.12);
const BALL: f32 = 6.0;
/// How far over the land round the lava a light hangs, in metres: high
/// enough that nothing right under it is drawn white.
const LIFT: f32 = 5.0;
/// How far across the ground a light is counted on to light the land by
/// the lava, in metres: every stretch of that land has a light this near,
/// with as few lights as that takes; no more of them than [`MOST`] (with
/// Bridge Wars' four anchors, well under `lamps::MOST_LIT`), and none hung
/// for fewer than [`FEW`] metres of shore not yet lit.
const REACH: f32 = 11.0;
const MOST: usize = 12;
const FEW: usize = 5;
/// A place that lights this much of what the best place would, as a share,
/// is as good as it, and the more open of them is taken.
const NEARLY: f32 = 0.75;
/// How finely the lava is looked over for where its lights go, in metres;
/// and how far from any land, and from the lava's own edge, a light has to
/// be.
const LOOKED: f32 = 1.0;
const CLEAR: f32 = 0.9;
/// What of a part that is lava is its top: within this of its highest, in
/// metres.
const LEVEL: f32 = 0.5;
/// What stands higher than this over the lava's top, in metres, is
/// nothing to do with it: Bridge Wars' waiting room is 200 m over the
/// middle of its map, and its floor is no land the lava is under.
const OVERHEAD: f32 = 20.0;

/// The glow lava throws on the land by it ([`Survey::spill`]): its colour,
/// as so many times itself (what is unlit is drawn brighter than its colour,
/// `RENDERING.md`), added to the land it lies on.
const SPILL_GLOW: (Color, f32) = (Color::srgb(1.0, 0.45, 0.1), 1.6);
/// How far in from the lava's edge it reaches over the tops of the land,
/// in metres, and how much of it there is at the edge, as a share.
const SPILL_REACH: f32 = 6.0;
const SPILL_TOPS: f32 = 0.15;
/// The walls that stand in the lava are lit from their foot up: all of
/// the glow at the lava, none this much over the land round it, in
/// metres; and those walls alone that have open lava this near them
/// across the ground, in metres, in full within the first of the two.
const SPILL_OVER: f32 = 1.0;
const SPILL_WALLS: (f32, f32) = (1.0, 2.5);
/// And how much of the glow there is at a wall's foot, as a share.
const SPILL_FOOT: f32 = 0.85;
/// A face of the land that looks this much up is a top, and one that
/// looks this much down is an underside, which nothing is drawn on.
const FLAT: f32 = 0.7;
/// No edge of the glow's sheet is longer than this, in metres, so that it
/// fades as smoothly as that; and how far off the land it is drawn, in
/// metres.
const SPILL_CUT: f32 = 1.25;
const SPILL_OFF: f32 = 0.04;

/// The lava's shader, `lava.wgsl`, built into the game rather than loaded
/// from `assets/`.
const SHADER: Handle<Shader> = uuid_handle!("9b1d6c2e-73a4-4f0e-8d55-2c6e9f1a7b34");

/// The one material every map's lava is drawn with, and the one its glow
/// on the land is.
#[derive(Resource)]
struct Lava {
    molten: Handle<Molten>,
    spill: Handle<StandardMaterial>,
}

pub(crate) fn plugin(app: &mut App) {
    app.world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(SHADER.id(), Shader::from_wgsl(include_str!("lava.wgsl"), "donggeurami_town/lava.wgsl"))
        .expect("the lava's shader has a handle of its own");
    app.add_plugins(MaterialPlugin::<Molten>::default());
    let molten = app.world_mut().resource_mut::<Assets<Molten>>().add(Molten::new());
    // The glow on the land: added to what it lies on, never lit, never
    // hazed, the same by night as by day.
    let glow = SPILL_GLOW.0.to_linear().to_vec3() * SPILL_GLOW.1;
    let spill = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
        base_color: Color::linear_rgb(glow.x, glow.y, glow.z),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        fog_enabled: false,
        ..default()
    });
    app.insert_resource(Lava { molten, spill }).add_observer(find_lava);
}

/// Lava (`lava.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(crate) struct Molten {
    #[uniform(0)]
    look: Look,
}

/// What [`Molten`] hands its shader.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
struct Look {
    /// The crust, linear.
    crust: Vec4,
    /// The molten rock where it is coolest and where it is hottest, linear,
    /// each as many times its colour as it is drawn bright.
    ember: Vec4,
    glow: Vec4,
    /// How far across a plate is, in metres; how wide the cracks are where
    /// the lava is coolest and where it is hottest, as shares of a plate;
    /// and how far a crack wavers, in metres.
    shape: Vec4,
    /// How fast the plates wander, the heat drifts and a plate's cracks
    /// beat; and how much of their glow the beat takes.
    pace: Vec4,
}

impl Molten {
    fn new() -> Self {
        let bright = |(color, gain): (Color, f32)| (color.to_linear().to_vec3() * gain).extend(1.0);
        Self {
            look: Look {
                crust: bright((CRUST, 1.0)),
                ember: bright(EMBER),
                glow: bright(GLOW),
                shape: Vec4::new(PLATE, CRACK.0, CRACK.1, WAVER),
                pace: Vec4::new(WANDER, DRIFT, BEAT, BEAT_TAKES),
            },
        }
    }
}

impl Material for Molten {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(SHADER)
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Whichever way the sheet was made to face.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Finds the lava of a map once it has spawned, draws it as lava, hangs
/// its lights over it and lays its glow on the land by it.
#[allow(clippy::too_many_arguments)]
fn find_lava(
    ready: On<WorldInstanceReady>,
    venues: Query<&Venue>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, Option<&GltfMaterialName>, Has<SkinnedMesh>)>,
    placement: TransformHelper,
    mut meshes: ResMut<Assets<Mesh>>,
    lava: Res<Lava>,
    mut commands: Commands,
) {
    let Ok(&venue) = venues.get(ready.entity) else {
        return;
    };
    let called = |entity: Entity, wanted: &str| {
        parts
            .get(entity)
            .is_ok_and(|(_, material, _)| material.is_some_and(|name| island::is_material(&name.0, wanted)))
    };
    let molten: Vec<Entity> = children.iter_descendants(ready.entity).filter(|&entity| called(entity, LAVA_MATERIAL)).collect();
    let Some(&first) = molten.first() else {
        return;
    };
    if MOLTEN {
        for &part in &molten {
            commands
                .entity(part)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert((MeshMaterial3d(lava.molten.clone()), NotShadowCaster));
        }
    }
    if !LIGHTS && !SPILL {
        return;
    }
    // The lava's own triangles and the land's, in the world, where a metre
    // is a metre.
    let (mut sheet, mut land) = (Vec::new(), Vec::new());
    for entity in children.iter_descendants(ready.entity) {
        let Ok((part, _, skinned)) = parts.get(entity) else {
            continue;
        };
        if skinned || called(entity, WATER_MATERIAL) {
            continue;
        }
        let (Some(mesh), Ok(place)) = (meshes.get(&part.0), placement.compute_global_transform(entity)) else {
            continue;
        };
        island::add_mesh(if molten.contains(&entity) { &mut sheet } else { &mut land }, mesh, &place);
    }
    let Some(survey) = Survey::of(&sheet, &land) else {
        return;
    };
    if LIGHTS && let Ok(place) = placement.compute_global_transform(first) {
        // Lit from the lava's own space, which the lights go with.
        let into = place.affine().inverse();
        for at in survey.spots() {
            commands.spawn((
                ChildOf(first),
                lamps::by_night(LUMENS, RANGE, BALL, COLOR),
                Transform::from_translation(into.transform_point3(at)),
            ));
        }
    }
    // Its glow is scenery of the map's, and no child of the model: what
    // is under the model is read for the map's shape (`island`).
    if SPILL && let Some(glow) = survey.spill(&land) {
        commands.spawn((
            venue,
            island::Scenery,
            Mesh3d(meshes.add(glow)),
            MeshMaterial3d(lava.spill.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            NotShadowCaster,
            sky::DrawnFirst,
        ));
    }
}

/// How high `triangle` is over `at`, across the ground, if it is over it at
/// all.
fn over(triangle: &[Vec3; 3], at: Vec2) -> Option<f32> {
    let [a, b, c] = triangle.map(|corner| corner.xz());
    let (ab, ac, ap) = (b - a, c - a, at - a);
    let area = ab.perp_dot(ac);
    if area.abs() < 1e-6 {
        return None;
    }
    let (u, v) = (ap.perp_dot(ac) / area, ab.perp_dot(ap) / area);
    (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001).then(|| triangle[0].y + u * (triangle[1].y - triangle[0].y) + v * (triangle[2].y - triangle[0].y))
}

/// A lava looked over from above, for where its lights go and what land
/// it lights: point by point, [`LOOKED`] apart, whether there is open
/// lava there, with no land over it.
struct Survey {
    /// Its top; and the middling height of the land that stands over it,
    /// which a stall's roof or a rock does not move.
    top: f32,
    rim: f32,
    /// The first point looked at, and how many there are across and down:
    /// the lava and what is round it for as far as its glow reaches.
    low: Vec2,
    columns: usize,
    rows: usize,
    /// Whether each is open lava, and how far from each the nearest open
    /// lava is, in metres, as far as it is of any matter ([`Survey::FAR`]).
    open: Vec<bool>,
    far: Vec<f32>,
}

impl Survey {
    /// As far as any distance in it is told, in metres.
    const FAR: f32 = SPILL_REACH + 2.0 * LOOKED;

    /// Of the lava whose triangles are `sheet`, on a map whose every
    /// other triangle is in `land`; nothing where there is no lava, or
    /// none of it open.
    fn of(sheet: &[[Vec3; 3]], land: &[[Vec3; 3]]) -> Option<Self> {
        let top = sheet.iter().flatten().map(|corner| corner.y).reduce(f32::max)?;
        // Its top alone: Hajun's lava is a solid, 35 m deep, wider at its
        // foot than at its top, and its sides are no lava to hang a light
        // over.
        let sheet: Vec<[Vec3; 3]> = sheet.iter().filter(|triangle| triangle.iter().all(|corner| corner.y > top - LEVEL)).copied().collect();
        let (low, high) = sheet
            .iter()
            .flatten()
            .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(low, high), corner| (low.min(corner.xz()), high.max(corner.xz())));
        // (Looked at from as far outside it as its glow reaches, so that
        // its own edge is an edge all round.)
        let (low, high) = (low - Vec2::splat(Self::FAR), high + Vec2::splat(Self::FAR));
        // The land's faces that look up or down, over the lava.
        let level = |triangle: &[Vec3; 3]| {
            let normal = (triangle[1] - triangle[0]).cross(triangle[2] - triangle[0]);
            normal.y.abs() > 0.5 * normal.length()
        };
        let roof: Vec<([Vec3; 3], Vec2, Vec2)> = land
            .iter()
            .filter(|triangle| triangle.iter().any(|corner| corner.y > top) && triangle.iter().all(|corner| corner.y < top + OVERHEAD) && level(triangle))
            .map(|triangle| {
                let (least, most) = triangle
                    .iter()
                    .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(least, most), corner| (least.min(corner.xz()), most.max(corner.xz())));
                (*triangle, least, most)
            })
            .filter(|(_, least, most)| least.cmple(high).all() && most.cmpge(low).all())
            .collect();
        let across = ((high - low) / LOOKED).ceil();
        let (columns, rows) = (across.x as usize + 1, across.y as usize + 1);
        let mut open = vec![false; columns * rows];
        let mut tops = Vec::new();
        for row in 0..rows {
            for column in 0..columns {
                let at = low + Vec2::new(column as f32, row as f32) * LOOKED;
                if !sheet.iter().any(|triangle| over(triangle, at).is_some()) {
                    // Past the lava's own edge.
                    continue;
                }
                let cover = roof
                    .iter()
                    .filter(|(_, least, most)| at.cmpge(*least).all() && at.cmple(*most).all())
                    .filter_map(|(triangle, ..)| over(triangle, at))
                    .filter(|height| *height > top)
                    .reduce(f32::max);
                match cover {
                    Some(height) => tops.push(height),
                    None => open[row * columns + column] = true,
                }
            }
        }
        if !open.contains(&true) {
            return None;
        }
        tops.sort_by(f32::total_cmp);
        let rim = tops.get(tops.len() / 2).copied().unwrap_or(top);
        let mut survey = Self { top, rim, low, columns, rows, open, far: Vec::new() };
        survey.far = (0..columns * rows).map(|index| survey.nearest(index, true, Self::FAR)).collect();
        Some(survey)
    }

    /// Where the point `index` is.
    fn at(&self, index: usize) -> Vec2 {
        self.low + Vec2::new((index % self.columns) as f32, (index / self.columns) as f32) * LOOKED
    }

    /// How far from the point `index` the nearest point is that is open
    /// lava (`open`) or is not, in metres; `most` where none is that near.
    fn nearest(&self, index: usize, open: bool, most: f32) -> f32 {
        let (column, row) = ((index % self.columns) as i64, (index / self.columns) as i64);
        let reach = (most / LOOKED).ceil() as i64;
        let mut least = most * most;
        for down in -reach..=reach {
            for along in -reach..=reach {
                let (other, line) = (column + along, row + down);
                // (What is off the grid is no lava.)
                let inside = other >= 0 && line >= 0 && (other as usize) < self.columns && (line as usize) < self.rows;
                if (inside && self.open[line as usize * self.columns + other as usize]) == open {
                    least = least.min(((along * along + down * down) as f32) * LOOKED * LOOKED);
                }
            }
        }
        least.sqrt()
    }

    /// How far `at` is from the nearest open lava across the ground, in
    /// metres, between the points looked at; [`Survey::FAR`] where it is
    /// further than that, or off what was looked at.
    fn far_at(&self, at: Vec2) -> f32 {
        let within = (at - self.low) / LOOKED;
        if within.x < 0.0 || within.y < 0.0 || within.x >= (self.columns - 1) as f32 || within.y >= (self.rows - 1) as f32 {
            return Self::FAR;
        }
        let (column, row) = (within.x as usize, within.y as usize);
        let (along, down) = (within.x - column as f32, within.y - row as f32);
        let far = |column: usize, row: usize| self.far[row * self.columns + column];
        let upper = far(column, row) + (far(column + 1, row) - far(column, row)) * along;
        let lower = far(column, row + 1) + (far(column + 1, row + 1) - far(column, row + 1)) * along;
        upper + (lower - upper) * down
    }

    /// Where the lava's lights go. Each hangs over open lava, [`CLEAR`]
    /// from any land, and they are so placed that every stretch of the
    /// lava's shore (the land that stands over its edge, and its own edge
    /// where nothing does) has one within [`REACH`] across the ground,
    /// with about as few as that takes: a place that lights the most
    /// shore not yet lit first, or nearly the most ([`NEARLY`]), and of
    /// those the most open, so that a light hangs over the middle of a
    /// channel and lights both its banks, and over the middle of the lava
    /// between an island in it and the land round it. Each [`LIFT`] over
    /// the land that stands over the lava, the middling height of it.
    fn spots(&self) -> Vec<Vec3> {
        let points = self.columns * self.rows;
        // Its shore: whatever is not open lava, with open lava right by it.
        let shore: Vec<Vec2> = (0..points)
            .filter(|&index| !self.open[index] && self.nearest(index, true, 1.5 * LOOKED) < 1.5 * LOOKED)
            .map(|index| self.at(index))
            .collect();
        // Where a light may hang, each with how much room it has; of a
        // sliver with room nowhere, its most open place.
        let mut places: Vec<(f32, Vec2)> = (0..points)
            .filter(|&index| self.open[index])
            .map(|index| (self.nearest(index, false, Self::FAR), self.at(index)))
            .collect();
        let roomiest = places.iter().map(|(room, _)| *room).fold(0.0, f32::max);
        let clear = CLEAR.min(roomiest);
        places.retain(|(room, _)| *room >= clear);
        let reach = REACH * REACH;
        let mut lit = vec![false; shore.len()];
        let mut spots: Vec<Vec2> = Vec::new();
        while spots.len() < MOST {
            // How much shore not yet lit each place would light; and of
            // the places that light nearly as much as the best of them
            // does, the most open. (The same way every time: of places
            // as open, the one first by where it is.)
            let gains: Vec<usize> = places
                .iter()
                .map(|&(_, at)| shore.iter().zip(&lit).filter(|(edge, lit)| !**lit && edge.distance_squared(at) <= reach).count())
                .collect();
            let gain = gains.iter().copied().max().unwrap_or(0);
            if gain == 0 || (!spots.is_empty() && gain < FEW) {
                break;
            }
            let nearly = (gain as f32 * NEARLY).ceil() as usize;
            let Some(&(_, at)) = places
                .iter()
                .zip(&gains)
                .filter(|(_, gain)| **gain >= nearly)
                .map(|(place, _)| place)
                .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.x.total_cmp(&a.1.x)).then(b.1.y.total_cmp(&a.1.y)))
            else {
                break;
            };
            spots.push(at);
            for (edge, lit) in shore.iter().zip(&mut lit) {
                *lit |= edge.distance_squared(at) <= reach;
            }
        }
        spots.into_iter().map(|at| Vec3::new(at.x, self.rim + LIFT, at.y)).collect()
    }

    /// How much of the shore has one of `lights` within [`REACH`] of it
    /// across the ground, as a share: what [`Survey::spots`] goes by, for
    /// a test to hold it to.
    #[cfg(test)]
    fn shore_lit(&self, lights: &[Vec3]) -> f32 {
        let shore: Vec<Vec2> = (0..self.columns * self.rows)
            .filter(|&index| !self.open[index] && self.nearest(index, true, 1.5 * LOOKED) < 1.5 * LOOKED)
            .map(|index| self.at(index))
            .collect();
        let lit = shore.iter().filter(|edge| lights.iter().any(|light| light.xz().distance(**edge) <= REACH + 1e-3)).count();
        lit as f32 / shore.len().max(1) as f32
    }

    /// How much of the lava's glow lies on the land at `at`, on a face of
    /// it whose normal looks `up` this much (1 a floor, 0 a wall), as a
    /// share. On a top: [`SPILL_TOPS`] at the lava's edge, fading to
    /// nothing [`SPILL_REACH`] in from it. On a wall that stands in the
    /// lava or right by it ([`SPILL_WALLS`]): all of it at the lava's
    /// top, fading up to nothing [`SPILL_OVER`] over the land.
    fn glow(&self, at: Vec3, up: f32) -> f32 {
        let far = self.far_at(at.xz());
        if up > FLAT {
            let fade = (1.0 - (far - 0.5 * LOOKED).max(0.0) / SPILL_REACH).max(0.0);
            SPILL_TOPS * fade * fade
        } else {
            let near = ((SPILL_WALLS.1 - far) / (SPILL_WALLS.1 - SPILL_WALLS.0)).clamp(0.0, 1.0);
            let foot = (1.0 - (at.y - self.top).max(0.0) / (self.rim + SPILL_OVER - self.top)).max(0.0);
            SPILL_FOOT * near * foot * foot.sqrt()
        }
    }

    /// The glow the lava throws on the land by it, as a sheet to draw
    /// just off that land and add to it: every face of `land` that is not
    /// an underside, cut small ([`SPILL_CUT`]), each corner as see-through
    /// as the glow is faint there ([`Survey::glow`]); nothing where none
    /// of the land is lit.
    ///
    /// Why a sheet and not the lights alone: Hajun's basalt is all but
    /// black (2% of the light on it comes back) and glossy, and a light
    /// strong enough to show on it would draw everything else by the lava
    /// white.
    fn spill(&self, land: &[[Vec3; 3]]) -> Option<Mesh> {
        let high = self.low + Vec2::new((self.columns - 1) as f32, (self.rows - 1) as f32) * LOOKED;
        let (mut positions, mut normals, mut colours): (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>) = (Vec::new(), Vec::new(), Vec::new());
        for triangle in land {
            let [a, b, c] = *triangle;
            let normal = (b - a).cross(c - a);
            let length = normal.length();
            if length < 1e-6 {
                continue;
            }
            let normal = normal / length;
            let (least, most) = triangle.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(least, most), corner| (least.min(*corner), most.max(*corner)));
            if normal.y < -FLAT
                || most.y < self.top - LEVEL
                || least.y > self.top + OVERHEAD
                || !(least.xz().cmple(high).all() && most.xz().cmpge(self.low).all())
            {
                continue;
            }
            let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
            let pieces = (longest / SPILL_CUT).ceil().clamp(1.0, 64.0) as usize;
            // The corners of its pieces, row by row, and the glow at each.
            let corner = |along: usize, down: usize| a + (b - a) * (along as f32 / pieces as f32) + (c - a) * (down as f32 / pieces as f32);
            let glows: Vec<Vec<f32>> = (0..=pieces)
                .map(|down| (0..=pieces - down).map(|along| self.glow(corner(along, down), normal.y)).collect())
                .collect();
            let mut piece = |corners: [(usize, usize); 3]| {
                let glow = corners.map(|(along, down)| glows[down][along]);
                let at = corners.map(|(along, down)| corner(along, down));
                if glow.iter().all(|glow| *glow < 0.004) || at.iter().all(|at| at.y < self.top - LEVEL) {
                    return;
                }
                for (at, glow) in at.iter().zip(glow) {
                    positions.push((*at + normal * SPILL_OFF).to_array());
                    normals.push(normal.to_array());
                    colours.push([1.0, 1.0, 1.0, glow.min(1.0)]);
                }
            };
            for down in 0..pieces {
                for along in 0..pieces - down {
                    piece([(along, down), (along + 1, down), (along, down + 1)]);
                    if along + down + 1 < pieces {
                        piece([(along + 1, down), (along + 1, down + 1), (along, down + 1)]);
                    }
                }
            }
        }
        // (A mesh with no corners is never made: `RENDERING.md`.)
        (!positions.is_empty()).then(|| {
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        })
    }
}

#[cfg(test)]
mod tests {
    use roundtown_net::ArenaMap;

    use super::*;

    /// The volcano's lava and its land, as the game stands them.
    fn volcano() -> (Vec<[Vec3; 3]>, Vec<[Vec3; 3]>) {
        let parts = island::glb::read_venue(Venue::Arena(ArenaMap::Volcano));
        let called = |part: &island::glb::Part, wanted: &str| part.material.as_deref().is_some_and(|name| island::is_material(name, wanted));
        let of = |molten: bool| -> Vec<[Vec3; 3]> {
            parts
                .iter()
                .filter(|part| !part.skinned && !called(part, WATER_MATERIAL) && called(part, LAVA_MATERIAL) == molten)
                .flat_map(|part| part.triangles.iter().copied())
                .collect()
        };
        (of(true), of(false))
    }

    #[test]
    fn the_volcano_s_lights_hang_over_open_lava_and_light_all_its_shore() {
        let (sheet, land) = volcano();
        assert!(!sheet.is_empty(), "the volcano has lava");
        let layout = ArenaMap::Volcano.layout();
        let lava = layout.lava.expect("the rules know of it");
        let survey = Survey::of(&sheet, &land).expect("open lava");
        let spots = survey.spots();
        println!("{} lights: {:?}", spots.len(), spots.iter().map(|spot| (spot.x.round(), spot.z.round())).collect::<Vec<_>>());
        // Enough of them to light the crater and the channels, and with
        // the four anchors fewer than light at once (`lamps::MOST_LIT`, 24).
        assert!((8..=MOST).contains(&spots.len()), "{} lights", spots.len());
        for spot in &spots {
            // Over the lava, and over no land: nothing of the map between
            // the light and the lava under it.
            assert!(spot.xz().length() < lava.radius, "{spot}");
            assert!(sheet.iter().any(|triangle| over(triangle, spot.xz()).is_some_and(|height| height > lava.top - LEVEL)), "{spot} is over no lava");
            assert!(
                !land.iter().any(|triangle| over(triangle, spot.xz()).is_some_and(|height| height > lava.top + 0.5 && height < lava.top + OVERHEAD)),
                "{spot} is over land"
            );
            // Over the ground the game is played on, which is 0.25 m up.
            assert!((LIFT - 0.3..LIFT + 0.8).contains(&spot.y), "{spot}");
        }
        // All but a few corners of the land by the lava with a light near.
        let lit = survey.shore_lit(&spots);
        assert!(lit > 0.97, "{lit} of the shore lit");
        // One by each of the eight channels through the land round the
        // crater (half way along each, 23.5 m out), and some in the crater.
        for channel in 0..8 {
            let middle = Vec2::from_angle((22.5 + 45.0 * channel as f32).to_radians()) * 23.5;
            assert!(spots.iter().any(|spot| spot.xz().distance(middle) < REACH), "no light by the channel at {middle}");
        }
        let inner = spots.iter().filter(|spot| spot.xz().length() < 17.0).count();
        assert!(inner >= 3, "{inner} of {} in the crater", spots.len());
    }

    #[test]
    fn a_pool_with_nothing_over_it_is_lit_from_its_middle_and_no_lava_by_nothing() {
        assert!(Survey::of(&[], &[]).is_none());
        // A square pool 8 m across, 3 m down, with flat land all round it.
        let quad = |low: Vec2, high: Vec2, y: f32| {
            [
                [Vec3::new(low.x, y, low.y), Vec3::new(low.x, y, high.y), Vec3::new(high.x, y, high.y)],
                [Vec3::new(low.x, y, low.y), Vec3::new(high.x, y, high.y), Vec3::new(high.x, y, low.y)],
            ]
        };
        let sheet = quad(Vec2::splat(-10.0), Vec2::splat(10.0), -3.0).to_vec();
        let mut land = Vec::new();
        land.extend(quad(Vec2::new(-10.0, -10.0), Vec2::new(-4.0, 10.0), 0.0));
        land.extend(quad(Vec2::new(4.0, -10.0), Vec2::new(10.0, 10.0), 0.0));
        land.extend(quad(Vec2::new(-4.0, -10.0), Vec2::new(4.0, -4.0), 0.0));
        land.extend(quad(Vec2::new(-4.0, 4.0), Vec2::new(4.0, 10.0), 0.0));
        let survey = Survey::of(&sheet, &land).expect("a pool");
        let spots = survey.spots();
        assert_eq!(spots.len(), 1, "{spots:?}");
        assert!(spots[0].xz().length() < 1.6 && (spots[0].y - LIFT).abs() < 1e-3, "{spots:?}");
        // Its glow on the land round it: just off the land, the most of it
        // at the pool's edge, none of it 6 m back from that, and nothing
        // drawn where there is none.
        let glow = survey.spill(&land).expect("land by the pool");
        let (at, strength) = corners(&glow);
        assert!(!at.is_empty() && at.len() % 3 == 0);
        for (at, strength) in at.iter().zip(&strength) {
            assert!((at.y - SPILL_OFF).abs() < 1e-4, "{at}");
            assert!((0.0..=SPILL_TOPS + 1e-4).contains(strength), "{strength}");
            let back = at.x.abs().max(at.z.abs()) - 4.0;
            assert!(back > -1e-3, "{at} is over the pool");
            if back < 0.3 {
                assert!(*strength > 0.6 * SPILL_TOPS, "{strength} at the edge, {at}");
            }
            if back > 5.9 {
                assert!(*strength < 0.03, "{strength} at {at}");
            }
        }
        assert!(at.chunks(3).all(|piece| piece.iter().any(|at| at.x.abs().max(at.z.abs()) < 10.0 - 1e-3)), "a piece drawn with no glow on it");
        // A pool with no land by it throws its glow on nothing.
        assert!(survey.spill(&[]).is_none());
    }

    /// Where the corners of a glow's sheet are, and how much of the glow
    /// is at each.
    fn corners(glow: &Mesh) -> (Vec<Vec3>, Vec<f32>) {
        use bevy::mesh::VertexAttributeValues;
        let Some(VertexAttributeValues::Float32x3(at)) = glow.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("no corners");
        };
        let Some(VertexAttributeValues::Float32x4(colours)) = glow.attribute(Mesh::ATTRIBUTE_COLOR) else {
            panic!("no colours");
        };
        (at.iter().map(|at| Vec3::from_array(*at)).collect(), colours.iter().map(|colour| colour[3]).collect())
    }

    #[test]
    fn the_volcano_s_lava_glows_on_the_land_round_it_and_up_the_walls_of_its_pit() {
        let (sheet, land) = volcano();
        let survey = Survey::of(&sheet, &land).expect("open lava");
        let glow = survey.spill(&land).expect("land by the lava");
        let (at, strength) = corners(&glow);
        println!("{} pieces of glow; the lava's top {}, the land's {}", at.len() / 3, survey.top, survey.rim);
        // Small enough to be nothing to draw, and all of it by the lava.
        assert!((500..60_000).contains(&(at.len() / 3)), "{} pieces", at.len() / 3);
        let lava = ArenaMap::Volcano.layout().lava.expect("the rules know of it");
        assert!(at.iter().all(|at| at.xz().length() < lava.radius + SPILL_REACH + 2.0));
        assert!(strength.iter().all(|strength| (0.0..=1.0).contains(strength)));
        // On the tops of the land round the crater, by the lava: there,
        // and no stronger than a top's is.
        let tops = at.iter().zip(&strength).filter(|(at, _)| (at.y - survey.rim).abs() < 0.2);
        let brightest = tops.clone().map(|(_, strength)| *strength).fold(0.0, f32::max);
        assert!(brightest > 0.7 * SPILL_TOPS && brightest <= SPILL_TOPS + 1e-4, "{brightest} on the tops");
        // The island in the lava is lit at its edge and all but dark at
        // its middle, 5.5 m in.
        let middle = tops.clone().filter(|(at, _)| at.xz().length() < 1.0).map(|(_, strength)| *strength).fold(0.0, f32::max);
        assert!(middle < 0.25 * SPILL_TOPS, "{middle} at the island's middle");
        // Up the walls of the pit: nearly all of it just over the lava,
        // less half way up, and next to none at the top.
        let wall = |low: f32, high: f32| {
            at.iter()
                .zip(&strength)
                .filter(|(at, _)| at.y > survey.top + low && at.y < survey.top + high && at.xz().length() < 17.0)
                .map(|(_, strength)| *strength)
                .fold(0.0, f32::max)
        };
        let (foot, half, head) = (wall(0.0, 0.6), wall(2.4, 3.0), wall(4.9, 5.3));
        assert!(foot > 0.8 * SPILL_FOOT && half < foot && half > 0.2 * SPILL_FOOT && head < half, "{foot} {half} {head}");
    }

    #[test]
    fn the_lava_s_shader_keeps_to_what_a_phone_draws() {
        // `RENDERING.md`: a power of what may be nothing or less, and the
        // length-one of what may have no length, are no number at all on a
        // phone, and drawn black. This one has neither, takes roots only
        // of sums of squares, and divides only by numbers handed in.
        let source = include_str!("lava.wgsl");
        let code: String = source.lines().filter(|line| !line.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        assert!(!code.contains("pow(") && !code.contains("normalize(") && !code.contains("inverseSqrt("));
        for root in code.split("sqrt(").skip(1) {
            let of = root.split(')').next().unwrap_or("");
            assert!(of == "second" || of == "nearest", "sqrt({of})");
        }
        assert!(code.contains("let apart = dot(middle, middle);"));
        for divided in code.split(" / ").skip(1) {
            let by = divided.split([';', ')', ',']).next().unwrap_or("");
            assert!(by == "molten.shape.x" || by == "16777216.0" || by == "3600.0", "/ {by}");
        }
        assert!(PLATE > 0.5);
        // The frame's time comes round to nothing every hour: it is taken
        // once, as its share of the hour, and whatever moves turns a whole
        // number of times in one, and at least once.
        assert_eq!(code.matches("globals.time").count(), 1);
        assert!(code.contains("let hour = globals.time / 3600.0;"));
        assert!(code.contains("const AN_HOUR: f32 = 572.95780;") && (572.9578 - 3600.0 / std::f32::consts::TAU).abs() < 1e-3);
        assert!(code.contains("return TURN * fract(floor(pace * AN_HOUR + 0.5) * hour);"));
        for pace in [WANDER * 0.6, DRIFT * 0.5, BEAT] {
            assert!(pace * 572.9578 >= 1.0, "{pace} never turns");
        }
        // Every `smoothstep` between two numbers that differ.
        assert!(code.contains("let width = max(mix(molten.shape.y, molten.shape.z, heat * heat), 0.02);"));
        // No word WGSL keeps for itself as a name (a phone's driver may
        // mind what the PC's does not: `sky::dome`'s test has the list).
        for word in ["from", "filter", "target", "final", "pass", "smooth", "common", "active", "of", "where", "with", "mod", "set", "get", "type", "ref", "move", "static", "layout", "match", "new", "use", "self", "super", "this", "step", "next", "open", "out"] {
            for kind in ["let", "var"] {
                assert!(!code.contains(&format!("{kind} {word}:")) && !code.contains(&format!("{kind} {word} =")), "{word}");
            }
        }
    }

    #[test]
    fn the_lava_is_drawn_bright_enough_to_read_as_light() {
        let look = Molten::new().look;
        // Its glow well over what anything lit by the sun is drawn at, its
        // crust dark, and more red than green than blue all the way.
        assert!(look.glow.x > 3.0 && look.glow.x > look.glow.y && look.glow.y > look.glow.z);
        assert!(look.ember.x > look.ember.y * 4.0 && look.ember.x < look.glow.x);
        assert!(look.crust.truncate().max_element() < 0.05);
        assert!(CRACK.0 < CRACK.1 && CRACK.1 < 1.0 && BEAT_TAKES < 0.5);
    }
}
