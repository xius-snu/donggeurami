// The fountain's moving water (`fountain::FlowingWater`): see-through, with a
// few broad, soft streaks of white running along it, a gentle swell passing
// down each. Each sheet of it is laid out with `uv.x` going round the
// fountain in streaks, one to each whole number, as many as fit round it at
// the width the sheet was made with (`fountain::lathe`), and `uv.y` along
// the way the water runs, in metres; the colour's alpha fades it in where it
// starts and out where it ends. The streaks move by the frame's time alone,
// so nothing is sent to the GPU from one frame to the next to keep them
// going. Since 2026-12-16 it runs down the town's water slides too (`slide`).
//
// Unlit: water spilling in the sun is mostly the light it throws back.
//
// As a phone draws it (`RENDERING.md`; since 2026-12-16, a test,
// `fountain`'s): nothing is raised to a power, nothing made a length of one
// with `normalize`, which a phone draws black where there is no length, and
// a root is taken only of what is kept over nothing. **The frame's time
// comes round to nothing again every hour** (`globals.time`): it is taken
// once, as its share of the hour, and a swell passes down a streak a whole
// number of times in an hour, so that nothing jumps as the hour turns.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
}
#ifdef TONEMAP_IN_SHADER
#import bevy_core_pipeline::tonemapping::tone_mapping
#endif

struct FlowingWater {
    // The water between the streaks, and in `a` how solid it is.
    tint: vec4<f32>,
    // The streaks, and in `a` how solid they are at most.
    streak: vec4<f32>,
    // x: how fast the water runs, in metres a second. y: how far apart the
    // swells passing down a streak are, in metres. z: how wide a streak is, as
    // a share of the room it has. w: nothing.
    flow: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> water: FlowingWater;

// How many seconds there are in the hour the frame's time comes round in.
const AN_HOUR: f32 = 3600.0;

// A number from 0 to 1 that looks nothing like `n`, and is the same for it
// every time.
fn scatter(n: f32) -> f32 {
    return fract(sin(n * 91.345 + 47.853) * 43758.547);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
#ifdef VERTEX_UVS_A
    let uv = in.uv;
#else
    let uv = vec2<f32>(0.0);
#endif
    let hour = globals.time / AN_HOUR;
    let lane = floor(uv.x);
    let one = scatter(lane);
    let two = scatter(lane + 31.0);
    // Each streak's swells are spaced and run at a speed of their own, so that
    // no two streaks keep step: so many swells pass a point of it an hour, a
    // whole number of them.
    let apart = water.flow.y * (0.75 + 0.5 * one);
    let speed = water.flow.x * (0.85 + 0.3 * two);
    let passing = fract(floor(speed / apart * AN_HOUR + 0.5) * hour);
    let along = uv.y / apart - passing + one * 7.0;
    let swell = 0.5 + 0.5 * sin(along * 6.2831853);
    // 0 down the middle of the streak, 1 at either side of it, and softly
    // brighter toward the middle.
    let across = abs(fract(uv.x) - 0.5) * 2.0;
    let width = water.flow.z * (0.75 + 0.5 * two);
    let core = 1.0 - smoothstep(0.0, width, across);
    let streak = core * (0.45 + 0.55 * swell) * (0.7 + 0.3 * one);
    var color = mix(water.tint, water.streak, streak);
    // Looked at along it rather than through it, a sheet of water is more
    // solid, which shows its shape.
    let to_eye = view.world_position.xyz - in.world_position.xyz;
    let facing = in.world_normal;
    let lengths = sqrt(max(dot(to_eye, to_eye) * dot(facing, facing), 1e-12));
    let glance = 1.0 - min(abs(dot(facing, to_eye)) / lengths, 1.0);
    color.a = min(color.a * (1.0 + 1.5 * glance * glance), 1.0);
#ifdef VERTEX_COLORS
    color.a = color.a * in.color.a;
#endif
#ifdef TONEMAP_IN_SHADER
    color = tone_mapping(color, view.color_grading);
#endif
    return color;
}
