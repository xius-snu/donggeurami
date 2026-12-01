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
//! - **The clouds** ([`Clouds`], `clouds.wgsl`) are heaps of soft balls on
//!   flat feet, each heap lit as one from the sun's or the moon's side,
//!   drifting round the sky; there or not as the settings' Graphics tab has
//!   them (`settings::Graphics::clouds`), being the costliest of the three.
//! - **The stars** ([`Stars`], `stars.wgsl`) are small squares that face the
//!   camera, each a point of light.
//!
//! All three are worked out round the camera in their shaders, by the
//! camera's own place, and moved by the frame's time: nothing of the sky is
//! moved, placed or sorted from one frame to the next, and what colours it
//! is written only as the time of day moves on ([`paint`]), a quarter of a
//! second at a time, which by day is the sun's way alone. The clouds are in
//! the mesh furthest first ([`clouds`]): seen from the middle of them, which
//! is where the camera always is, that is the order to draw them in from
//! anywhere.
//!
//! The sky's colours are the screen's own (`sky::Look`), drawn as they are,
//! as the plain sky was; only the haze goes through the camera's
//! tonemapping, being the world's. Like everything of `sky`, none of this
//! knows what platform it is on.

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::ClearColorConfig;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::shader::{Shader, ShaderRef};

use super::{SkyState, dir_from_elev_azim, hash01, lerp, noise};
use crate::ThirdPersonCamera;
use crate::settings::Graphics;

/// The three shaders, built into the game rather than loaded from `assets/`,
/// as the fountain's is.
const DOME_SHADER: Handle<Shader> = uuid_handle!("8d1c3e5a-7b42-4f0e-9a16-2c5d8e7f4a01");
const CLOUD_SHADER: Handle<Shader> = uuid_handle!("8d1c3e5a-7b42-4f0e-9a16-2c5d8e7f4a02");
const STAR_SHADER: Handle<Shader> = uuid_handle!("8d1c3e5a-7b42-4f0e-9a16-2c5d8e7f4a03");

/// How high over the horizon the haze reaches before the sky is its own
/// colour, as the sine of it: six degrees.
const HAZE_REACH: f32 = 0.105;
/// How far the stars turn from dusk to dawn, in radians: slowly enough not
/// to be seen moving, far enough that the night's end is not its beginning.
const STARS_TURN: f32 = 0.5;
/// How far round the moon no star shows, as so many times the moon's own
/// size (`dome.wgsl`, `MOON_RADIUS`).
const MOON_RADIUS: f32 = 0.036;
const MOON_CLEARS: f32 = 1.5;
/// The moon's face, a cool white.
const MOON: [f32; 3] = [0.93, 0.95, 1.0];

/// Where things sit among what is drawn see-through, furthest first: the
/// stars behind everything, then the clouds, then the world's own (the sea,
/// the fountain, a bubble over someone's head). Each is added to how far off
/// Bevy takes a thing to be (`Material::depth_bias`), which for these two,
/// that stand at the middle of the world for all Bevy knows, would be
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
            cirrus: seen(look.cirrus).extend(look.wisps),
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

