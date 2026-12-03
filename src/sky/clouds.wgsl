// The clouds (`sky::dome::Clouds`): every one of them in one mesh, hung
// round the camera, each a handful of flat round lobes drawn one over
// another (`sky/clouds.rs` has their shapes), as the clouds of a picture
// are drawn: a clean edge and a few flat colours.
//
// A lobe comes as eight corners, flat to the eye. The round is cut out of
// them here, and coloured by where in it each dot is and what the mesh says
// of the lobe:
// - the body's colour;
// - a thin crescent of a darker one along its foot where another lobe of
//   its cloud lies behind it, which is how a dome standing in front of
//   another is told from it;
// - a lighter patch high on it, toward the light's side;
// - and on a lobe of the cloud's foot, the cloud's underside: its lower
//   part cut off by a round much bigger than itself, a band of the colour
//   between along the top of that and the darkest under it, a thin wave of
//   the rim's colour across it and a sliver of it along its very edge (lit
//   pink from under at sunset; the cloud's darkest by day).
// A tail is the darkest colour with a sliver of the rim's along its foot,
// or all of the rim's. The far ones low over the horizon are all but one
// pale colour, and thin away into the haze.
//
// Every edge is a dot wide, by how quickly what it is measured in changes
// from one dot of the screen to the next: none of it is a texture, and no
// colour here fades into another but there.
//
// They drift round the sky by the frame's time alone, here, each at its
// own pace: nothing about them is sent from one frame to the next. And
// they are laid out furthest first, each from its foot up (`clouds::build`),
// which round a camera in the middle of them is the order they are drawn
// in from anywhere.
//
// (Nothing here is raised to a power, and nothing made one long but by
// dividing by its length or a little: what a phone's GPU makes of a power
// of nothing or of the length-one of what has no length is no number at
// all, which it draws black. `dome.rs` has a test that reads this for it.)

#import bevy_pbr::mesh_view_bindings::{globals, view}

struct Clouds {
    // Each colour is the square root of the linear colour, mixed as the eye
    // sees and squared at the end.
    // The body of a cloud.
    body: vec4<f32>,
    // Its underside.
    shade: vec4<f32>,
    // The sliver along the edge of its underside, and the wave across it.
    rim: vec4<f32>,
    // The one colour the far ones all but are.
    far: vec4<f32>,
    // The way to the light; in `w`, how much of it there is, from 0 to 1.
    light: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> clouds: Clouds;

// How big the rounds are that cut a lobe's foot into its bands, in so many
// of the lobe's own size: at 1 a band would wrap half way up the lobe's
// sides, and the bigger, the flatter it lies along the foot. The
// underside's, the sliver's along its edge, the wave's lower side (its
// upper is the underside's, so that it comes to a point at either end), and
// the crescent's under a dome that stands in front of another.
const UNDER_ROUND: f32 = 1.7;
const SLIVER_ROUND: f32 = 1.3;
const WAVE_ROUND: f32 = 1.05;
const CREASE_ROUND: f32 = 1.12;
// How thick that crescent is at its thickest, in the lobe's reaches.
const CREASE: f32 = 0.085;
// Where the underside has a band of the colour between along its top, how
// much of it is the darkest colour.
const DEEP: f32 = 0.62;
// How much lighter than the body the patch high on a lobe is: so much of
// the way to white.
const SHEEN: f32 = 0.14;

struct VertexIn {
    @location(0) position: vec3<f32>,
    // xy: where in its lobe this corner is, across and up, 1 at the lobe's
    // edge. z: what the lobe is, 0 of the body, 1 a tail.
    @location(1) lobe: vec3<f32>,
    // x: how many times round the sky its cloud drifts in an hour. y: the
    // lobe's own number, from 0 to 1.
    @location(2) uv: vec2<f32>,
    // x: whether another lobe of the body lies behind this corner, 1, or
    // only sky, 0. y: how big the lighter patch on it is, 0 for none. z:
    // how much of its foot is the cloud's underside, in its reaches, 0 for
    // none. w: how thick the sliver of the rim's colour is, in its reaches
    // (on a tail, 2 for all of it).
    @location(4) told: vec4<f32>,
    // r: how brightly its cloud is lit beside the rest, about 1. g: how far
    // off it is, from 0 to 1. b: whether its underside has a band of the
    // colour between, 1, or none, 0. a: how solid it is.
    @location(5) colour: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) lobe: vec3<f32>,
    @location(1) told: vec4<f32>,
    @location(2) colour: vec4<f32>,
    // x: the lobe's own number. y: which side of its cloud the light is on
    // as the eye sees it, from -1, the left, to 1. z: how high in the sky
    // this is, as the sine of it.
    @location(3) more: vec3<f32>,
}

