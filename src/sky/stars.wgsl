// The stars (`sky::dome::Stars`): every one of them in one mesh, a small
// square each, hung round the camera and facing it, drawn as a soft point
// of light added to the sky behind it; the few biggest with a glint.
//
// They turn slowly through the night, twinkle each to a beat of its own by
// the frame's time, thin out into the haze toward the horizon, and are put
// out where the moon is, which is drawn with the sky behind them.

#import bevy_pbr::mesh_view_bindings::{globals, view}

struct Stars {
    // x, y: the cosine and sine of how far the stars have turned. z: how
    // bright they are, from 0, out, to 1.
    turn: vec4<f32>,
    // The way to the moon; in `w`, the cosine of how far round it no star
    // shows, or 2 while it is down.
    moon: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> stars: Stars;

struct VertexIn {
    @location(0) position: vec3<f32>,
    // Where in its square this corner is, each way from -1 to 1.
    @location(2) uv: vec2<f32>,
    // The star's colour, as bright as it is; in `a`, its own beat, 0 to 1,
    // and whether it glints: over a half, it does.
    @location(5) colour: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) colour: vec4<f32>,
}

@vertex
fn vertex(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    let c = stars.turn.x;
    let s = stars.turn.y;
    let at = vec3<f32>(c * in.position.x - s * in.position.z, in.position.y, s * in.position.x + c * in.position.z);
    let way = normalize(at);
    // Behind everything in the world, and the clouds, just in front of the
    // sky itself.
    let clip = view.clip_from_world * vec4<f32>(view.world_position + at * 100.0, 1.0);
    out.position = vec4<f32>(clip.xy, clip.w * 0.0000001, clip.w);
    out.corner = in.uv;

    let beat = fract(in.colour.a * 2.0);
    let twinkle = 0.72 + 0.28 * sin(globals.time * (1.6 + 4.2 * beat) + beat * 60.0);
    let haze = smoothstep(0.03, 0.3, way.y);
    let by_moon = 1.0 - smoothstep(stars.moon.w - 0.004, stars.moon.w, dot(way, stars.moon.xyz));
    out.colour = vec4<f32>(in.colour.rgb * (twinkle * haze * by_moon * stars.turn.z), in.colour.a);
    return out;
}

@fragment
fn fragment(in: VertexOut) -> @location(0) vec4<f32> {
    let out_from = dot(in.corner, in.corner);
    var shine = exp(-out_from * 5.5);
    if in.colour.a > 0.5 {
        // A glint: four thin rays.
        let rays = abs(in.corner);
        shine += 0.6 * exp(-min(rays.x, rays.y) * 26.0) * max(1.0 - max(rays.x, rays.y), 0.0);
    }
    // Added to the sky behind it: the alpha of what is laid on is 0.
    return vec4<f32>(in.colour.rgb * shine, 0.0);
}
