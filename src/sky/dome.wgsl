// The sky itself (`sky::dome::Dome`): one shape round the camera, behind
// everything, each dot of it coloured by the way it lies from the eye.
//
// From straight up down to the edge of the world: the sky's own blue,
// deepening upward from a lighter blue low down, which takes the sun's
// colour on the sun's side as it sets; wisps of high cloud sliding across,
// none of them low in the sky; at night the Milky Way; the moon and the
// sun, each a disc with a glow round it; and along the horizon a thin line
// of the haze the far world fades into, which is the world's own fog
// exactly, worked out here as Bevy works it out for anything a long way
// off, so that the far sea and the sky meet without a seam. Under the
// horizon, where a map has no sea, the same haze deepens into the void.
//
// The colours handed in are the screen's own, not light: the sky is not
// tonemapped, as the plain colour it was drawn in until 2026-12-02 was not.
// Only the haze is, being the world's.

#import bevy_pbr::mesh_view_bindings::{globals, lights, view}
#ifdef DISTANCE_FOG
#import bevy_pbr::mesh_view_bindings::fog
#endif
#ifdef TONEMAP_IN_SHADER
#import bevy_core_pipeline::tonemapping::tone_mapping
#endif

struct Dome {
    // Every colour but `haze` is the square root of the linear colour, to
    // be mixed as the eye sees and squared at the end.
    // Straight up; and in `a` how quickly the low sky gives way to it.
    zenith: vec4<f32>,
    // Low in the sky, away from the sun.
    low: vec4<f32>,
    // Low in the sky on the sun's side; and in `a` how far round and up
    // that reaches, from 0, not at all, to 1.
    sunward: vec4<f32>,
    // Far under the horizon.
    below: vec4<f32>,
    // The way to the sun, and in `w` how much of it is drawn.
    sun: vec4<f32>,
    // The sun's colour, linear; and in `a` how strong the glow round it is.
    sun_colour: vec4<f32>,
    // The way to the moon, and in `w` how much of it is drawn.
    moon: vec4<f32>,
    // Across the moon's face and up it, as it hangs; in the first `w`, how
    // strong the glow round it is.
    moon_right: vec4<f32>,
    moon_up: vec4<f32>,
    // The moon's colour, linear.
    moon_colour: vec4<f32>,
    // The wisps of high cloud; in `a`, how much of them there is.
    cirrus: vec4<f32>,
    // x: how bright the Milky Way is. y, z: the cosine and sine of how far
    // the stars have turned.
    night: vec4<f32>,
    // The way the sun's side lies, level with the ground, in `xy`; in `z`,
    // how hot the sun's disc is.
    side: vec4<f32>,
    // What the haze is where there is no fog to ask, as light; in `a`, how
    // high over the horizon the haze reaches, as the sine of it.
    haze: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> dome: Dome;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var sheets: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var sheets_sampler: sampler;

// How big the sun and the moon are, each from its middle to its edge, in
// radians: 2.4 and 2 degrees, some five times what they are in life.
const SUN_RADIUS: f32 = 0.042;
const MOON_RADIUS: f32 = 0.036;
// The Milky Way lies along the great circle square to this, among the
// stars, and these two lie in it.
const BAND: vec3<f32> = vec3<f32>(0.5145, 0.4287, -0.7426);
const BAND_ALONG: vec3<f32> = vec3<f32>(0.8220, 0.0, 0.5695);
const BAND_ACROSS: vec3<f32> = vec3<f32>(-0.2441, 0.9035, 0.3524);

struct VertexIn {
    @location(0) position: vec3<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) way: vec3<f32>,
}

@vertex
fn vertex(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    // Round the camera wherever it is, and as far off as anything can be:
    // on the far plane, which is 0 in Bevy's depth.
    let world = view.world_position + in.position * 100.0;
    let clip = view.clip_from_world * vec4<f32>(world, 1.0);
    out.position = vec4<f32>(clip.xy, 0.0, clip.w);
    out.way = in.position;
    return out;
}

