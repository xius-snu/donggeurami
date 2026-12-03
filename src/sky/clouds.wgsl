// The clouds (`sky::dome::Clouds`): every one of them in one mesh, hung
// round the camera, each ONE flat card facing the eye with a picture of a
// whole cloud on it (`sky/clouds.rs` has the picture and where they hang).
//
// The picture is read once for each dot drawn, and says four things of the
// cloud there: which way its surface faces, across the card and up it; how
// much light reaches it from above through the cloud; and how solid it is,
// which falls away softly round its edge and along its foot. From the first
// two and the way to the light a dot is one of a few soft tones between
// the cloud's colour in shade and its colour lit (which is how a painted
// cloud is shaded, and what the picture is made for: a soft step from tone
// to tone, not a smooth run); the thin edge of a cloud between the eye and
// the light shines; and the far ones low over the horizon take the colour
// of the sky they stand in.
//
// They drift round the sky by the frame's time alone, here, each at its
// own pace: nothing about them is sent from one frame to the next. And
// they are laid out furthest first (`clouds::build`), which round a camera
// in the middle of them is the order they are drawn in from anywhere.
//
// (Nothing here is raised to a power, and nothing made one long but by
// dividing by its length or a little: `RENDERING.md`, the black line up the
// phone's sky.)

#import bevy_pbr::mesh_view_bindings::{globals, view}

