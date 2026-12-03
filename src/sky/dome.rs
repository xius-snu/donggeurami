//! What the sky is drawn with (since 2026-12-02; Hajun: "make the sky more
//! beautiful ... like a update from a normal minecraft sky to a shaders pack
//! sky"): the sky itself, the clouds and the stars, each one mesh with a
//! shader of its own, three draws in all, where there were a plain colour
//! behind the world, a ball for the sun with two more round it, one for the
//! moon, a hundred and sixty for the stars and a hundred and forty-four
//! flattened ones for the clouds.
//!
//! - **The sky** ([`Dome`], `dome.wgsl`) is a box round the camera, on the
//!   far plane, coloured dot by dot by the way each lies from the eye: its
//!   blue deepening upward, the sun's colours on the sun's side as it sets,
//!   wisps of high cloud, the Milky Way, the moon and the sun with their
//!   glows, and along the horizon the haze the far world fades into, which
//!   is the world's own fog (`sky::haze`) so that the two meet without a
//!   seam.
//! - **The clouds** ([`Clouds`], `clouds.wgsl`) are each one flat card
//!   facing the eye with a picture of a whole cloud on it, since 2026-12-04
//!   (`clouds`, which has the picture, where they hang and why): soft
//!   heaps on flat feet, their puffs run into one another and their edges
//!   fading into the sky, shaded in a few soft tones by which way each dot
//!   of the picture says the cloud faces there, and puffs high overhead,
//!   drifting round the sky; there or not as the settings' Graphics tab
//!   has them (`settings::Graphics::clouds`).
//! - **The stars** ([`Stars`], `stars.wgsl`) are small squares that face the
//!   camera, each a point of light.
//!
//! All three are worked out round the camera in their shaders, by the
//! camera's own place, and moved by the frame's time: nothing of the sky is
//! moved, placed or sorted from one frame to the next, and what colours it
//! is written only as the time of day moves on ([`paint`]), a quarter of a
//! second at a time, which by day is the sun's way alone. The clouds are in
//! the mesh furthest first (`clouds::build`): seen from the middle of them,
//! which is where the camera always is, that is the order to draw them in
//! from anywhere.
//!
//! The sky's colours are the screen's own (`sky::Look`), drawn as they are,
//! as the plain sky was; only the haze goes through the camera's
//! tonemapping, being the world's. Like everything of `sky`, none of this
//! knows what platform it is on.

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::ClearColorConfig;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::shader::{Shader, ShaderRef};

use super::{SkyState, hash01, lerp, noise};
use crate::ThirdPersonCamera;
use crate::settings::Graphics;

/// The three shaders, built into the game rather than loaded from `assets/`,
/// as the fountain's is.
const DOME_SHADER: Handle<Shader> = uuid_handle!("8d1c3e5a-7b42-4f0e-9a16-2c5d8e7f4a01");
const CLOUD_SHADER: Handle<Shader> = uuid_handle!("8d1c3e5a-7b42-4f0e-9a16-2c5d8e7f4a02");
const STAR_SHADER: Handle<Shader> = uuid_handle!("8d1c3e5a-7b42-4f0e-9a16-2c5d8e7f4a03");

/// How high over the horizon the haze reaches before the sky is its own
/// colour, as the sine of it: three degrees, a thin pale line along the
/// horizon, half gone at a degree and a half. (Six degrees, 0.105, until
/// later on 2026-12-02: with the camera as it is when you walk about, the
/// sky is the top fifth of the screen, thirteen degrees of it, and the
/// lower half of that was haze. Hajun: "the white part near the horizon is
/// too thick and too early ... i only see a white sky so it seems foggy".)
const HAZE_REACH: f32 = 0.05;
/// How far the stars turn from dusk to dawn, in radians: slowly enough not
/// to be seen moving, far enough that the night's end is not its beginning.
const STARS_TURN: f32 = 0.5;
/// How far round the moon no star shows, as so many times the moon's own
/// size (`dome.wgsl`, `MOON_RADIUS`).
const MOON_RADIUS: f32 = 0.036;
const MOON_CLEARS: f32 = 1.5;
/// The moon's face, a cool white.
const MOON: [f32; 3] = [0.93, 0.95, 1.0];
/// Whether there are wisps of high cloud across the sky, soft streaks of
/// noise sliding over it (`dome.wgsl`, each [`Look`](super::Look)'s
/// `cirrus` and `wisps`). Off for a day, 2026-12-03, mine, while the clouds
/// were drawn flat with clean edges, and on again with the sky as it was
/// before that (Hajun, the 4th: "i liked the sky color right before this
/// most recent change so if u changed sth about that change it back").
const WISPS: bool = true;
/// How strong the sun's or the moon's light has to be, in lux, before a
/// cloud is lit all from its side (`clouds.wgsl`): with less, more from
/// straight overhead, and with none all from there, which is how it is as
/// the light goes over from the sun to the moon and back, so that the lit
/// side of a cloud does not jump from one side of it to the other.
const LEANS_AT: f32 = 400.0;