// `glow` over `under`, as light laid on light: never past white, and all
// but their sum while both are faint.
fn glow_over(under: vec3<f32>, glow: vec3<f32>) -> vec3<f32> {
    return 1.0 - (1.0 - under) * exp(-glow);
}

@fragment
fn fragment(in: VertexOut) -> @location(0) vec4<f32> {
    let way = normalize(in.way);
    let up = way.y;
    let h = clamp(up, 0.0, 1.0);
    // A grain finer than the eye, so that so smooth a sky shows no steps.
    let grain = (fract(52.9829189 * fract(dot(in.position.xy, vec2<f32>(0.06711056, 0.00583715)))) - 0.5) / 255.0;

    // The wisps of high cloud lie on a sheet far overhead. How far off each
    // dot of it is, for the GPU to read the noise by, is worked out here,
    // before anything is decided, which is the one place it can be.
    let sheet = way.xz / (h + 0.14);
    let sheet_dx = dpdx(sheet);
    let sheet_dy = dpdy(sheet);

    // Far under the horizon there is only the void: under Bridge Wars'
    // islands, where it is most of the screen, a dot of it is no work.
    if up < -0.42 {
        let void_colour = dome.below.rgb + grain;
        return vec4<f32>(void_colour * void_colour, 1.0);
    }

    // The sky: its low colour, the sun's on the sun's side, and its own
    // overhead.
    // (Nothing here is raised to a power from under nothing, nor from
    // nothing itself: what that comes to is the GPU's to say, and a phone's
    // says it is no number at all, which it draws black. Right opposite the
    // light `around` is nothing but for rounding, and on Hajun's phone the
    // rounding put it a hair under: a black dotted line up the sky from the
    // horizon there, 2026-12-02.)
    let down = max(1.0 - h, 0.00001);
    let rise = 1.0 - pow(down, dome.zenith.a);
    let reach = dome.sunward.a;
    let level = way.xz / max(length(way.xz), 1e-4);
    let around = clamp(dot(level, dome.side.xy) * 0.5 + 0.5, 0.00001, 1.0);
    let toward = pow(around, mix(9.0, 1.3, reach)) * pow(down, mix(12.0, 3.2, reach));
    var colour = mix(dome.low.rgb, dome.zenith.rgb, rise);
    colour = mix(colour, dome.sunward.rgb, toward * min(reach * 5.0, 1.0));

    // The wisps, thin, and none low in the sky: not until four degrees up,
    // and all there only at twenty-one (by day they are white, and coming
    // down to the haze as they did until later on 2026-12-02 they made the
    // low sky, which is all of it there is on the screen as you walk about,
    // white). They slide a whole number of sheets an hour, the frame's time
    // going back to nothing every hour; and are read a little blurred, as
    // soft as they are.
    // One reading of the noise for them, its long streaks and its billows
    // together.
    if up > 0.07 && dome.cirrus.a > 0.0 {
        let hour = globals.time / 3600.0;
        let long_way = vec2<f32>(0.07, 0.13);
        let wisp = textureSampleGrad(sheets, sheets_sampler, sheet * long_way + hour * vec2<f32>(2.0, 0.0), sheet_dx * long_way * 3.0, sheet_dy * long_way * 3.0);
        let wisps = smoothstep(0.4, 0.95, wisp.b * 0.78 + wisp.a * 0.4) * smoothstep(0.07, 0.36, up) * dome.cirrus.a;
        colour = mix(colour, dome.cirrus.rgb, wisps);
    }
    var light = colour * colour;

    // The Milky Way, among the stars, which turn through the night.
    if dome.night.x > 0.0 && up > 0.0 {
        let stars = vec3<f32>(
            dome.night.y * way.x + dome.night.z * way.z,
            way.y,
            dome.night.y * way.z - dome.night.z * way.x,
        );
        let off = dot(stars, BAND);
        let along = vec2<f32>(dot(stars, BAND_ALONG), dot(stars, BAND_ACROSS));
        let broad = textureSampleLevel(sheets, sheets_sampler, along * 0.9, 1.0).a;
        let fine = textureSampleLevel(sheets, sheets_sampler, along * 2.6 + vec2<f32>(0.31, 0.17), 0.0).r;
        let dust = smoothstep(0.3, 0.95, broad * 0.75 + fine * 0.45);
        let band = exp(-off * off * 16.0) * (0.22 + 1.25 * dust) * dome.night.x;
        let tint = mix(vec3<f32>(0.34, 0.46, 0.95), vec3<f32>(0.78, 0.55, 0.92), fine);
        light = glow_over(light, tint * band * 0.2);
    }

    // The haze along the horizon: what the world's fog is at the end of
    // sight, the sun's glow in it as Bevy lays it in.
    if up < dome.haze.a {
        var far = dome.haze.rgb;
#ifdef DISTANCE_FOG
        far = fog.base_color.rgb;
        if fog.directional_light_color.a > 0.0 {
            var scattering = vec3<f32>(0.0);
            let count = lights.n_directional_lights;
            for (var i: u32 = 0u; i < count; i = i + 1u) {
                let to_light = lights.directional_lights[i].direction_to_light;
                let shine = pow(max(dot(way, to_light), 0.00001), fog.directional_light_exponent);
                scattering += shine * lights.directional_lights[i].color.rgb * view.exposure;
            }
            far += scattering * fog.directional_light_color.rgb * fog.directional_light_color.a;
        }
#endif
#ifdef TONEMAP_IN_SHADER
        far = tone_mapping(vec4<f32>(far, 1.0), view.color_grading).rgb;
#endif
        light = mix(far, light, smoothstep(0.0, dome.haze.a, up));
    }

    // The moon: a glow, and its face, shaded toward its edge and marked
    // with its seas; none of it under the horizon.
    let to_moon = dot(way, dome.moon.xyz);
    if dome.moon.w > 0.0 && to_moon > 0.5 {
        let from_middle = sqrt(max(2.0 - 2.0 * to_moon, 0.0));
        let risen = smoothstep(-0.012, 0.012, up) * dome.moon.w;
        let glow = (exp(-from_middle * 26.0) * 0.5 + exp(-from_middle * 5.5) * 0.13) * dome.moon_right.w * risen;
        light = glow_over(light, dome.moon_colour.rgb * glow);
        if from_middle < MOON_RADIUS * 1.1 {
            let face = vec2<f32>(dot(way, dome.moon_right.xyz), dot(way, dome.moon_up.xyz)) / MOON_RADIUS;
            let across = length(face);
            let seas = textureSampleLevel(sheets, sheets_sampler, face * 0.14 + vec2<f32>(0.42, 0.63), 0.0).r;
            let shade = (0.8 + 0.2 * sqrt(max(1.0 - across * across, 0.0))) * (1.0 - 0.3 * smoothstep(0.48, 0.74, seas));
            let disc = (1.0 - smoothstep(0.93, 1.0, across)) * risen;
            light = mix(light, dome.moon_colour.rgb * shade, disc);
        }
    }

    // The sun: its glow, wide and near, and its disc, none of it under the
    // horizon.
    let to_sun = dot(way, dome.sun.xyz);
    if dome.sun.w > 0.0 && to_sun > 0.2 {
        let from_middle = sqrt(max(2.0 - 2.0 * to_sun, 0.0));
        let risen = smoothstep(-0.012, 0.012, up) * dome.sun.w;
        let disc = 1.0 - smoothstep(SUN_RADIUS * 0.9, SUN_RADIUS * 1.06, from_middle);
        let glow = exp(-from_middle * 20.0) * 1.1 + exp(-from_middle * 4.0) * 0.3;
        light = glow_over(light, dome.sun_colour.rgb * (disc * dome.side.z + glow * dome.sun_colour.a) * risen);
    }

    // Under the horizon, the haze deepening into the void.
    light = mix(light, dome.below.rgb * dome.below.rgb, smoothstep(0.0, 0.42, -up));

    let shown = sqrt(max(light, vec3<f32>(0.0))) + grain;
    return vec4<f32>(shown * shown, 1.0);
}
