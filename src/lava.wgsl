// The lava of a map (`lava::Molten`): a dark crust broken into plates, the
// molten rock showing in the cracks between them, and where the lava is
// hottest the plates only islands in it. The plates wander a little, each
// its own way; the heat drifts across the lava in broad patches; and each
// plate's cracks glow to a slow beat of their own. All of it by where a dot
// is in the world and the frame's time alone: nothing is sent to the GPU
// from one frame to the next to keep it going, and it is the same lava
// whatever is drawn over it.
//
// Unlit, and as bright at night as by day: it is its own light. Solid, and
// drawn with the solid things.
//
// **For a phone** (`RENDERING.md`): no power of anything and nothing
// `normalize`d here; every root is of a sum of squares; the one thing
// divided by is a number handed in, and every `smoothstep` is between two
// numbers that differ. The plates' dice are whole-number arithmetic, which
// every GPU does alike, rather than the sine of a big number, which each
// does its own way.
//
// **The frame's time comes round to nothing again every hour**
// (`globals.time`, Bevy's `Time::wrap_period`). Everything here that moves
// turns a whole number of times in an hour (`turned`), so that nothing
// jumps as it does: the time is taken once, as its share of the hour, and
// never in seconds.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
}
#ifdef TONEMAP_IN_SHADER
#import bevy_core_pipeline::tonemapping::tone_mapping
#endif

struct Molten {
    // The crust, linear.
    crust: vec4<f32>,
    // The molten rock where it is coolest, at a crack's edge, linear and
    // as many times its colour as it is drawn bright.
    ember: vec4<f32>,
    // And where it is hottest, in the middle of one.
    glow: vec4<f32>,
    // x: how far across a plate is, in metres. y: how wide the cracks are
    // where the lava is coolest, as a share of a plate. z: where it is
    // hottest. w: how far a crack wavers from straight, in metres.
    shape: vec4<f32>,
    // x: how fast the plates wander. y: how fast the heat drifts. z: how
    // fast a plate's cracks beat. w: how much of their glow the beat
    // takes at its lowest, from 0 to 1.
    pace: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> molten: Molten;

const TURN: f32 = 6.2831853;
// How many turns an hour something makes that turns a radian a second.
const AN_HOUR: f32 = 572.95780;

// How far round something is, in radians, at `hour` of an hour (0 to 1),
// that turns at about `pace` radians a second: the whole number of turns
// an hour nearest that, so that it is where it began as the hour ends.
fn turned(pace: f32, hour: f32) -> f32 {
    return TURN * fract(floor(pace * AN_HOUR + 0.5) * hour);
}

// Two numbers from 0 to 1 that look nothing like `cell`, the same for it
// every time and on every GPU.
fn scatter(cell: vec2<i32>) -> vec2<f32> {
    var n: u32 = (bitcast<u32>(cell.x) * 1597334677u) ^ (bitcast<u32>(cell.y) * 3812015801u);
    n = (n ^ (n >> 16u)) * 2246822519u;
    n = (n ^ (n >> 13u)) * 3266489917u;
    n = n ^ (n >> 16u);
    let m: u32 = n * 1664525u + 1013904223u;
    return vec2<f32>(f32(n >> 8u), f32(m >> 8u)) * (1.0 / 16777216.0);
}

// The plates about `p`, a plate to a square, at `hour` of an hour, their
// middles wandering at about `pace`: how far `p` is from the nearest crack,
// in squares (nothing on one), and a number from 0 to 1 that is the
// plate's own.
fn plates(p: vec2<f32>, pace: f32, hour: f32) -> vec2<f32> {
    let corner = floor(p);
    let cell = vec2<i32>(corner);
    let within = p - corner;
    var nearest: f32 = 8.0;
    var second: f32 = 8.0;
    var own: f32 = 0.0;
    for (var j: i32 = -1; j <= 1; j = j + 1) {
        for (var i: i32 = -1; i <= 1; i = i + 1) {
            let beside = vec2<i32>(i, j);
            let dice = scatter(cell + beside);
            // The middle of each plate wanders about its square, at a pace
            // of its own each way, from where its dice began it.
            let about = vec2<f32>(turned(pace * (0.6 + 0.8 * dice.y), hour), turned(pace * (0.6 + 0.8 * dice.x), hour));
            let middle = vec2<f32>(beside) + 0.5 + 0.36 * sin(about + TURN * dice) - within;
            let apart = dot(middle, middle);
            if apart < nearest {
                second = nearest;
                nearest = apart;
                own = dice.x;
            } else if apart < second {
                second = apart;
            }
        }
    }
    return vec2<f32>(sqrt(second) - sqrt(nearest), own);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let at = in.world_position.xz;
    let hour = globals.time / 3600.0;
    // Where the lava is hottest just now: broad patches, drifting.
    let drift = turned(molten.pace.y, hour);
    let one = sin(at.x * 0.21 + drift + 1.7 * sin(at.y * 0.17 - turned(molten.pace.y * 0.6, hour)));
    let two = sin(at.y * 0.26 - turned(molten.pace.y * 0.8, hour) + 1.3 * sin(at.x * 0.29 + turned(molten.pace.y * 0.5, hour)));
    let heat = 0.5 + 0.25 * (one + two);
    // No plate has a ruler's edge: the cracks waver.
    let bent = at + molten.shape.w * vec2<f32>(sin(at.y * 1.3 + drift), sin(at.x * 1.1 - drift));
    let plate = plates(bent / molten.shape.x, molten.pace.x, hour);
    let width = max(mix(molten.shape.y, molten.shape.z, heat * heat), 0.02);
    let beat = 1.0 - molten.pace.w * (0.5 + 0.5 * sin(turned(molten.pace.z, hour) + plate.y * TURN));
    // 1 in the middle of a crack, nothing on the crust.
    let bare = (1.0 - smoothstep(0.0, width, plate.x)) * beat;
    // The crust: each plate a shade of its own, and a dull red toward its
    // edges, the heat under it showing through.
    let warm = (1.0 - smoothstep(0.0, width * 3.0 + 0.08, plate.x)) * (0.35 + 0.65 * heat);
    var color = molten.crust.rgb * (0.75 + 0.5 * plate.y) + molten.ember.rgb * (0.3 * warm);
    // The molten rock: a deep red at a crack's edge, its glow in the
    // middle.
    let hot = mix(molten.ember.rgb, molten.glow.rgb, smoothstep(0.3, 1.0, bare));
    color = mix(color, hot, smoothstep(0.0, 0.4, bare));
    var shown = vec4<f32>(color, 1.0);
#ifdef TONEMAP_IN_SHADER
    shown = tone_mapping(shown, view.color_grading);
#endif
    return shown;
}