/// Where things sit among what is drawn see-through, furthest first: the
/// stars behind everything, then the clouds, then the world's water
/// (`first::BEHIND`), then the rest of the world's own (the fountain's
/// running water, a bubble over someone's head). Each is added to how far
/// off Bevy takes a thing to be (`Material::depth_bias`), which for these
/// two, that stand at the middle of the world for all Bevy knows, would be
/// anything.
const STARS_BEHIND: f32 = -2.0e6;
const CLOUDS_BEHIND: f32 = -1.0e6;

/// How many stars: scattered over the whole sky, more of them along the
/// Milky Way, and the few big ones that glint.
const FIELD_STARS: u32 = 620;
const BAND_STARS: u32 = 520;
const GREAT_STARS: u32 = 14;
/// The Milky Way lies along the great circle square to this, among the
/// stars (`dome.wgsl`, `BAND`).
const BAND: Vec3 = Vec3::new(0.5145, 0.4287, -0.7426);

pub(super) fn plugin(app: &mut App) {
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    for (handle, source, path) in [
        (DOME_SHADER, include_str!("dome.wgsl"), "donggeurami_town/sky/dome.wgsl"),
        (CLOUD_SHADER, include_str!("clouds.wgsl"), "donggeurami_town/sky/clouds.wgsl"),
        (STAR_SHADER, include_str!("stars.wgsl"), "donggeurami_town/sky/stars.wgsl"),
    ] {
        shaders
            .insert(handle.id(), Shader::from_wgsl(source, path))
            .expect("each of the sky's shaders has a handle of its own");
    }
    app.add_plugins((
        MaterialPlugin::<Dome>::default(),
        MaterialPlugin::<Clouds>::default(),
        MaterialPlugin::<Stars>::default(),
    ))
    .add_systems(Startup, hang)
    .add_systems(Update, (paint.after(super::DaySystems), cover));
}

/// Anything of the sky's: not drawn under the opening's cover ([`cover`]).
#[derive(Component)]
struct Heavenly;

/// The stars, which are not there by day.
#[derive(Component)]
struct Starry;

/// The clouds, which are there or not as the settings' Graphics tab has
/// them (`settings::Graphics`).
#[derive(Component)]
struct Cloudy;

/// The sky's three materials, and the sky as they were last painted.
#[derive(Resource)]
struct Heavens {
    dome: Handle<Dome>,
    clouds: Handle<Clouds>,
    stars: Handle<Stars>,
    painted: SkyState,
}

// ------------------------------------------------------------- the sky

/// The sky itself (`dome.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct Dome {
    #[uniform(0)]
    look: DomeLook,
    #[texture(1)]
    #[sampler(2)]
    sheets: Handle<Image>,
}

/// What [`Dome`] hands its shader, as `dome.wgsl` has it, field for field.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
struct DomeLook {
    zenith: Vec4,
    low: Vec4,
    sunward: Vec4,
    below: Vec4,
    sun: Vec4,
    sun_colour: Vec4,
    moon: Vec4,
    moon_right: Vec4,
    moon_up: Vec4,
    moon_colour: Vec4,
    cirrus: Vec4,
    night: Vec4,
    side: Vec4,
    haze: Vec4,
}