@vertex
fn vertex(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    // Round the sky, a whole number of times an hour: the frame's time goes
    // back to nothing every hour, and the clouds are then where they were.
    let turn = in.uv.x * globals.time * (6.2831853 / 3600.0);
    let c = cos(turn);
    let s = sin(turn);
    let at = vec3<f32>(c * in.position.x - s * in.position.z, in.position.y, s * in.position.x + c * in.position.z);
    // Round the camera, wherever it is; and behind everything in the world,
    // just in front of the sky itself.
    let clip = view.clip_from_world * vec4<f32>(view.world_position + at, 1.0);
    out.position = vec4<f32>(clip.xy, clip.w * 0.0000002, clip.w);
    out.lobe = in.lobe;
    out.told = in.told;
    out.colour = in.colour;
    // The light's side: to the eye's right of the way to the cloud, or to
    // its left. (Divided by its length or a little, the way to it level
    // with the ground: overhead it has none.)
    let level = at.xz / max(length(at.xz), 0.001);
    let side = (level.x * clouds.light.z - level.y * clouds.light.x) * clouds.light.w;
    out.more = vec3<f32>(in.uv.y, side, at.y / max(length(at), 0.001));
    return out;
}

// How much of a dot of the screen is over an edge, `over` being how far
// over it the dot's middle is, in any measure: the edge is a dot wide.
fn covered(over: f32) -> f32 {
    return clamp(over / max(fwidth(over), 0.000001) + 0.5, 0.0, 1.0);
}

// How far out of a round a dot of a lobe is: a round `rounder` times the
// lobe's size, standing so much higher than the lobe that what of the lobe
// is left under it is a crescent along its foot, `depth` of its reaches
// thick in the middle and coming to a point at either end. Over nothing in
// that crescent. `aside`: how far to one side the round stands.
fn under_a_round(place: vec2<f32>, depth: f32, rounder: f32, aside: f32) -> f32 {
    return length(place - vec2<f32>(aside, rounder - 1.0 + depth)) - rounder;
}

@fragment
fn fragment(in: VertexOut) -> @location(0) vec4<f32> {
    let place = in.lobe.xy;
    let number = in.more.x;
    let side = in.more.y;
    let behind = in.told.x;
    let shine = in.told.y;
    let under = in.told.z;
    let rim = in.told.w;

    // The round itself, cut out of the lobe's eight corners.
    let inside = covered(1.0 - length(place));

    let body = clouds.body.rgb;
    let dark = clouds.shade.rgb;
    let between = mix(body, dark, 0.5);
    let lighter = body + (vec3<f32>(1.0) - body) * SHEEN;

    // A lobe of the body. Standing in front of another, a thin crescent
    // along its foot.
    var colour = body;
    let crease = covered(under_a_round(place, CREASE * behind, CREASE_ROUND, 0.0)) * step(0.02, behind);
    colour = mix(colour, between, crease);
    // A lighter patch high on it, a flat oval, toward the light's side.
    let sheen_at = vec2<f32>(-0.22 + side * 0.25 + (number - 0.5) * 0.24, 0.5 + (number - 0.5) * 0.1);
    let sheen_size = vec2<f32>(0.36, 0.13) * max(shine, 0.001);
    let sheen = covered(1.0 - length((place - sheen_at) / sheen_size)) * step(0.001, shine);
    colour = mix(colour, lighter, sheen);
    // The cloud's underside, on a lobe of its foot: the colour between, and
    // under that the darkest (all of it the darkest where it has no band).
    let footed = step(0.001, under);
    let banded = step(0.5, in.colour.b);
    let low = covered(under_a_round(place, under, UNDER_ROUND, 0.0)) * footed;
    let deep = covered(under_a_round(place, under * mix(1.0, DEEP, banded), UNDER_ROUND, 0.0)) * footed;
    colour = mix(colour, between, low);
    colour = mix(colour, dark, deep);
    // Across the darkest, a thin wave of the rim's colour, a little to one
    // side or the other by the lobe's number; and along the very edge of
    // the lobe a sliver of it.
    let lean = (number - 0.5) * 0.9;
    let crest = under * 0.45;
    let wave = covered(under_a_round(place, crest, UNDER_ROUND, lean))
        * covered(-under_a_round(place, crest - rim * 1.6, WAVE_ROUND, lean * 1.3))
        * footed
        * banded;
    let sliver = covered(under_a_round(place, rim, SLIVER_ROUND, -side * 0.05)) * step(0.001, rim);
    colour = mix(colour, clouds.rim.rgb, max(wave, sliver));

    // A tail: the darkest colour, the rim's along its foot, or all of it.
    let lit_under = max(covered(length(place - vec2<f32>(0.0, rim)) - 1.0) * step(0.001, rim), step(1.5, rim));
    let tail = mix(dark, clouds.rim.rgb, lit_under);
    colour = mix(colour, tail, step(0.5, in.lobe.z));

    // The far ones all but one colour; and each cloud a shade of its own.
    colour = mix(colour, clouds.far.rgb, in.colour.g) * in.colour.r;
    let light = colour * colour;

    // Thinner down in the haze.
    let alpha = clamp(inside * in.colour.a * smoothstep(0.008, 0.055, in.more.z), 0.0, 1.0);
    return vec4<f32>(min(light, vec3<f32>(1.0)) * alpha, alpha);
}
