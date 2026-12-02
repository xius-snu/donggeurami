// The clouds (`sky::dome::Clouds`): every one of them in one mesh, hung
// round the camera, each a heap of soft balls (`sky/clouds.rs` has their
// shapes).
//
// A ball is solid where it faces the eye and thins to nothing round its
// edge, raggedly: a little way in where it lies among the others of its
// cloud, so that the heap keeps its billows, and a long way in where there
// is only sky behind it, so that the whole cloud's edge fades away into
// the sky (the mesh says which at every corner: a cloud is only ever seen
// from the one side, the camera being in the middle of the sky). A heap is
// lit as one shape for the most part (the mesh says which way the whole of
// it faces at every corner), bright on the side toward the sun or the moon
// and toward its top, in shade under it and away; each billow of it a
// little lighter on top and darker under, and in the shade of the one in
// front of it (the mesh again, in how brightly each corner is lit); and
// where the eye looks through the thin outside of it toward the light,
// that edge shines. The far ones low over the horizon take the colour of
// the sky they stand in.
//
// They drift round the sky by the frame's time alone, here, each at its
// own pace: nothing about them is sent from one frame to the next. And
// they are laid out furthest first (`clouds::build`), which round a camera
// in the middle of them is the order they are drawn in from anywhere.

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
    // The way to the light.
    light: vec4<f32>,
    // The sky low down, which the far clouds fade into; in `a`, how far.
    low: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> clouds: Clouds;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var sheets: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var sheets_sampler: sampler;

// How much of the way a dot of a cloud is lit from is the whole cloud's and
// not its own ball's.
const LIT_AS_ONE: f32 = 0.8;
// How wide a ball's soft edge is where there is only sky behind it, the
// edge of the whole cloud: how squarely a point of it has to face the eye
// to be all there (at 0.75, the outer third of the ball is soft; among the
// others of its cloud it is the outer fifteenth, `clouds.rs`, `FIRM`).
const OUTER_SOFT: f32 = 0.75;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // x: how many times round the sky it drifts in an hour. y: how high in
    // its cloud this is, from 0 at the foot to 1 at the top.
    @location(2) uv: vec2<f32>,
    // The way the whole cloud faces here, taken as one rounded shape; in
    // `w`, how much of the edge of the whole cloud this is, as the eye sees
    // it: 1 with only sky behind it, 0 over another ball of its own cloud.
    @location(4) whole: vec4<f32>,
    // r: how brightly this is lit beside the rest, about 1: its cloud, the
    // top or the underside of its billow, the shade of a nearer one. g: how
    // far off its cloud is, from 0 to 1. b: how wide the soft edge of this
    // ball is among the others of its cloud. a: how solid it is at most.
    @location(5) colour: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) way: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // xy: where on the noise this is. z: how high in its cloud.
    @location(2) place: vec3<f32>,
    @location(3) colour: vec4<f32>,
    @location(4) whole: vec4<f32>,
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
    out.normal = vec3<f32>(c * in.normal.x - s * in.normal.z, in.normal.y, s * in.normal.x + c * in.normal.z);
    out.whole = vec4<f32>(c * in.whole.x - s * in.whole.z, in.whole.y, s * in.whole.x + c * in.whole.z, in.whole.w);
    out.way = at;
    // Round the camera, wherever it is; and behind everything in the world,
    // just in front of the sky itself.
    let clip = view.clip_from_world * vec4<f32>(view.world_position + at, 1.0);
    out.position = vec4<f32>(clip.xy, clip.w * 0.0000002, clip.w);
    // The noise goes with the cloud as it drifts.
    out.place = vec3<f32>(
        (in.position.x + in.position.z * 0.6) * 0.021,
        (in.position.y * 1.3 + in.position.z * 0.4) * 0.021,
        in.uv.y,
    );
    out.colour = in.colour;
    return out;
}

@fragment
fn fragment(in: VertexOut) -> @location(0) vec4<f32> {
    // One reading of the noise, two of its sheets: the broad one for a
    // ragged edge, the finer for the grain of the light on it.
    let noise = textureSample(sheets, sheets_sampler, in.place.xy);
    let ragged = noise.r - 0.5;
    let fine = noise.g - 0.5;
    let normal = normalize(in.normal);
    let way = normalize(in.way);
    let height = in.place.z;
    let facing = max(dot(normal, -way), 0.0);

    // Solid in the middle, nothing at the edge: soft a long way in where
    // this is the edge of the whole cloud, and more ragged there. A cloud
    // low in the sky, seen from the side, thins out along its foot as
    // well; one higher up is seen from underneath, and its flat foot is
    // its underside.
    let rough = ragged * 0.3 + fine * 0.12;
    let soft = mix(in.colour.b, max(in.colour.b, OUTER_SOFT), in.whole.w);
    // (Ragged only toward its edge: in the middle of a ball the noise would
    // wear holes in it, and what is behind it be seen through them.)
    let worn = rough * (1.0 + 1.2 * in.whole.w) * (1.0 - facing * facing);
    var solid = smoothstep(0.02, soft, facing + worn) * in.colour.a;
    solid *= mix(smoothstep(0.0, 0.09, height + rough * 0.12), 1.0, smoothstep(0.1, 0.32, way.y));
    // Thinner down in the haze.
    solid *= smoothstep(0.008, 0.055, way.y);

    // Lit from the light's side and from above, the foot of it in shade.
    // Lit as one heap for the most part, and each ball of it a little as
    // a ball: each all as a ball, a cloud is a bunch of grapes. What a
    // billow has of its own, its light top and dark underside and the
    // shade of the one in front, comes with the corner.
    // (Each made one long by dividing by its length or a little, and not
    // by `normalize`: between corners that face opposite ways the way
    // between them has no length, and what a GPU makes of that is its own
    // to say; a phone's makes no number of it, and draws that black.)
    let whole = in.whole.xyz / max(length(in.whole.xyz), 0.001);
    let leaning = mix(normal, whole, LIT_AS_ONE);
    let lit_from = leaning / max(length(leaning), 0.001);
    let toward = dot(lit_from, clouds.light.xyz) * 0.5 + 0.5;
    let lift = toward * 0.62 + (lit_from.y * 0.5 + 0.5) * 0.14 + height * 0.42 - 0.14 + fine * 0.1 + (in.colour.r - 1.0);
    var colour = mix(clouds.shade.rgb, clouds.lit.rgb, smoothstep(0.08, 0.88, lift));
    colour = mix(colour, clouds.low.rgb, in.colour.g * clouds.low.a);
    var light = colour * colour;

    // The edge between the eye and the light shines, where the cloud is
    // thin: round the outside of the whole of it, and not round each ball
    // in the heap; and only near the light, within a hand's breadth of it
    // (wider, with an edge as soft as this, every cloud on the sun's side
    // of the sky had a bright shell).
    let through = max(dot(way, clouds.light.xyz), 0.0);
    let edge = 1.0 - facing;
    let outer = in.whole.w * in.whole.w;
    let through_2 = through * through;
    let through_4 = through_2 * through_2;
    let through_8 = through_4 * through_4;
    light += clouds.rim.rgb * (edge * outer * through_8 * through_8 * clouds.rim.a);

    let alpha = clamp(solid * clouds.lit.a, 0.0, 1.0);
    return vec4<f32>(min(light, vec3<f32>(1.0)) * alpha, alpha);
}