impl DomeLook {
    fn at(sky: &SkyState) -> Self {
        let look = &sky.look;
        // The moon's face hangs upright: across it level with the ground.
        let right = Vec3::Y.cross(sky.moon_dir).try_normalize().unwrap_or(Vec3::X);
        let up = sky.moon_dir.cross(right);
        let turn = turned(sky.time);
        // The side the glow is on: the sun's, or by night the moon's.
        let side = sky.key_dir.xz().try_normalize().unwrap_or(Vec2::X);
        Self {
            zenith: seen(look.zenith).extend(look.steep),
            low: seen(look.low).extend(0.0),
            sunward: seen(look.sunward).extend(look.reach),
            below: seen(look.below).extend(0.0),
            sun: sky.sun_dir.extend(smoothstep(-0.07, -0.02, sky.sun_dir.y)),
            sun_colour: linear(look.sun).extend(look.sun_glow),
            moon: sky.moon_dir.extend(smoothstep(-0.06, -0.01, sky.moon_dir.y)),
            moon_right: right.extend(1.0),
            moon_up: up.extend(0.0),
            moon_colour: linear(MOON).extend(0.0),
            cirrus: seen(look.cirrus).extend(if WISPS { look.wisps } else { 0.0 }),
            night: Vec4::new(sky.stars * sky.stars, turn.cos(), turn.sin(), 0.0),
            // The disc white hot high up, and a deeper colour low down.
            side: Vec4::new(side.x, side.y, lerp(2.6, 7.0, smoothstep(0.02, 0.45, sky.sun_dir.y)), 0.0),
            haze: Vec3::from(look.haze).extend(HAZE_REACH),
        }
    }
}

impl Material for Dome {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(DOME_SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(DOME_SHADER)
    }

    // (Solid, drawn with the solid things, the phase a phone has always
    // drawn. Said to be cut-out instead, `AlphaMode::Mask`, Bevy draws it
    // after every other solid thing, so that only the dots of it that show
    // are worked out; tried on the PC, it measured the same, and is not
    // worth a phase the phone has not been seen to draw.)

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
        // Seen from inside.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

// ------------------------------------------------------------ the clouds

/// The clouds (`clouds.wgsl`): their colours and the way to the light, and
/// the picture every one of them is drawn from (`clouds::Cards`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct Clouds {
    #[uniform(0)]
    look: CloudLook,
    #[texture(1)]
    #[sampler(2)]
    cards: Handle<Image>,
}

/// What [`Clouds`] hands its shader, as `clouds.wgsl` has it.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
struct CloudLook {
    lit: Vec4,
    shade: Vec4,
    rim: Vec4,
    light: Vec4,
    low: Vec4,
}

impl CloudLook {
    fn at(sky: &SkyState) -> Self {
        let look = &sky.look;
        Self {
            lit: seen(look.cloud).extend(look.cloud_solid),
            shade: seen(look.cloud_shade).extend(0.0),
            rim: linear(look.cloud_rim).extend(look.cloud_shine),
            light: sky.key_dir.extend((sky.key / LEANS_AT).clamp(0.0, 1.0)),
            low: seen(look.low).extend(1.0),
        }
    }
}

impl Material for Clouds {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(CLOUD_SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(CLOUD_SHADER)
    }

    /// Laid over the sky as much as each dot is solid, the shine of an edge
    /// added besides: the shader multiplies its colour by how solid it is.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn depth_bias(&self) -> f32 {
        CLOUDS_BEHIND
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
        // A card has no back to leave out, and half of them are their
        // pictures the other way round.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

// ------------------------------------------------------------- the stars

/// The stars (`stars.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct Stars {
    #[uniform(0)]
    look: StarLook,
}

/// What [`Stars`] hands its shader, as `stars.wgsl` has it.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
struct StarLook {
    turn: Vec4,
    moon: Vec4,
}

impl StarLook {
    fn at(sky: &SkyState) -> Self {
        let turn = turned(sky.time);
        // No star within a little of the moon's face, while it is up.
        let clear = if sky.moon_dir.y > -0.06 {
            (MOON_RADIUS * MOON_CLEARS).cos()
        } else {
            2.0
        };
        Self {
            turn: Vec4::new(turn.cos(), turn.sin(), sky.stars, 0.0),
            moon: sky.moon_dir.extend(clear),
        }
    }
}

