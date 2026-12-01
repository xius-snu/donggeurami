// The clouds (`sky::dome::Clouds`): every one of them in one mesh, hung
// round the camera, each a heap of soft balls with a flat foot.
//
// A ball is solid where it faces the eye and thins to nothing round its
// edge, raggedly, so that a heap of them reads as one cloud with no ball's
// outline in it. A heap is lit as one shape for the most part (the mesh
// says which way the whole of it faces at every corner), bright on the
// side toward the sun or the moon and toward its top, in shade under it
// and away; and where the eye looks through the thin outside of it toward
// the light, that edge shines. The far ones low over the horizon take the
// colour of the sky they stand in.
//
// They drift round the sky by the frame's time alone, here, each at its
// own pace: nothing about them is sent from one frame to the next. And
// they are laid out furthest first (`dome::clouds`), which round a camera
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

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // x: how many times round the sky it drifts in an hour. y: how high in
    // its cloud this is, from 0 at the foot to 1 at the top.
    @location(2) uv: vec2<f32>,
    // The way the whole cloud faces here, taken as one rounded shape; in
    // `w`, how near the outside of that shape this is, from 0 to 1.
    @location(4) whole: vec4<f32>,
    // r: how bright this cloud is beside the rest. g: how far off it is,
    // from 0 to 1. b: how wide the soft edge of this ball is. a: nothing.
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

    // Solid in the middle, nothing at the edge. A cloud low in the sky,
    // seen from the side, thins out along its foot as well; one higher up
    // is seen from underneath, and its flat foot is its underside.
    let rough = ragged * 0.3 + fine * 0.12;
    var solid = smoothstep(0.03, in.colour.b, facing + rough);
    solid *= mix(smoothstep(0.0, 0.09, height + rough * 0.12), 1.0, smoothstep(0.1, 0.32, way.y));
    // Thinner down in the haze.
    solid *= smoothstep(0.008, 0.055, way.y);

    // Lit from the light's side and from above, the foot of it in shade.
    // Lit as one heap for the most part, and each ball of it a little as
    // a ball: each all as a ball, a cloud is a bunch of grapes.
    let whole = normalize(in.whole.xyz);
    let lit_from = normalize(mix(normal, whole, LIT_AS_ONE));
    let toward = dot(lit_from, clouds.light.xyz) * 0.5 + 0.5;
    let lift = toward * 0.62 + (lit_from.y * 0.5 + 0.5) * 0.14 + height * 0.42 - 0.14 + fine * 0.1;
    var colour = mix(clouds.shade.rgb, clouds.lit.rgb, smoothstep(0.08, 0.88, lift)) * in.colour.r;
    colour = mix(colour, clouds.low.rgb, in.colour.g * clouds.low.a);
    var light = colour * colour;

    // The edge between the eye and the light shines, where the cloud is
    // thin: round the outside of the whole of it, and not round each ball
    // in the heap.
    let through = max(dot(way, clouds.light.xyz), 0.0);
    let edge = 1.0 - facing;
    let outer = in.whole.w * in.whole.w;
    let through_2 = through * through;
    let through_4 = through_2 * through_2;
    light += clouds.rim.rgb * (edge * outer * through_4 * through_2 * through * clouds.rim.a);

    let alpha = clamp(solid * clouds.lit.a, 0.0, 1.0);
    return vec4<f32>(min(light, vec3<f32>(1.0)) * alpha, alpha);
}