struct Clouds {
    // A colour here is the square root of the linear colour, mixed as the
    // eye sees and squared at the end, but `rim`, which is light.
    // The lit side; in `a`, how solid the clouds are at most.
    lit: vec4<f32>,
    // The side in shade.
    shade: vec4<f32>,
    // The light shining through a cloud's edge; in `a`, how strongly.
    rim: vec4<f32>,
    // The way to the light; in `a`, how strong it is, from 0 to 1: with
    // none (as the light goes over from the sun to the moon and back) a
    // cloud is lit from straight overhead, so that nothing on it jumps from
    // one side to the other.
    light: vec4<f32>,
    // The sky low down, which the far clouds fade into; in `a`, how far.
    low: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> clouds: Clouds;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var cards: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var cards_sampler: sampler;

// How many tones a cloud is shaded in between its darkest and its lightest,
// and how much of the way from one to the next is the soft step between
// them (the rest is flat).
const TONES: f32 = 3.0;
const STEP_FROM: f32 = 0.16;
const STEP_TO: f32 = 0.84;
// How much of a cloud's light comes from in front of its card whatever
// the way to the light, and how much more as the light is square to it.
const FRONT: f32 = 0.3;
const FRONT_MORE: f32 = 0.45;
// How much of the picture's lumps and hollows is shaded: all of it, and a
// cloud is a cauliflower, every hollow a dark dimple; less, and it is the
// soft heap it is painted as, its broad shape lit and its lumps only hinted.
const RELIEF: f32 = 0.55;

struct VertexIn {
    @location(0) position: vec3<f32>,
    // The way across the card's picture, in the world.
    @location(1) across: vec3<f32>,
    // Where on the picture this is.
    @location(2) uv: vec2<f32>,
    // The way up the card's picture, in the world; in `w`, which side of
    // the card the eye is on: 1 or -1 times `across` crossed with this.
    @location(4) up: vec4<f32>,
    // r: how brightly this cloud is lit beside the rest, about 1. g: how
    // far off it is, from 0 to 1. b: how solid it is at most. a: how many
    // times round the sky it drifts in an hour.
    @location(5) told: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // The way to the light as the card's picture has it: across it, up it,
    // and out of it toward the eye.
    @location(1) light: vec3<f32>,
    // r, g, b: as the corner was told. a: how high in the sky this is, as
    // the sine of it.
    @location(2) told: vec4<f32>,
    // How nearly the eye looks toward the light here, from 0 to 1.
    @location(3) through: f32,
}

@vertex
fn vertex(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    // Round the sky, a whole number of times an hour: the frame's time goes
    // back to nothing every hour, and the clouds are then where they were.
    let turn = in.told.a * globals.time * (6.2831853 / 3600.0);
    let c = cos(turn);
    let s = sin(turn);
    let at = vec3<f32>(c * in.position.x - s * in.position.z, in.position.y, s * in.position.x + c * in.position.z);
    let across = vec3<f32>(c * in.across.x - s * in.across.z, in.across.y, s * in.across.x + c * in.across.z);
    let up = vec3<f32>(c * in.up.x - s * in.up.z, in.up.y, s * in.up.x + c * in.up.z);
    let out_of = cross(across, up) * in.up.w;
    // The way to the light as the picture has it, which is the same all
    // over a card: across it and up it as they are, and out of it toward
    // the eye always, more so the more the light is in front of the card
    // or behind it. (As it is, a cloud between the eye and the sun is a
    // grey shape with a bright edge, which is how it is and not how a
    // cloud is painted: a painted one is white on top and shaded under
    // wherever in the sky it hangs, and leans its light to the sun's side.)
    let to_light = mix(vec3<f32>(0.0, 1.0, 0.0), clouds.light.xyz, clouds.light.w);
    out.light = vec3<f32>(dot(to_light, across), dot(to_light, up), FRONT + FRONT_MORE * abs(dot(to_light, out_of)));
    // (A cloud is never nearer than a long way off: this has a length.)
    let far_off = max(length(at), 0.001);
    out.through = max(dot(at, clouds.light.xyz) / far_off, 0.0) * clouds.light.w;
    out.told = vec4<f32>(in.told.rgb, at.y / far_off);
    out.uv = in.uv;
    // Round the camera, wherever it is; and behind everything in the world,
    // just in front of the sky itself.
    let clip = view.clip_from_world * vec4<f32>(view.world_position + at, 1.0);
    out.position = vec4<f32>(clip.xy, clip.w * 0.0000002, clip.w);
    return out;
}

@fragment
fn fragment(in: VertexOut) -> @location(0) vec4<f32> {
    // The one reading of the picture.
    let card = textureSample(cards, cards_sampler, in.uv);
    // Which way the cloud faces here: across and up as the picture has
    // them (128 of 255 is square to the eye), and toward the eye what is
    // left of one long, near enough (its own square root, without one).
    let fx = (card.r * 2.007874 - 1.007874) * RELIEF;
    let fy = (card.g * 2.007874 - 1.007874) * RELIEF;
    let sideways = fx * fx + fy * fy;
    let fz = max(1.0 - sideways * (0.5 + 0.125 * sideways), 0.0);

    // Lit from the light's side and from above, in a few soft tones.
    let toward = (fx * in.light.x + fy * in.light.y + fz * in.light.z) * 0.5 + 0.5;
    let lift = toward * 0.5 + card.b * 0.62 - 0.1;
    let level = smoothstep(0.1, 0.92, lift) * TONES;
    let whole = floor(level);
    let tone = clamp((whole + smoothstep(STEP_FROM, STEP_TO, level - whole)) / TONES, 0.0, 1.0);
    var colour = mix(clouds.shade.rgb, clouds.lit.rgb, tone) * in.told.r;
    colour = mix(colour, clouds.low.rgb, in.told.g * clouds.low.a);
    var light = colour * colour;

    // The edge between the eye and the light shines, where the cloud is
    // thin and where its surface turns away: only near the light, within a
    // hand or two's breadth of it (wider, every cloud on the sun's side of
    // the sky has a bright shell).
    // (Mostly where it turns away, which is a broad soft band: all along
    // the thin edge, it is a bright line drawn round the cloud.)
    let thin = 1.0 - smoothstep(0.3, 0.95, card.a);
    let through_2 = in.through * in.through;
    let through_4 = through_2 * through_2;
    light += clouds.rim.rgb * (((1.0 - fz) * 0.9 + thin * 0.18) * through_4 * through_4 * clouds.rim.a);

    // As solid as the picture says, and thinner down in the haze.
    let alpha = clamp(card.a * in.told.b * clouds.lit.a * smoothstep(0.008, 0.055, in.told.a), 0.0, 1.0);
    return vec4<f32>(min(light, vec3<f32>(1.0)) * alpha, alpha);
}