impl Material for Stars {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(STAR_SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(STAR_SHADER)
    }

    /// Added to the sky behind them.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    fn depth_bias(&self) -> f32 {
        STARS_BEHIND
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
        // A square has no back to leave out.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

// ------------------------------------------------------------ hanging it

/// Hangs the sky: its three meshes, each drawn wherever the camera looks
/// (they stand at the middle of the world, for all Bevy knows, and are
/// placed round the camera by their shaders).
fn hang(
    sky: Res<super::Sky>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut domes: ResMut<Assets<Dome>>,
    mut clouds_made: ResMut<Assets<Clouds>>,
    mut stars_made: ResMut<Assets<Stars>>,
) {
    let state = sky.last;
    let sheets = images.add(noise::picture());
    let dome = domes.add(Dome {
        look: DomeLook::at(&state),
        sheets,
    });
    // The clouds' picture, opened once: where each card is cut is read off
    // it, and then the GPU has it.
    let cards = super::clouds::Cards::open();
    let (cloud_mesh, star_mesh) = (clouds(&cards), stars());
    let cloud = clouds_made.add(Clouds {
        look: CloudLook::at(&state),
        cards: images.add(cards.picture()),
    });
    let star = stars_made.add(Stars { look: StarLook::at(&state) });
    // (Said once, for a phone's log: that the sky was made, and how big.)
    info!(
        "the sky is hung: {} clouds, {} stars",
        cloud_mesh.count_vertices() / 8,
        star_mesh.count_vertices() / 4
    );
    let of_the_sky = || (Heavenly, NoFrustumCulling, NotShadowCaster, NotShadowReceiver);
    commands.spawn((
        Name::new("Sky"),
        of_the_sky(),
        Mesh3d(meshes.add(shell())),
        MeshMaterial3d(dome.clone()),
    ));
    commands.spawn((
        Name::new("Clouds"),
        of_the_sky(),
        Cloudy,
        Mesh3d(meshes.add(cloud_mesh)),
        MeshMaterial3d(cloud.clone()),
    ));
    commands.spawn((
        Name::new("Stars"),
        of_the_sky(),
        Starry,
        Mesh3d(meshes.add(star_mesh)),
        MeshMaterial3d(star.clone()),
        shown(state.stars > 0.0),
    ));
    commands.insert_resource(Heavens {
        dome,
        clouds: cloud,
        stars: star,
        painted: state,
    });
}

/// Paints the sky as the time of day now has it, when that has moved on
/// (`sky::pass_the_day`, a quarter of a second at a time), and each
/// material only if what it is handed came out different.
fn paint(
    sky: Option<Res<super::Sky>>,
    heavens: Option<ResMut<Heavens>>,
    mut domes: ResMut<Assets<Dome>>,
    mut clouds: ResMut<Assets<Clouds>>,
    mut stars: ResMut<Assets<Stars>>,
) {
    let (Some(sky), Some(mut heavens)) = (sky, heavens) else {
        return;
    };
    if sky.last == heavens.painted {
        return;
    }
    let now = sky.last;
    let look = DomeLook::at(&now);
    if domes.get(&heavens.dome).is_some_and(|dome| dome.look != look)
        && let Some(mut dome) = domes.get_mut(&heavens.dome)
    {
        dome.look = look;
    }
    let look = CloudLook::at(&now);
    if clouds.get(&heavens.clouds).is_some_and(|cloud| cloud.look != look)
        && let Some(mut cloud) = clouds.get_mut(&heavens.clouds)
    {
        cloud.look = look;
    }
    // The stars' own only while there are any to see ([`cover`] hides them
    // by day).
    let look = StarLook::at(&now);
    if now.stars > 0.0
        && stars.get(&heavens.stars).is_some_and(|star| star.look != look)
        && let Some(mut star) = stars.get_mut(&heavens.stars)
    {
        star.look = look;
    }
    heavens.painted = now;
}

/// What of the sky is drawn: the stars only while they are out, the clouds
/// only if the settings' Graphics tab has them on, and under the opening's
/// cover none of it. The camera clears the frame to the cover's own colour
/// then (`intro`), for the first frames that are drawn before the cover
/// itself can be, and the sky would be drawn over that. Written only as
/// any of the three changes.
fn cover(
    sky: Option<Res<super::Sky>>,
    graphics: Res<Graphics>,
    cameras: Query<&Camera, With<ThirdPersonCamera>>,
    mut heavenly: Query<(&mut Visibility, Has<Starry>, Has<Cloudy>), With<Heavenly>>,
    mut was: Local<Option<(bool, bool, bool)>>,
) {
    let (Some(sky), Ok(camera)) = (sky, cameras.single()) else {
        return;
    };
    let covered = matches!(camera.clear_color, ClearColorConfig::Custom(_));
    let stars_out = sky.last.stars > 0.0;
    let now = (covered, stars_out, graphics.clouds);
    if *was == Some(now) {
        return;
    }
    *was = Some(now);
    for (mut visibility, starry, cloudy) in &mut heavenly {
        visibility.set_if_neq(shown(!covered && (stars_out || !starry) && (graphics.clouds || !cloudy)));
    }
}

fn shown(up: bool) -> Visibility {
    if up { Visibility::Inherited } else { Visibility::Hidden }
}

/// How far the stars have turned, `time` seconds into the day and night:
/// on through the dusk, the night and the dawn, and back by day, unseen.
fn turned(time: f32) -> f32 {
    let dark = super::CYCLE_SECS - super::DAY_SECS;
    STARS_TURN * ((time - super::DAY_SECS) / dark).clamp(0.0, 1.0)
}

/// `rgb`, a colour of the screen's, as the shaders mix it: the square root
/// of the light it is.
fn seen(rgb: [f32; 3]) -> Vec3 {
    let light = linear(rgb);
    Vec3::new(light.x.sqrt(), light.y.sqrt(), light.z.sqrt())
}

/// `rgb`, a colour of the screen's, as light.
fn linear(rgb: [f32; 3]) -> Vec3 {
    let light = Color::srgb(rgb[0], rgb[1], rgb[2]).to_linear();
    Vec3::new(light.red, light.green, light.blue)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ------------------------------------------------------------ the meshes

/// The sky's shape: a box round the camera, seen from inside. Its shader
/// colours each dot by the way to it, so it need be no rounder.
fn shell() -> Mesh {
    let corners: Vec<[f32; 3]> = (0..8)
        .map(|corner| {
            let side = |bit: u32| if corner >> bit & 1 == 1 { 1.0 } else { -1.0 };
            [side(0), side(1), side(2)]
        })
        .collect();
    let faces: [[u32; 4]; 6] = [
        [0, 1, 3, 2],
        [4, 6, 7, 5],
        [0, 4, 5, 1],
        [2, 3, 7, 6],
        [0, 2, 6, 4],
        [1, 5, 7, 3],
    ];
    let indices = faces.iter().flat_map(|&[a, b, c, d]| [a, b, c, a, c, d]).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_indices(Indices::U32(indices))
}

/// Every cloud, in one mesh, the furthest first: a card each, cut close
/// round its cloud as `cards` has it (`clouds`, which has where they hang).
fn clouds(cards: &super::clouds::Cards) -> Mesh {
    let built = super::clouds::build(cards);
    // (The two ways of a card's picture go to the shader as the mesh's
    // normals and tangents, and what the cloud is told as its colours: a
    // card has no other use for any of them, and a mesh has nowhere else
    // to put three numbers and four.)
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, built.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, built.across)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, built.up)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, built.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, built.told)
        .with_inserted_indices(Indices::U32(built.indices))
}