/// The clouds (`clouds.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct Clouds {
    #[uniform(0)]
    look: CloudLook,
    #[texture(1)]
    #[sampler(2)]
    sheets: Handle<Image>,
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
            light: sky.key_dir.extend(0.0),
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
        sheets: sheets.clone(),
    });
    let cloud = clouds_made.add(Clouds {
        look: CloudLook::at(&state),
        sheets,
    });
    let star = stars_made.add(Stars { look: StarLook::at(&state) });
    let (cloud_mesh, star_mesh) = (clouds(), stars());
    // (Said once, for a phone's log: that the sky was made, and how big.)
    info!(
        "the sky is hung: clouds of {} corners, {} stars",
        cloud_mesh.count_vertices(),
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

/// One ball of a cloud, where the cloud is hung: its middle, and how far it
/// reaches along the cloud, up, and toward the eye.
#[derive(Clone, Copy, Debug)]
struct Puff {
    middle: Vec3,
    reach: Vec3,
    /// How wide its soft edge is: how squarely a point of it has to face
    /// the eye to be all there (at 0.38, the outer twelfth of it is soft;
    /// at 0.62, tried first, the outer fifth, and a cloud was a bunch of
    /// bubbles, each seen through the next).
    soft: f32,
}

/// A cloud: where its foot hangs and how far out, what it is made of, and
/// how it goes.
#[derive(Clone, Debug)]
struct Cloud {
    azimuth: f32,
    elevation: f32,
    distance: f32,
    puffs: Vec<Puff>,
    /// How far across it is, and how high its top is over its foot.
    width: f32,
    top: f32,
    /// How many times round the sky it drifts in an hour: a whole number,
    /// the frame's time going back to nothing every hour (`clouds.wgsl`).
    drift: f32,
    bright: f32,
    /// How far off it is, from 0 to 1: how much of the low sky's colour it
    /// takes.
    far: f32,
}

/// A heaped cloud, `width` across: a row of balls along its foot, the
/// middle ones bigger, more heaped on those, and a top on the biggest.
fn heaped(seed: u32, width: f32) -> (Vec<Puff>, f32) {
    let roll = |lane: u32| hash01(seed, 40 + lane);
    let along = 4 + (roll(0) * 3.0) as u32;
    let mut puffs = Vec::new();
    let mut top = 0.0f32;
    for i in 0..along {
        let share = (i as f32 + 0.5) / along as f32;
        let lane = 10 * (i + 1);
        // Tallest toward the middle of it.
        let swell = 1.0 - (2.0 * share - 1.0).powi(2) * 0.72;
        let reach = width / along as f32 * lerp(0.66, 0.86, roll(lane)) * (0.72 + 0.5 * swell);
        let x = (share - 0.5) * width * 0.88 + (roll(lane + 1) - 0.5) * reach * 0.3;
        let z = (roll(lane + 2) - 0.5) * reach * 0.5;
        let foot = Puff {
            middle: Vec3::new(x, reach * 0.4, z),
            reach: Vec3::new(reach, reach * 0.8, reach * 0.9),
            soft: 0.38,
        };
        top = top.max(foot.middle.y + foot.reach.y);
        puffs.push(foot);
        if swell > 0.45 {
            let upper = reach * lerp(0.6, 0.8, roll(lane + 3));
            let over = Puff {
                middle: Vec3::new(
                    x + (roll(lane + 4) - 0.5) * reach * 0.7,
                    foot.middle.y + reach * lerp(0.62, 0.8, roll(lane + 5)),
                    z + (roll(lane + 6) - 0.5) * reach * 0.4,
                ),
                reach: Vec3::new(upper, upper * 0.88, upper * 0.9),
                soft: 0.35,
            };
            top = top.max(over.middle.y + over.reach.y);
            puffs.push(over);
            if swell > 0.8 && roll(lane + 7) > 0.35 {
                let crown = upper * lerp(0.6, 0.75, roll(lane + 8));
                let tip = Puff {
                    middle: Vec3::new(
                        over.middle.x + (roll(lane + 9) - 0.5) * upper * 0.5,
                        over.middle.y + upper * 0.7,
                        over.middle.z,
                    ),
                    reach: Vec3::new(crown, crown * 0.9, crown * 0.9),
                    soft: 0.31,
                };
                top = top.max(tip.middle.y + tip.reach.y);
                puffs.push(tip);
            }
        }
    }
    (puffs, top)
}

/// Every cloud in the sky: banks of them far off along the horizon, and
/// heaps scattered over the sky up to half way to its top, each layer
/// drifting the same way, the nearer the quicker. None higher: a heap seen
/// from right underneath is a blot (tried, as flat scatters of balls), and
/// the top of the sky has the wisps and the stars.
fn sky_of_clouds() -> Vec<Cloud> {
    let mut all = Vec::new();
    let mut seed = 0;
    let mut layer = |count: u32, mut each: Box<dyn FnMut(u32, f32) -> Cloud>| {
        for i in 0..count {
            seed += 1;
            // Round the sky, none of a layer right behind another.
            let azimuth = (i as f32 + hash01(seed, 1) * 0.7) / count as f32 * std::f32::consts::TAU;
            all.push(each(seed, azimuth));
        }
    };
    // Far banks, their feet in the haze.
    layer(
        9,
        Box::new(|seed, azimuth| {
            let width = lerp(52.0, 84.0, hash01(seed, 2));
            let (puffs, top) = heaped(seed, width);
            Cloud {
                azimuth,
                elevation: lerp(2.6, 6.0, hash01(seed, 3)).to_radians(),
                distance: lerp(128.0, 138.0, hash01(seed, 4)),
                puffs,
                width,
                top,
                drift: 1.0,
                bright: lerp(0.94, 1.0, hash01(seed, 5)),
                far: lerp(0.3, 0.46, hash01(seed, 6)),
            }
        }),
    );
    // Heaps over the lower sky.
    layer(
        10,
        Box::new(|seed, azimuth| {
            let width = lerp(30.0, 50.0, hash01(seed, 2));
            let (puffs, top) = heaped(seed, width);
            Cloud {
                azimuth,
                elevation: lerp(10.0, 26.0, hash01(seed, 3)).to_radians(),
                distance: lerp(108.0, 120.0, hash01(seed, 4)),
                puffs,
                width,
                top,
                drift: 2.0,
                bright: lerp(0.95, 1.02, hash01(seed, 5)),
                far: lerp(0.1, 0.24, hash01(seed, 6)),
            }
        }),
    );
    // And a few smaller ones higher up, nearer.
    layer(
        6,
        Box::new(|seed, azimuth| {
            let width = lerp(20.0, 32.0, hash01(seed, 2));
            let (puffs, top) = heaped(seed, width);
            Cloud {
                azimuth,
                elevation: lerp(29.0, 44.0, hash01(seed, 3)).to_radians(),
                distance: lerp(90.0, 100.0, hash01(seed, 4)),
                puffs,
                width,
                top,
                drift: 3.0,
                bright: 1.0,
                far: 0.04,
            }
        }),
    );
    all
}

/// A ball of a cloud where it hangs in the sky, with what its corners are
/// told.
struct Hung {
    /// How far its middle is from the middle of the sky.
    out: f32,
    positions: Vec<[f32; 3]>,
    /// The way each corner of the ball faces; and the way the whole cloud
    /// faces there, taken as one long rounded shape, which the shader
    /// lights it by for the most part, so that a cloud is lit as one heap
    /// and not as so many balls, with, fourth, how near the outside of
    /// that shape the corner is.
    normals: Vec<[f32; 3]>,
    whole: Vec<[f32; 4]>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
}

/// Every ball of every cloud, hung, the furthest first.
fn hung_clouds() -> Vec<Hung> {
    let ball = Sphere::new(1.0).mesh().ico(2).expect("an icosphere");
    let Some(VertexAttributeValues::Float32x3(corners)) = ball.attribute(Mesh::ATTRIBUTE_POSITION) else {
        unreachable!("an icosphere has positions");
    };
    let mut hung = Vec::new();
    for cloud in sky_of_clouds() {
        // Where its foot hangs, and its own three ways: along it, up, and
        // away from the eye.
        // (Along, up and away as a right hand has them, so that a ball's
        // faces still face out of it: mirrored, every one would face in,
        // and none be drawn.)
        let foot = dir_from_elev_azim(cloud.elevation, cloud.azimuth) * cloud.distance;
        let along = Vec3::new(cloud.azimuth.sin(), 0.0, -cloud.azimuth.cos());
        let away = Vec3::new(cloud.azimuth.cos(), 0.0, cloud.azimuth.sin());
        let place = |local: Vec3| foot + along * local.x + Vec3::Y * local.y + away * local.z;
        for puff in &cloud.puffs {
            let mut ball = Hung {
                out: place(puff.middle).length(),
                positions: Vec::with_capacity(corners.len()),
                normals: Vec::with_capacity(corners.len()),
                whole: Vec::with_capacity(corners.len()),
                uvs: Vec::with_capacity(corners.len()),
                colours: Vec::with_capacity(corners.len()),
            };
            // The whole cloud as one long rounded shape, from a little way
            // up it: the way out of that at any point of it.
            let whole = Vec3::new(cloud.width * 0.5, cloud.top * 0.85, cloud.width * 0.2);
            for &corner in corners {
                let corner = Vec3::from(corner);
                // Nothing of a ball hangs under the cloud's foot: what
                // would is pressed flat against it, so that the cloud
                // stands on a flat foot, which from underneath is its dark
                // underside. (Faded out there instead, the first clouds
                // were hollow from below: arcs, the far side of each ball
                // not being drawn.)
                let mut local = puff.middle + corner * puff.reach;
                local.y = local.y.max(0.0);
                // A ball stretched is rounder across its long way.
                let facing = (corner / puff.reach).normalize();
                let from_its_middle = local - Vec3::Y * cloud.top * 0.25;
                let out_of_it = (from_its_middle / (whole * whole)).normalize_or(facing);
                // How near the outside of the whole cloud this is, from 0,
                // deep in it, to 1: only out there is a cloud thin enough
                // for light to shine through its edge.
                let outer = smoothstep(0.5, 1.0, (from_its_middle / whole).length());
                let hung = |way: Vec3| along * way.x + Vec3::Y * way.y + away * way.z;
                ball.positions.push(place(local).to_array());
                ball.normals.push(hung(facing).to_array());
                ball.whole.push(hung(out_of_it).extend(outer).to_array());
                ball.uvs.push([cloud.drift, local.y / cloud.top]);
                ball.colours.push([cloud.bright, cloud.far, puff.soft, 1.0]);
            }
            hung.push(ball);
        }
    }
    hung.sort_by(|a, b| b.out.total_cmp(&a.out));
    hung
}

/// Every cloud, in one mesh, the furthest ball first.
fn clouds() -> Mesh {
    let ball = Sphere::new(1.0).mesh().ico(2).expect("an icosphere");
    let Some(order) = ball.indices() else {
        unreachable!("an icosphere has indices");
    };
    let hung = hung_clouds();
    let corners: usize = hung.iter().map(|ball| ball.positions.len()).sum();
    let mut positions = Vec::with_capacity(corners);
    let mut normals = Vec::with_capacity(corners);
    let mut whole = Vec::with_capacity(corners);
    let mut uvs = Vec::with_capacity(corners);
    let mut colours = Vec::with_capacity(corners);
    let mut indices = Vec::with_capacity(order.len() * hung.len());
    for ball in hung {
        let first = positions.len() as u32;
        indices.extend(order.iter().map(|index| first + index as u32));
        positions.extend(ball.positions);
        normals.extend(ball.normals);
        whole.extend(ball.whole);
        uvs.extend(ball.uvs);
        colours.extend(ball.colours);
    }
    // (The way the whole cloud faces at each corner goes to the shader as
    // the mesh's tangents, which a cloud has no other use for.)
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, whole)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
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
    use super::*;

    #[test]
    fn the_clouds_are_one_mesh_the_furthest_ball_first() {
        let hung = hung_clouds();
        assert!(hung.len() > 150 && hung.len() < 400, "{} balls", hung.len());
        // Furthest first: drawn in that order from the middle of them, a
        // nearer ball is laid over a further.
        assert!(hung.windows(2).all(|pair| pair[0].out >= pair[1].out));
        let mesh = clouds();
        let ball = Sphere::new(1.0).mesh().ico(2).unwrap();
        assert_eq!(mesh.count_vertices(), hung.len() * ball.count_vertices());
        assert_eq!(
            mesh.indices().map(|indices| indices.len()),
            ball.indices().map(|indices| indices.len() * hung.len())
        );
        // Not so much that the sky is a tenth of what there is to draw.
        assert!(mesh.count_vertices() < 70_000, "{}", mesh.count_vertices());
    }

    #[test]
    fn every_cloud_hangs_over_the_horizon_and_clear_of_the_camera() {
        for cloud in sky_of_clouds() {
            assert!(cloud.elevation > 0.03, "a cloud's foot under the horizon");
            assert!(!cloud.puffs.is_empty() && cloud.top > 0.0);
            // Round the sky a whole number of times an hour, so that it is
            // where it was when the frame's time goes back to nothing.
            assert_eq!(cloud.drift.fract(), 0.0);
            assert!(cloud.drift >= 1.0);
        }
        for ball in hung_clouds() {
            for corner in &ball.positions {
                // Nothing of the sky comes near the camera in its middle.
                assert!(Vec3::from(*corner).length() > 40.0, "{corner:?}");
            }
            for normal in &ball.normals {
                assert!((Vec3::from(*normal).length() - 1.0).abs() < 1e-3);
            }
            for whole in &ball.whole {
                assert!((Vec4::from(*whole).truncate().length() - 1.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn every_ball_of_a_cloud_faces_out() {
        // Its faces wound as a ball's are, each facing the way its corners
        // do: what faces in is not drawn, and a ball hung mirrored was
        // none of it drawn (the first clouds of 2026-12-02, which were not
        // there).
        let ball = Sphere::new(1.0).mesh().ico(2).unwrap();
        let order: Vec<usize> = ball.indices().unwrap().iter().collect();
        for hung in hung_clouds().iter().step_by(7) {
            for face in order.chunks(3) {
                let [a, b, c] = [face[0], face[1], face[2]].map(|corner| Vec3::from(hung.positions[corner]));
                let facing = (b - a).cross(c - a);
                let out = Vec3::from(hung.normals[face[0]]) + Vec3::from(hung.normals[face[1]]) + Vec3::from(hung.normals[face[2]]);
                // (A face pressed flat against the cloud's foot still
                // faces down, as the foot of its ball did.)
                assert!(facing.dot(out) >= 0.0);
            }
        }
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
    }

    #[test]
    fn the_sky_s_shaders_use_no_word_wgsl_keeps_for_itself() {
        // A few of the words WGSL reserves that read like names (naga does
        // not mind them all; a phone's driver may).
        for source in [include_str!("dome.wgsl"), include_str!("clouds.wgsl"), include_str!("stars.wgsl")] {
            for word in ["from", "filter", "target", "final", "pass", "smooth", "common", "active", "partition"] {
                for kind in ["let", "var"] {
                    assert!(!source.contains(&format!("{kind} {word}:")), "{word}");
                    assert!(!source.contains(&format!("{kind} {word} =")), "{word}");
                }
            }
        }
    }
}