/// One star: the way to it, how big its square is from its middle to its
/// side (at a distance of one), its colour as bright as it is, and its beat
/// (`stars.wgsl`: under a half it only twinkles, over, it glints as well).
#[derive(Clone, Copy, Debug)]
struct Star {
    way: Vec3,
    size: f32,
    colour: Vec3,
    beat: f32,
}

/// Every star: scattered over the sky above the horizon, more of them, and
/// smaller, along the Milky Way, and the few great ones.
fn every_star() -> Vec<Star> {
    let tint = |roll: f32| {
        if roll < 0.16 {
            Vec3::new(1.0, 0.86, 0.7)
        } else if roll < 0.3 {
            Vec3::new(0.74, 0.83, 1.0)
        } else {
            Vec3::new(0.9, 0.94, 1.0)
        }
    };
    let over_the_sky = |i: u32, lane: u32| {
        let azimuth = hash01(i, lane) * std::f32::consts::TAU;
        let y = lerp(0.04, 0.995, hash01(i, lane + 1));
        let across = (1.0 - y * y).max(0.0).sqrt();
        Vec3::new(across * azimuth.cos(), y, across * azimuth.sin())
    };
    let mut all = Vec::new();
    for i in 0..FIELD_STARS {
        // Most of them faint, a few bright.
        let bright = hash01(i, 3).powf(2.4);
        all.push(Star {
            way: over_the_sky(i, 1),
            size: lerp(0.0026, 0.0062, bright),
            colour: tint(hash01(i, 4)) * lerp(0.5, 1.5, bright),
            beat: hash01(i, 5) * 0.499,
        });
    }
    // Along the band: round its great circle, and a little to either side
    // of it, most of them close in.
    let along = BAND.cross(Vec3::Y).normalize();
    let across = BAND.cross(along);
    for i in 0..BAND_STARS {
        let turn = hash01(i, 11) * std::f32::consts::TAU;
        let spread = (hash01(i, 12) + hash01(i, 13) + hash01(i, 14) - 1.5) * 0.3;
        let way = ((along * turn.cos() + across * turn.sin()) + BAND * spread).normalize();
        if way.y < 0.04 {
            continue;
        }
        let bright = hash01(i, 15).powf(3.0);
        all.push(Star {
            way,
            size: lerp(0.0022, 0.0046, bright),
            colour: tint(hash01(i, 16)) * lerp(0.42, 1.1, bright),
            beat: hash01(i, 17) * 0.499,
        });
    }
    for i in 0..GREAT_STARS {
        all.push(Star {
            way: over_the_sky(i, 21),
            size: lerp(0.014, 0.022, hash01(i, 23)),
            colour: tint(hash01(i, 24)) * 1.5,
            beat: 0.5 + hash01(i, 25) * 0.499,
        });
    }
    all
}

/// Every star, in one mesh: a square each, flat to the way to it.
fn stars() -> Mesh {
    let all = every_star();
    let mut positions = Vec::with_capacity(all.len() * 4);
    let mut uvs = Vec::with_capacity(all.len() * 4);
    let mut colours = Vec::with_capacity(all.len() * 4);
    let mut indices = Vec::with_capacity(all.len() * 6);
    for star in all {
        let right = Vec3::Y.cross(star.way).try_normalize().unwrap_or(Vec3::X);
        let up = star.way.cross(right);
        let first = positions.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push((star.way + (right * x + up * y) * star.size).to_array());
            uvs.push([x, y]);
            colours.push([star.colour.x, star.colour.y, star.colour.z, star.beat]);
        }
        indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    #[test]
    fn the_clouds_are_one_mesh_with_all_a_corner_is_told() {
        // (Where they hang, and what each corner is told, are `clouds`'
        // own tests.)
        let mesh = clouds(&super::super::clouds::Cards::open());
        let corners = mesh.count_vertices();
        // Eight corners to a cloud, and six faces: a few hundred corners,
        // where the flat clouds of 2026-12-03 had 4,968 and the balls
        // before them 39,100.
        assert!(corners > 200 && corners < 400 && corners % 8 == 0, "{corners}");
        for told in [
            Mesh::ATTRIBUTE_POSITION,
            Mesh::ATTRIBUTE_NORMAL,
            Mesh::ATTRIBUTE_TANGENT,
            Mesh::ATTRIBUTE_UV_0,
            Mesh::ATTRIBUTE_COLOR,
        ] {
            assert_eq!(mesh.attribute(told).map(|values| values.len()), Some(corners));
        }
        assert_eq!(mesh.indices().map(|indices| indices.len()), Some(corners / 8 * 6 * 3));
    }

    #[test]
    fn the_stars_are_one_mesh_above_the_horizon() {
        let all = every_star();
        assert!(all.len() > 800, "{} stars", all.len());
        let mesh = stars();
        assert_eq!(mesh.count_vertices(), all.len() * 4);
        assert_eq!(mesh.indices().map(|indices| indices.len()), Some(all.len() * 6));
        let Some(VertexAttributeValues::Float32x3(corners)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("no positions");
        };
        assert!(corners.iter().all(|corner| corner[1] > 0.0));
        // A square each, flat to the way to its star, and small.
        for (star, square) in all.iter().zip(corners.chunks(4)) {
            let middle = square.iter().map(|&corner| Vec3::from(corner)).sum::<Vec3>() / 4.0;
            assert!(middle.distance(star.way) < 1e-4);
            assert!(star.size < 0.03 && (star.way.length() - 1.0).abs() < 1e-4);
            // Only the great ones glint.
            assert_eq!(star.beat >= 0.5, star.size > 0.01);
        }
    }

    #[test]
    fn the_band_in_the_shaders_is_the_band_the_stars_are_scattered_along() {
        assert!((BAND.length() - 1.0).abs() < 1e-3);
        let source = include_str!("dome.wgsl");
        assert!(source.contains("const BAND: vec3<f32> = vec3<f32>(0.5145, 0.4287, -0.7426);"));
        assert!(source.contains(&format!("const MOON_RADIUS: f32 = {MOON_RADIUS};")));
        // The two ways the shader measures along the band lie in it.
        let along = Vec3::new(0.8220, 0.0, 0.5695);
        let across = Vec3::new(-0.2441, 0.9035, 0.3524);
        assert!(along.dot(BAND).abs() < 2e-3 && across.dot(BAND).abs() < 2e-3 && along.dot(across).abs() < 2e-3);
    }

    #[test]
    fn the_stars_and_the_clouds_are_drawn_before_the_world_s_see_through_things() {
        // Furthest first: a thing is drawn sooner the smaller this is, and
        // the world's own are within a few thousand metres of nothing.
        assert!(STARS_BEHIND < CLOUDS_BEHIND && CLOUDS_BEHIND < -100_000.0);
        // The world's water after the clouds, and before the rest of it.
        let water = super::super::first::BEHIND;
        assert!(CLOUDS_BEHIND < water && water < -100_000.0);
    }

    #[test]
    fn nothing_in_the_sky_s_shaders_is_raised_to_a_power_from_under_nothing() {
        // A power of what is under nothing, and the length-one of what has
        // no length, are whatever a GPU says: Hajun's phone says no number
        // at all, and draws that black (a dotted black line up the sky
        // right opposite the sun, where rounding put a nothing a hair
        // under, 2026-12-02; the PC it was made on drew it as it should).
        // So every power here is of something floored over nothing, and
        // nothing a mesh hands down is `normalize`d between its corners
        // but what cannot come to nothing there.
        let dome = include_str!("dome.wgsl");
        for power in dome.split("pow(").skip(1) {
            let of = power.split(',').next().unwrap_or("");
            assert!(
                of.starts_with("down") || of.starts_with("around") || of.starts_with("max("),
                "pow({of}, ..)"
            );
        }
        assert!(dome.contains("let down = max(1.0 - h, 0.00001);"));
        assert!(dome.contains("let around = clamp(dot(level, dome.side.xy) * 0.5 + 0.5, 0.00001, 1.0);"));
        assert!(dome.contains("pow(max(dot(way, to_light), 0.00001), fog.directional_light_exponent)"));
        // The clouds' has neither at all: the one thing it makes one long
        // it divides by its length or a little.
        let clouds = include_str!("clouds.wgsl");
        assert!(!clouds.contains("pow(") && !clouds.contains("normalize(") && !clouds.contains("sqrt("));
        assert!(clouds.contains("let far_off = max(length(at), 0.001);"));
        for divided in clouds.split(" / ").skip(1) {
            let by = divided.split([';', ')', ',']).next().unwrap_or("");
            assert!(by == "far_off" || by == "TONES" || by == "3600.0", "/ {by}");
        }
        assert!(!include_str!("stars.wgsl").contains("pow("));
    }

    #[test]
    fn a_dot_of_a_cloud_costs_one_reading_of_its_picture() {
        // Hajun, 2026-12-04: "clouds should not take up too much graphic or
        // computing power too". One reading for each dot drawn, no loop,
        // and nothing read of the sky's noise.
        let clouds = include_str!("clouds.wgsl");
        assert_eq!(clouds.matches("textureSample").count(), 1);
        assert!(clouds.contains("let card = textureSample(cards, cards_sampler, in.uv);"));
        assert!(!clouds.contains("for (") && !clouds.contains("loop") && !clouds.contains("while"));
        // The picture is numbers, not colours, and has its smaller sizes.
        let picture = super::super::clouds::Cards::open().picture();
        assert_eq!(picture.texture_descriptor.format, bevy::render::render_resource::TextureFormat::Rgba8Unorm);
        assert!(picture.texture_descriptor.mip_level_count > 1);
        // What the shader is handed is what it says it is handed.
        for field in ["lit: vec4<f32>,", "shade: vec4<f32>,", "rim: vec4<f32>,", "light: vec4<f32>,", "low: vec4<f32>,"] {
            assert!(clouds.contains(field), "{field}");
        }
        let order: Vec<usize> = ["    lit:", "    shade:", "    rim:", "    light:", "    low:"]
            .iter()
            .map(|field| clouds.find(field).expect(field))
            .collect();
        assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
    }

    #[test]
    fn a_cloud_is_lit_from_overhead_as_the_light_changes_hands() {
        // The sun's light by day and the moon's by night lean a cloud's
        // lit side all the way over; between them, as one goes out and the
        // other comes on, there is none to lean it.
        let at = |time: f32| CloudLook::at(&super::super::sky_at(time)).light.w;
        assert_eq!(at(super::super::DAY_SECS * 0.5), 1.0);
        let mut least = 1.0f32;
        let mut time = 0.0;
        while time < super::super::CYCLE_SECS {
            let lean = at(time);
            assert!((0.0..=1.0).contains(&lean), "{lean} at {time}");
            least = least.min(lean);
            time += 1.0;
        }
        assert!(least < 0.05, "{least}");
    }

    #[test]
    fn the_haze_is_a_thin_line_along_the_horizon_and_the_wisps_begin_over_it() {
        // Hajun, 2026-12-02: "the white part near the horizon is too thick
        // and too early". Under four degrees of it, where it was six; and
        // the wisps of high cloud, which are white by day, not until four
        // degrees up, clear of it.
        assert!(HAZE_REACH > 0.02 && HAZE_REACH < 0.07, "{HAZE_REACH}");
        let source = include_str!("dome.wgsl");
        assert!(source.contains("if up > 0.07 && dome.cirrus.a > 0.0 {"));
        assert!(source.contains("* smoothstep(0.07, 0.36, up) * dome.cirrus.a;"));
        assert!(0.07 > HAZE_REACH);
    }

    #[test]
    fn the_sky_s_shaders_use_no_word_wgsl_keeps_for_itself() {
        // A few of the words WGSL reserves that read like names (naga does
        // not mind them all; a phone's driver may).
        for source in [include_str!("dome.wgsl"), include_str!("clouds.wgsl"), include_str!("stars.wgsl")] {
            for word in [
                "from",
                "filter",
                "target",
                "final",
                "pass",
                "smooth",
                "common",
                "active",
                "partition",
                "patch",
                "of",
                "where",
                "with",
                "mod",
                "set",
                "get",
                "type",
                "ref",
                "move",
                "shared",
                "static",
                "precise",
                "layout",
                "inline",
                "match",
                "new",
                "use",
                "self",
                "super",
                "this",
            ] {
                for kind in ["let", "var"] {
                    assert!(!source.contains(&format!("{kind} {word}:")), "{word}");
                    assert!(!source.contains(&format!("{kind} {word} =")), "{word}");
                }
            }
        }
    }
}
