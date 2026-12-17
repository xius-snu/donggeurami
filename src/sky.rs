//! The sky, the light it throws, and the sea, round a day and a night of
//! twenty minutes: ten minutes of day, a minute and a half of sunset, seven
//! of night and a minute and a half of sunrise ([`CYCLE_SECS`]). Hajun had
//! the day and the night back on 2026-10-16, with the town's street lamps
//! lit through the night (`lamps`); from 2026-09-23 until then it was always
//! mid-morning, the sun standing still.
//!
//! Noon's light is the town's as Hajun chose it on 2026-10-13 ("Colour" in
//! `RENDERING.md`): the sun 45° up, the same sun, fill and ambient light. The
//! sun climbs to it quickly and stays near it for most of the day
//! ([`sun_way`]), so that most of the day is lit like that, and goes down
//! warm and orange. Through the night a moon crosses the sky, and stars come
//! out.
//!
//! **The sky is drawn by shaders of its own** (`dome`, since 2026-12-02;
//! Hajun: "make the sky more beautiful ... make the sky/clouds better, and
//! right now night feels too dark and undesirable"): a blue that deepens
//! upward over a pale horizon, the sun's colours spreading round the low sky
//! as it sets, lit clouds, wisps of high cloud, a moon with a face, and by
//! night a sky full of stars with the Milky Way across it. What it looks
//! like at each time of day is a [`Look`], a handful of the screen's own
//! colours, and the day goes from one to the next ([`look_at`]). Until then
//! it was one plain colour behind the world, with balls for the sun, the
//! moon, the stars and the clouds.
//!
//! **These looks are the sky Hajun liked** (the 4th: "i liked the sky color
//! right before this most recent change so if u changed sth about that
//! change it back"): for a day, the 3rd, APK 80 and 81, the sunset and the
//! sunrise were a picture's violet over pink with purple clouds, the low
//! sun's light a coral and the fill's a rose, and the wisps off; every
//! number here is as it was before that again (38c82bf), the clouds' too,
//! which are drawn another way since (`clouds`).
//!
//! **The far world fades into the sky** ([`haze`], since then): the camera
//! has Bevy's fog, thin enough that across the town it is hardly there and
//! thick enough that the sea is the sky's colour where the two meet; the
//! sky's own horizon is drawn as that same fog (`dome.wgsl`).
//!
//! **The night is light enough to play in** (since then): the moon's light,
//! the fill's and the ambient light are three and a half times what they
//! were (a fifth of the noon sky's on the ground, a seventeenth until
//! then), in the blue they were, and the dusk between the sun's light and
//! the moon's is no darker than the night. The low sun's light is a pale
//! gold until it is all but down, where it was a deep orange for the first
//! and last minute of every day.
//!
//! The day goes by the town's clock (`clock`), not by the game's time, as the
//! fountain's jet does, and online the town's clock is the server's: every
//! device is at the same time of day, so that everyone online in the town
//! sees the same sky. `RT_TIME_OF_DAY` stops it at one time, for trying
//! things out ([`Clock`]).
//!
//! The sun and the moon are one light ([`KeyLight`]), the sun's by day and
//! the moon's by night: one is always under the horizon, and its light out,
//! when the other is up. So the night costs no more light than the day, and
//! the day no more than it did when the sun stood still: two directional
//! lights, the key and the fill. The key casts shadows unless the settings'
//! Graphics tab says not ([`cast_shadows`], `settings::Graphics`, on as the
//! game comes since 2026-12-12, and off from 2026-10-03 until then).
//!
//! Nothing here is written to that has not changed: the sky is worked out
//! afresh [`STEP`] seconds at a time, and only what came out different from
//! the last time is set.

use std::f32::consts::PI;

use bevy::asset::RenderAssetUsages;
use bevy::light::{CascadeShadowConfigBuilder, NotShadowCaster};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::clock::TownClock;
use crate::island::Venue;
use crate::settings::Graphics;
use crate::{Player, ThirdPersonCamera, WATER_Y};

mod clouds;
mod dome;
mod first;
mod noise;

pub(crate) use first::DrawnFirst;

/// How long each part of the day is, in seconds. The day starts with the sun
/// already up, past sunrise.
pub(crate) const DAY_SECS: f32 = 600.0;
pub(crate) const SUNSET_SECS: f32 = 90.0;
pub(crate) const NIGHT_SECS: f32 = 420.0;
pub(crate) const SUNRISE_SECS: f32 = 90.0;
/// A whole day and night: twenty minutes.
pub(crate) const CYCLE_SECS: f32 = DAY_SECS + SUNSET_SECS + NIGHT_SECS + SUNRISE_SECS;
const SUNSET_END: f32 = DAY_SECS + SUNSET_SECS;
const NIGHT_END: f32 = SUNSET_END + NIGHT_SECS;
/// Noon: the light Hajun chose (2026-10-13), the sun 45 degrees up.
const NOON: f32 = DAY_SECS * 0.5;
/// Where it is always noon, whatever the town's clock says, for whoever
/// stands there (since 2026-11-18; Hajun: "for bridge race game, i think it
/// should always be day time cuz theres no light source"): Bridge Race's
/// islands, where nothing gives light at night (`lamps::SOURCES`) and the
/// planks were all but black on the void. Everywhere else the day goes by
/// the clock, and `RT_TIME_OF_DAY` stops it there, not here.
const ALWAYS_DAY: [Venue; 1] = [Venue::BridgeRace];
/// How often the sky is worked out again, in seconds of the day. In a step
/// the sun moves a sixteenth of a degree, an eightieth of its own width.
const STEP: f32 = 0.25;

/// How high the sun stands at noon, 45°: at noon each shadow reaches out
/// about as far as its caster is tall, and the light is as Hajun chose it on
/// 2026-10-13, when the sun stood there all day.
const SUN_ELEVATION_DEG: f32 = 45.0;
/// How high it is at the start and end of the day, as the sunrise turns into
/// the day and the day into the sunset.
const SUN_LOW_DEG: f32 = 16.0;
/// How far under the horizon the sun goes at the end of the sunset, and
/// comes up from at the start of the sunrise.
const SUN_DOWN_DEG: f32 = -8.0;
/// Where the sun is at noon, measured from +X towards +Z. From where the
/// camera starts, behind the player at +Z looking towards -Z, the light comes
/// over its right shoulder.
const SUN_AZIMUTH_DEG: f32 = 40.0;
/// How far round the sky the sun goes in the day, from the end of the
/// sunrise to the start of the sunset, and how much more in each of those.
const DAY_SWEEP_DEG: f32 = 150.0;
const TWILIGHT_SWEEP_DEG: f32 = 12.0;
/// How high the moon gets at midnight, and where it is then: across the sky
/// from where the sun is at noon. It rises as the night begins and is down as
/// it ends, under the horizon by this much.
const MOON_ELEVATION_DEG: f32 = 40.0;
const MOON_AZIMUTH_DEG: f32 = SUN_AZIMUTH_DEG + 180.0;
const MOON_DOWN_DEG: f32 = -6.0;

/// 7,000 lux until 2026-10-13, when the fill below was turned down: Hajun
/// found the whole world a greyish blue, "like a privacy screen filter".
const SUN_ILLUMINANCE: f32 = 7_800.0;
const SUN_COLOR: [f32; 3] = [1.0, 0.97, 0.90];
/// The sun's light low in the sky, at sunrise and sunset.
const SUN_LOW_COLOR: [f32; 3] = [1.0, 0.42, 0.16];
/// How high the sun is, as the sine of it, when its light is all that
/// orange, and when it is all its white: a degree up, and twenty-one. Until
/// 2026-12-02 it was all orange under seven degrees and not white until
/// twenty-nine, so that the first and last minute of every day, the sun
/// sixteen degrees up in a sky already blue, lit the town a deep orange;
/// now it is a pale gold then, and orange only as the sun touches the
/// horizon.
const WARM_UNDER: (f32, f32) = (0.02, 0.36);
/// Skylight from above and a little away from the sun, so the side of anything
/// facing away from it is a cool blue rather than black. Casts no shadows.
/// It was 3,600 lux until 2026-10-13: at half the sun, its blue cancelled the
/// sun's warmth on everything facing up, and the paving, the roads and the
/// roofs all came out a cool blue-grey. Now what faces up is lit a little
/// warm of white, and only what faces away from the sun is cool.
const FILL_ILLUMINANCE: f32 = 2_000.0;
const FILL_COLOR: [f32; 3] = [0.80, 0.90, 1.0];
/// The fill as the sun goes down, warm, and at night, a moonlit blue.
const FILL_LOW_COLOR: [f32; 3] = [1.0, 0.74, 0.55];
const FILL_NIGHT_COLOR: [f32; 3] = [0.42, 0.52, 0.80];
/// 340 until 2026-10-13: raised with the fill turned down, so that what
/// faces away from the sun is no darker than it was.
const AMBIENT_BRIGHTNESS: f32 = 445.0;
/// The night's light, the moon's, the fill's and the ambient light, in a
/// blue: on the ground a fifth of the noon sky's, which the screen shows
/// as about half as bright. Until 2026-12-02 they were 320, 130 and 55, a
/// seventeenth of noon's, chosen so that the street lamps' pools stood
/// out, and Hajun found it "too dark and undesirable". (1,000, 320 and
/// 150 were looked at beside these, and were the darker for nothing.) The
/// lamps still stand out, lighting the ground under them more brightly
/// than the noon sky does, and in a warm white on the night's blue.
const MOON_ILLUMINANCE: f32 = 1_300.0;
const MOON_COLOR: [f32; 3] = [0.62, 0.72, 1.0];
const NIGHT_FILL_ILLUMINANCE: f32 = 400.0;
const NIGHT_AMBIENT: f32 = 190.0;
const NIGHT_AMBIENT_COLOR: [f32; 3] = [0.34, 0.44, 0.78];
/// The ambient light with the sun gone and the moon not yet up, or down and
/// the sun not yet: the sky's own glow, enough that the dusk is no darker
/// than the night it goes into (at 170, the first time round, 2026-10-16,
/// the middle of the sunset came out darker than midnight); and how long
/// either side of the night it takes to come down to the night's and back.
const TWILIGHT_AMBIENT: f32 = 360.0;
const TWILIGHT_SECS: f32 = 60.0;
/// The ambient light as the sunset begins and as the sun touches the
/// horizon, its own light all but gone and the whole sky still bright:
/// 320 and 170 until 2026-12-02, which left the town a dark brown under a
/// bright sky (as 390 and 360, tried first that day, still did).
const GOLDEN_AMBIENT: f32 = 440.0;
const SUNSET_AMBIENT: f32 = 480.0;

/// How far off the lights stand, for Bevy, which goes only by the way they
/// point.
const LIGHT_DISTANCE: f32 = 48.0;

/// How brightly something unlit that stands in the world, the fountain's
/// running water, is drawn at night, as a share of how it is at noon: as if
/// lit by the street lamps round the fountain, about a sixth of the noon
/// sky's light on it, and a little brighter for being water. By day, as much
/// of it as the sky lights the ground with, against noon.
const UNLIT_AT_NIGHT: f32 = 0.3;

/// Whether the far world fades into the sky ([`haze`]). Off, the camera has
/// no fog, the sea ends in a hard edge where it meets the sky, and the
/// sky's horizon is the haze's colour all the same.
const HAZE: bool = true;
/// How thick the haze is: Bevy's fog that goes by the square of the way,
/// so that it is all but nothing near and comes in quickly far off. Across
/// the pond, 150 m, a two-hundredth of what is seen is haze; across the
/// whole town, 420 m, a thirtieth, which on something dark is a first
/// touch of blue; a kilometre out to sea, a fifth; and at the sea's far
/// edge, two and more, half and over. It needs no more: the haze is the
/// sky's own light, several times as bright as anything lit by it, and a
/// share of it goes a long way. A share of a tenth across the town, tried
/// in numbers first, would have put a blue veil over the far half of it.
const HAZE_DENSITY: f32 = 0.00045;
/// How tightly the sun's glow in the haze keeps to the sun's side: the
/// power the cosine of the way from it is raised to.
const HAZE_GLOW_TIGHT: f32 = 8.0;

/// What the sky looks like at one time of day: the colours `dome`'s shaders
/// draw it in. Each is the screen's own colour, as it is seen, but the
/// haze's, which is light: the world's fog is, and comes out on the screen
/// through the camera's tonemapping as everything in the world does. The
/// day goes from one of these to the next ([`look_at`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Look {
    /// The sky straight up, and how quickly the low sky gives way to it
    /// going up: the higher, the sooner.
    zenith: [f32; 3],
    steep: f32,
    /// The sky low down, away from the sun.
    low: [f32; 3],
    /// The low sky on the sun's side (by night the moon's), and how far
    /// round the sky and up it that reaches, from 0, nowhere, to 1.
    sunward: [f32; 3],
    reach: f32,
    /// Far under the horizon: what is under Bridge Wars' islands.
    below: [f32; 3],
    /// The haze along the horizon and over the far world, as light; what
    /// it comes out as on the screen is beside each. And how strongly the
    /// sun's own light glows in it on the sun's side, as a share of that
    /// light: none but while the sun is low, at either end of the day,
    /// since with any, every dot of the world drawn works the glow out
    /// (Bevy's fog does, a power for each of the two lights), and with none
    /// it does not.
    haze: [f32; 3],
    haze_glow: f32,
    /// The sun's disc, and how strong the glow round it is.
    sun: [f32; 3],
    sun_glow: f32,
    /// The clouds: their lit side, their side in shade, the light through
    /// their edges and how strongly it shines, and how solid they are.
    cloud: [f32; 3],
    cloud_shade: [f32; 3],
    cloud_rim: [f32; 3],
    cloud_shine: f32,
    cloud_solid: f32,
    /// The wisps of high cloud, and how much of them shows.
    cirrus: [f32; 3],
    wisps: f32,
}

/// The day, from soon after sunrise until the sun begins to go down. Under
/// the horizon it is the plain sky's colour of 2026-10-13, (0.55, 0.82,
/// 0.97), which Hajun chose and which Bridge Wars' islands stand over; and
/// the sky low down is that blue too, deepening overhead, with only a thin
/// line of pale haze along the horizon itself (`dome::HAZE_REACH`). (A
/// deeper blue all over, (0.40, 0.68, 1.0), he found "too blue" that day:
/// only the top of the sky, seldom on the screen, is deeper than that.)
///
/// The low sky was paler until later on 2026-12-02, (0.66, 0.86, 0.98) and
/// (0.80, 0.91, 0.98) on the sun's side, under a band of haze six degrees
/// high, and the wisps came down into it. Hajun, walking about with only a
/// little of the sky on the screen: "the white part near the horizon is too
/// thick and too early ... i only see a white sky so it seems foggy ... i
/// need the blue to extend a bit more before turning white".
const DAY: Look = Look {
    zenith: [0.31, 0.60, 0.95],
    steep: 2.4,
    low: [0.55, 0.82, 0.97],
    sunward: [0.68, 0.87, 0.98],
    reach: 0.3,
    below: [0.55, 0.82, 0.97],
    // On the screen (0.83, 0.92, 0.98).
    haze: [1.706, 3.922, 7.046],
    haze_glow: 0.0,
    sun: [1.0, 0.95, 0.78],
    sun_glow: 1.0,
    cloud: [1.0, 1.0, 1.0],
    cloud_shade: [0.64, 0.72, 0.87],
    cloud_rim: [1.0, 0.98, 0.92],
    cloud_shine: 1.0,
    cloud_solid: 0.97,
    cirrus: [1.0, 1.0, 1.0],
    wisps: 0.47,
};

/// As the sunset begins, the sun 16° up: gold coming into the sun's side,
/// the sky away from it still blue low down (a pale grey, (0.80, 0.82,
/// 0.88), until later on 2026-12-02: [`DAY`]).
const GOLDEN: Look = Look {
    zenith: [0.30, 0.52, 0.88],
    steep: 2.2,
    low: [0.66, 0.76, 0.90],
    sunward: [1.0, 0.86, 0.60],
    reach: 0.6,
    below: [0.62, 0.72, 0.86],
    // On the screen (0.96, 0.88, 0.76).
    haze: [4.679, 2.680, 1.200],
    haze_glow: 0.8,
    sun: [1.0, 0.82, 0.50],
    sun_glow: 1.4,
    cloud: [1.0, 0.93, 0.80],
    cloud_shade: [0.62, 0.62, 0.80],
    cloud_rim: [1.0, 0.90, 0.70],
    cloud_shine: 1.3,
    cloud_solid: 0.97,
    cirrus: [1.0, 0.92, 0.78],
    wisps: 0.6,
};

/// The sunset at its height, the sun a few degrees up: orange round the
/// sun's half of the sky, pink away from it, a violet blue overhead.
const SUNSET: Look = Look {
    zenith: [0.24, 0.34, 0.70],
    steep: 2.0,
    low: [0.86, 0.66, 0.70],
    sunward: [1.0, 0.58, 0.24],
    reach: 0.95,
    below: [0.50, 0.44, 0.62],
    // On the screen (0.98, 0.72, 0.52).
    haze: [4.103, 0.916, 0.186],
    haze_glow: 2.2,
    sun: [1.0, 0.46, 0.14],
    sun_glow: 1.8,
    cloud: [1.0, 0.74, 0.52],
    cloud_shade: [0.50, 0.38, 0.60],
    cloud_rim: [1.0, 0.80, 0.50],
    cloud_shine: 1.4,
    cloud_solid: 0.97,
    cirrus: [1.0, 0.70, 0.55],
    wisps: 0.75,
};

/// The sun just gone: its glow still on its side of the sky, the clouds
/// pink from underneath.
const AFTERGLOW: Look = Look {
    zenith: [0.14, 0.19, 0.50],
    steep: 1.9,
    low: [0.58, 0.42, 0.62],
    sunward: [1.0, 0.48, 0.30],
    reach: 0.7,
    below: [0.22, 0.20, 0.40],
    // On the screen (0.86, 0.52, 0.46).
    haze: [1.244, 0.307, 0.226],
    haze_glow: 0.0,
    sun: [1.0, 0.36, 0.10],
    sun_glow: 1.8,
    cloud: [0.92, 0.52, 0.50],
    cloud_shade: [0.30, 0.25, 0.48],
    cloud_rim: [1.0, 0.60, 0.45],
    cloud_shine: 1.0,
    cloud_solid: 0.95,
    cirrus: [0.95, 0.52, 0.55],
    wisps: 0.7,
};

/// The last of the dusk.
const DUSK: Look = Look {
    zenith: [0.06, 0.09, 0.28],
    steep: 1.8,
    low: [0.26, 0.24, 0.48],
    sunward: [0.62, 0.34, 0.42],
    reach: 0.4,
    below: [0.08, 0.09, 0.22],
    // On the screen (0.36, 0.28, 0.44).
    haze: [0.108, 0.063, 0.168],
    haze_glow: 0.0,
    sun: [1.0, 0.36, 0.10],
    sun_glow: 1.0,
    cloud: [0.46, 0.36, 0.52],
    cloud_shade: [0.14, 0.14, 0.30],
    cloud_rim: [0.80, 0.60, 0.70],
    cloud_shine: 0.6,
    cloud_solid: 0.92,
    cirrus: [0.50, 0.36, 0.50],
    wisps: 0.5,
};

/// The night as it begins and as it ends, the moon down: a deep blue, not
/// black (it was (0.015, 0.02, 0.055), all but black, until 2026-12-02).
const NIGHT: Look = Look {
    zenith: [0.025, 0.05, 0.16],
    steep: 1.8,
    low: [0.09, 0.15, 0.33],
    sunward: [0.09, 0.15, 0.33],
    reach: 0.0,
    below: [0.03, 0.05, 0.13],
    // On the screen (0.11, 0.17, 0.33).
    haze: [0.011, 0.023, 0.084],
    haze_glow: 0.0,
    sun: [1.0, 0.36, 0.10],
    sun_glow: 0.0,
    cloud: [0.28, 0.35, 0.54],
    cloud_shade: [0.10, 0.13, 0.27],
    cloud_rim: [0.70, 0.80, 1.0],
    cloud_shine: 0.8,
    cloud_solid: 0.9,
    cirrus: [0.30, 0.38, 0.60],
    wisps: 0.35,
};

/// The middle of the night, the moon high: its side of the sky a little
/// lighter, the clouds silvered.
const MOONLIT: Look = Look {
    zenith: [0.03, 0.065, 0.20],
    steep: 1.8,
    low: [0.11, 0.19, 0.40],
    sunward: [0.16, 0.26, 0.48],
    reach: 0.35,
    below: [0.03, 0.06, 0.15],
    // On the screen (0.13, 0.21, 0.40).
    haze: [0.014, 0.034, 0.130],
    haze_glow: 0.0,
    sun: [1.0, 0.36, 0.10],
    sun_glow: 0.0,
    cloud: [0.38, 0.46, 0.68],
    cloud_shade: [0.12, 0.16, 0.32],
    cloud_rim: [0.80, 0.88, 1.0],
    cloud_shine: 1.2,
    cloud_solid: 0.9,
    cirrus: [0.36, 0.45, 0.68],
    wisps: 0.4,
};

/// Before the dawn, the first rose on the sun's side.
const PREDAWN: Look = Look {
    zenith: [0.07, 0.10, 0.30],
    steep: 1.8,
    low: [0.30, 0.28, 0.50],
    sunward: [0.78, 0.44, 0.48],
    reach: 0.5,
    below: [0.09, 0.10, 0.24],
    // On the screen (0.36, 0.30, 0.46).
    haze: [0.109, 0.073, 0.188],
    haze_glow: 0.0,
    sun: [1.0, 0.50, 0.24],
    sun_glow: 1.0,
    cloud: [0.50, 0.40, 0.56],
    cloud_shade: [0.14, 0.15, 0.32],
    cloud_rim: [0.90, 0.64, 0.66],
    cloud_shine: 0.7,
    cloud_solid: 0.92,
    cirrus: [0.60, 0.42, 0.55],
    wisps: 0.5,
};

/// The dawn, the sun coming up: pinker than the sunset was.
const DAWN: Look = Look {
    zenith: [0.26, 0.42, 0.78],
    steep: 2.0,
    low: [0.84, 0.72, 0.80],
    sunward: [1.0, 0.66, 0.46],
    reach: 0.9,
    below: [0.52, 0.50, 0.68],
    // On the screen (0.98, 0.74, 0.62).
    haze: [4.219, 1.040, 0.512],
    haze_glow: 2.0,
    sun: [1.0, 0.56, 0.26],
    sun_glow: 1.7,
    cloud: [1.0, 0.78, 0.66],
    cloud_shade: [0.52, 0.44, 0.66],
    cloud_rim: [1.0, 0.84, 0.62],
    cloud_shine: 1.3,
    cloud_solid: 0.97,
    cirrus: [1.0, 0.74, 0.66],
    wisps: 0.7,
};

/// The morning, the sun climbing: the last of the dawn's warmth on the
/// sun's side, the sky away from it blue low down ((0.76, 0.86, 0.96),
/// paler, until later on 2026-12-02: [`DAY`]).
const MORNING: Look = Look {
    zenith: [0.30, 0.56, 0.92],
    steep: 2.3,
    low: [0.62, 0.82, 0.96],
    sunward: [1.0, 0.90, 0.72],
    reach: 0.5,
    below: [0.58, 0.78, 0.94],
    // On the screen (0.92, 0.91, 0.88).
    haze: [3.169, 3.011, 2.483],
    haze_glow: 0.4,
    sun: [1.0, 0.88, 0.62],
    sun_glow: 1.3,
    cloud: [1.0, 0.96, 0.90],
    cloud_shade: [0.66, 0.72, 0.90],
    cloud_rim: [1.0, 0.94, 0.80],
    cloud_shine: 0.7,
    cloud_solid: 0.97,
    cirrus: [1.0, 0.95, 0.88],
    wisps: 0.6,
};

impl Look {
    /// `t` of the way from `a` to `b`. The haze, which is light, goes by
    /// the cube root of it, about as the eye takes brightness: from a
    /// bright one to a dim one it would else stay bright nearly all the
    /// way and then drop.
    fn between(a: &Look, b: &Look, t: f32) -> Look {
        // (Either end of the way is that look itself, to the last bit.)
        if t <= 0.0 || a == b {
            return *a;
        }
        if t >= 1.0 {
            return *b;
        }
        let root = |light: [f32; 3]| light.map(f32::cbrt);
        Look {
            zenith: mix3(a.zenith, b.zenith, t),
            steep: lerp(a.steep, b.steep, t),
            low: mix3(a.low, b.low, t),
            sunward: mix3(a.sunward, b.sunward, t),
            reach: lerp(a.reach, b.reach, t),
            below: mix3(a.below, b.below, t),
            haze: mix3(root(a.haze), root(b.haze), t).map(|root| root * root * root),
            haze_glow: lerp(a.haze_glow, b.haze_glow, t),
            sun: mix3(a.sun, b.sun, t),
            sun_glow: lerp(a.sun_glow, b.sun_glow, t),
            cloud: mix3(a.cloud, b.cloud, t),
            cloud_shade: mix3(a.cloud_shade, b.cloud_shade, t),
            cloud_rim: mix3(a.cloud_rim, b.cloud_rim, t),
            cloud_shine: lerp(a.cloud_shine, b.cloud_shine, t),
            cloud_solid: lerp(a.cloud_solid, b.cloud_solid, t),
            cirrus: mix3(a.cirrus, b.cirrus, t),
            wisps: lerp(a.wisps, b.wisps, t),
        }
    }
}

/// The sky's look `t` seconds into the day and night, eased from each of
/// its looks to the next.
fn look_at(t: f32) -> Look {
    let (d, s, n, r) = (DAY_SECS, SUNSET_SECS, NIGHT_SECS, SUNRISE_SECS);
    let looks = [
        (0.0, DAY),
        (d * 0.88, DAY),
        (d, GOLDEN),
        (d + s * 0.5, SUNSET),
        (d + s * 0.72, AFTERGLOW),
        (d + s * 0.88, DUSK),
        (SUNSET_END, NIGHT),
        (SUNSET_END + n * 0.5, MOONLIT),
        (NIGHT_END, NIGHT),
        (NIGHT_END + r * 0.22, PREDAWN),
        (NIGHT_END + r * 0.48, DAWN),
        (NIGHT_END + r * 0.8, MORNING),
        (CYCLE_SECS, DAY),
    ];
    for pair in looks.windows(2) {
        let ((t0, a), (t1, b)) = (&pair[0], &pair[1]);
        if t <= *t1 {
            return Look::between(a, b, smoothstep(*t0, *t1, t));
        }
    }
    DAY
}

/// Wide enough that its edge is on the horizon from anywhere a player can get
/// to, with the camera pulled all the way back: 1,800 m out at the least from
/// the edge of Hajun's new town, 420 m across. At 1,200 m, until 2026-10-30,
/// its edge was 390 m out from there, and its corners bent the horizon.
const SEA_SIZE: f32 = 4000.0;
/// A clear sea blue, blended over whatever is below it, which is mostly the
/// sky. It was (0.08, 0.30, 0.46) at 0.58 until 2026-10-13, the colour the
/// sea had before it was taken out and checked on the phone; so much of the
/// pale sky came through it that it showed a steel grey. It is lit, so it
/// darkens with the light at night by itself, and the lamps by the shore
/// shine in it.
const SEA: [f32; 3] = [0.10, 0.40, 0.56];
const SEA_ALPHA: f32 = 0.70;
const SEA_BOB_AMP: f32 = 0.035;
const SEA_BOB_SPEED: f32 = 0.65;
/// How many squares the sea's sheet is across: as many as Bevy's plane of
/// 48 subdivisions, which every sea but one with a pond over it is.
const SEA_SQUARES: usize = 49;
/// The sea at its highest, in metres up, as its sheet bobs.
const SEA_TOP: f32 = WATER_Y + SEA_BOB_AMP;

/// What time of day it is, for everything else that changes with it: the
/// street lamps (`lamps`) and the fountain's water (`fountain`). Changes
/// only when the sky does, [`STEP`] seconds at a time.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Daylight {
    /// How far into the day and night it is, in seconds, from the start of
    /// the day.
    pub time: f32,
    /// How far on the street lamps are: 0 all day, 1 all night, coming on as
    /// the sun goes down and going off as it comes up.
    pub lamps: f32,
    /// How brightly something unlit that stands in the world is drawn, as a
    /// share of how it is at noon: as brightly as the sky lights the ground,
    /// and never less than [`UNLIT_AT_NIGHT`], which it is all night. In
    /// steps of a sixty-fourth, so that it changes only now and then.
    pub unlit: f32,
}

impl Default for Daylight {
    fn default() -> Self {
        Self::at(0.0)
    }
}

impl Daylight {
    fn at(time: f32) -> Self {
        let state = sky_at(time);
        Self {
            time,
            lamps: state.lamps,
            unlit: state.unlit,
        }
    }
}

/// Where the day is kept: by the town's clock, or stopped at one time.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct Clock {
    /// The time of day it stays at, if `RT_TIME_OF_DAY` says one: seconds
    /// into the day, or `day`, `sunset`, `night` or `sunrise`, the middle
    /// of each.
    pinned: Option<f32>,
}

impl Clock {
    fn from_env() -> Self {
        Self {
            pinned: std::env::var("RT_TIME_OF_DAY").ok().and_then(|said| pinned(&said)),
        }
    }

    /// How far into the day and night it is now, in seconds, `town` being the
    /// town's clock.
    fn now(&self, town: &TownClock) -> f32 {
        self.pinned.unwrap_or_else(|| time_of_day(town.now()))
    }
}

/// How far into the day and night it is at `since` seconds since 1970: the
/// same on every device in the town, whose clock is the server's.
fn time_of_day(since: f64) -> f32 {
    (since.rem_euclid(f64::from(CYCLE_SECS))) as f32
}

/// The time of day the sky is drawn at for whoever stands `on` this venue,
/// the day being at `clocked` by the clock: noon where it is always day
/// ([`ALWAYS_DAY`]), and the clock's anywhere else, [`STEP`] at a time.
fn sky_time(on: Option<Venue>, clocked: f32) -> f32 {
    if on.is_some_and(|venue| ALWAYS_DAY.contains(&venue)) {
        NOON
    } else {
        (clocked / STEP).floor() * STEP
    }
}

/// The time of day `said` names, as `RT_TIME_OF_DAY` has it.
fn pinned(said: &str) -> Option<f32> {
    match said.trim() {
        "day" | "noon" => Some(NOON),
        "sunset" => Some(DAY_SECS + SUNSET_SECS * 0.5),
        "night" | "midnight" => Some(SUNSET_END + NIGHT_SECS * 0.5),
        "sunrise" => Some(NIGHT_END + SUNRISE_SECS * 0.5),
        number => number
            .parse::<f32>()
            .ok()
            .filter(|time| time.is_finite())
            .map(|time| time.rem_euclid(CYCLE_SECS)),
    }
}

/// The sun's light by day and the moon's by night.
#[derive(Component)]
struct KeyLight;

/// The light from the rest of the sky.
#[derive(Component)]
struct FillLight;

#[derive(Component, Clone)]
struct Sea;

/// The sky as it was last set: what `dome` paints from.
#[derive(Resource)]
struct Sky {
    last: SkyState,
}

/// What water looks like: the sea's material, which water that is part of a
/// map — the town's fountain — is drawn with too, so that the two match; and
/// the one sheet of sea that every island is laid on.
#[derive(Resource)]
pub(crate) struct Water {
    pub material: Handle<StandardMaterial>,
    sheet: Handle<Mesh>,
}

impl FromWorld for Water {
    fn from_world(world: &mut World) -> Self {
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sea_material());
        let sheet = world.resource_mut::<Assets<Mesh>>().add(
            Plane3d::default()
                .mesh()
                .size(SEA_SIZE, SEA_SIZE)
                .subdivisions(48),
        );
        Self { material, sheet }
    }
}

/// The town's clock (`clock`) has to be there first: the sky starts at the
/// time of day it says.
pub(crate) fn plugin(app: &mut App) {
    let clock = Clock::from_env();
    let state = sky_at(clock.now(app.world().resource::<TownClock>()));
    // What is behind the sky, should the sky not be drawn: its own low
    // colour, as the whole of it was until 2026-12-02.
    app.insert_resource(ClearColor(srgb(state.look.low)))
        .insert_resource(clock)
        .insert_resource(Daylight::at(state.time))
        .insert_resource(Sky { last: state })
        .init_resource::<Water>()
        .add_systems(Startup, setup_sky)
        // On the camera before the first frame is drawn, so that nothing is
        // drawn once without the haze and again with it.
        .add_systems(PostStartup, haze)
        .add_systems(
            Update,
            (pass_the_day.in_set(DaySystems), haze.after(DaySystems), cast_shadows, bob_sea),
        );
    dome::plugin(app);
    first::plugin(app);
}

/// Where the time of day moves on ([`Daylight`]): whatever follows it runs
/// after this.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct DaySystems;

/// The sea: a sheet of translucent blue at [`WATER_Y`], bobbing gently. Shared
/// by every platform, like everything else in here; it is drawn in the sorted
/// transparent phase, which is the one the phone's camera needs
/// `NoIndirectDrawing` for, and of the world's see-through things it is
/// drawn first ([`DrawnFirst`]), whatever stands over it after. Under a
/// pond of its map's own there is none of it ([`no_sea_under`]).
pub(crate) fn sea(water: &Water) -> impl Bundle {
    (
        Sea,
        DrawnFirst,
        Mesh3d(water.sheet.clone()),
        MeshMaterial3d(water.material.clone()),
        Transform::from_xyz(0.0, WATER_Y, 0.0),
        NotShadowCaster,
    )
}

/// Where water of a map's own lies, from above, if it is a pond: all of it
/// over the sea at its highest, so held in a basin of the map's, with a
/// floor of its own under it.
pub(crate) fn pond(water: &[[Vec3; 3]]) -> Option<Rect> {
    let (low, high) = water
        .iter()
        .flatten()
        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), corner| (low.min(*corner), high.max(*corner)));
    (!water.is_empty() && low.y > SEA_TOP).then(|| Rect::from_corners(low.xz(), high.xz()))
}

/// Leaves `venue`'s sea out from under the `ponds` of its map (since
/// 2026-12-17; Hajun, of the town as he exported it that evening: "the pond
/// keeps changing colors back and forth between dark blue and light blue").
/// The floor of that pond lies at the sea's own height, to the centimetre,
/// and the sea's sheet bobs: half the time it lay over the floor, a second
/// blue under the pond's own water, and half the time under it. A pond has
/// a floor of its own and no sea in it, whatever the height of its floor,
/// so the sea's sheet there is one with a hole under each pond
/// ([`sheet_without`]); what the hole takes besides is under the land
/// round the pond (a test, for the town).
pub(crate) fn no_sea_under(commands: &mut Commands, venue: Venue, ponds: Vec<Rect>) {
    commands.queue(move |world: &mut World| {
        let mut seas = world.query_filtered::<(Entity, &Venue), With<Sea>>();
        let seas: Vec<Entity> = seas.iter(world).filter(|&(_, &of)| of == venue).map(|(sea, _)| sea).collect();
        if seas.is_empty() {
            return;
        }
        let sheet = world.resource_mut::<Assets<Mesh>>().add(sheet_without(&ponds));
        for sea in seas {
            world.entity_mut(sea).insert(Mesh3d(sheet.clone()));
        }
    });
}

/// The sea's sheet with nothing of it under `ponds`: as wide as every
/// sea's and of as many squares, with a line more along each edge of each
/// pond and the squares inside a pond left out. Each line runs from edge to
/// edge of the sheet, so that no corner of one square lies along the side
/// of another, where a hair of what is under the sea would show through.
fn sheet_without(ponds: &[Rect]) -> Mesh {
    let half = SEA_SIZE * 0.5;
    let lines = |edges: Vec<f32>| {
        let mut lines: Vec<f32> = (0..=SEA_SQUARES).map(|line| -half + SEA_SIZE * line as f32 / SEA_SQUARES as f32).collect();
        lines.extend(edges.into_iter().filter(|edge| edge.abs() < half));
        lines.sort_by(f32::total_cmp);
        lines.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        lines
    };
    let xs = lines(ponds.iter().flat_map(|pond| [pond.min.x, pond.max.x]).collect());
    let zs = lines(ponds.iter().flat_map(|pond| [pond.min.y, pond.max.y]).collect());
    let mut positions = Vec::with_capacity(xs.len() * zs.len());
    let mut uvs = Vec::with_capacity(xs.len() * zs.len());
    for &z in &zs {
        for &x in &xs {
            positions.push([x, 0.0, z]);
            uvs.push([(x + half) / SEA_SIZE, (z + half) / SEA_SIZE]);
        }
    }
    let mut indices: Vec<u32> = Vec::new();
    for row in 0..zs.len() - 1 {
        for column in 0..xs.len() - 1 {
            let middle = Vec2::new((xs[column] + xs[column + 1]) * 0.5, (zs[row] + zs[row + 1]) * 0.5);
            if ponds.iter().any(|pond| pond.contains(middle)) {
                continue;
            }
            // Its four corners, and its two halves, each facing up.
            let corner = (row * xs.len() + column) as u32;
            let (across, down) = (corner + 1, corner + xs.len() as u32);
            indices.extend([corner, down, down + 1, corner, down + 1, across]);
        }
    }
    let up = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

fn bob_sea(time: Res<Time>, mut seas: Query<&mut Transform, With<Sea>>) {
    let bob = (time.elapsed_secs() * SEA_BOB_SPEED).sin() * SEA_BOB_AMP;
    for mut transform in &mut seas {
        transform.translation.y = WATER_Y + bob;
    }
}

/// The two lights, as the time of day has them.
fn setup_sky(sky: Res<Sky>, graphics: Res<Graphics>, mut commands: Commands, mut ambient: ResMut<GlobalAmbientLight>) {
    let state = sky.last;
    ambient.color = srgb(state.ambient_color);
    ambient.brightness = state.ambient;

    // Two shadow maps rather than Bevy's four, while there are any
    // (`cast_shadows`): one for the 28 m round the camera, which is all of
    // what Bridge Wars' camera sees, 15.5 m up, and the players and the
    // houses about you in the town; and one for the rest out to 150 m,
    // beyond which nothing casts a shadow. Every map is the whole
    // shadow-casting world drawn again, and on the phone's GPU at 120
    // frames a second four of them took about 40% of each frame's work
    // (2026-09-27).
    let sun_cascades = CascadeShadowConfigBuilder {
        num_cascades: 2,
        first_cascade_far_bound: 28.0,
        maximum_distance: 150.0,
        ..default()
    };

    commands.spawn((
        KeyLight,
        DirectionalLight {
            illuminance: state.key,
            color: srgb(state.key_color),
            shadow_maps_enabled: graphics.shadows,
            ..default()
        },
        light_transform(state.key_dir),
        sun_cascades.build(),
    ));

    commands.spawn((
        FillLight,
        DirectionalLight {
            illuminance: state.fill,
            color: srgb(state.fill_color),
            ..default()
        },
        light_transform(state.fill_dir),
    ));
}

/// The sun's and the moon's shadows, on or off as the settings' Graphics
/// tab has them (`settings::Graphics`; on as the game comes since
/// 2026-12-12, Hajun's, and off from 2026-10-03, when he asked to see how
/// much cooler the phone ran without them, until then): with them off
/// Bevy makes no shadow maps at all.
fn cast_shadows(graphics: Res<Graphics>, mut keys: Query<&mut DirectionalLight, With<KeyLight>>) {
    for mut light in &mut keys {
        if light.shadow_maps_enabled != graphics.shadows {
            light.shadow_maps_enabled = graphics.shadows;
        }
    }
}

/// Moves the sky on to the time of day it is now, [`STEP`] seconds at a
/// time, setting only what has changed since the last step: noon where you
/// stand if it is always day there ([`sky_time`]). The sky itself is
/// painted from what is left here (`dome::paint`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pass_the_day(
    clock: Res<Clock>,
    town: Res<TownClock>,
    me: Query<&Venue, With<Player>>,
    mut sky: ResMut<Sky>,
    mut daylight: ResMut<Daylight>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut keys: Query<(&mut DirectionalLight, &mut Transform), (With<KeyLight>, Without<FillLight>)>,
    mut fills: Query<(&mut DirectionalLight, &mut Transform), (With<FillLight>, Without<KeyLight>)>,
) {
    let time = sky_time(me.single().ok().copied(), clock.now(&town));
    if time == sky.last.time {
        return;
    }
    let now = sky_at(time);
    let was = sky.last;

    if now.look.low != was.look.low {
        clear.0 = srgb(now.look.low);
    }
    if now.ambient != was.ambient || now.ambient_color != was.ambient_color {
        ambient.brightness = now.ambient;
        ambient.color = srgb(now.ambient_color);
    }
    for (mut light, mut place) in &mut keys {
        if now.key != was.key || now.key_color != was.key_color {
            light.illuminance = now.key;
            light.color = srgb(now.key_color);
        }
        if now.key_dir != was.key_dir {
            *place = light_transform(now.key_dir);
        }
    }
    for (mut light, mut place) in &mut fills {
        if now.fill != was.fill || now.fill_color != was.fill_color {
            light.illuminance = now.fill;
            light.color = srgb(now.fill_color);
        }
        if now.fill_dir != was.fill_dir {
            *place = light_transform(now.fill_dir);
        }
    }
    daylight.set_if_neq(Daylight {
        time,
        lamps: now.lamps,
        unlit: now.unlit,
    });
    sky.last = now;
}

/// The haze over the far world, as `look` has it: Bevy's fog, the sun's
/// glow in it on the sun's side.
fn mist(look: &Look) -> DistanceFog {
    DistanceFog {
        color: Color::linear_rgb(look.haze[0], look.haze[1], look.haze[2]),
        directional_light_color: Color::linear_rgba(1.0, 1.0, 1.0, look.haze_glow),
        directional_light_exponent: HAZE_GLOW_TIGHT,
        falloff: FogFalloff::ExponentialSquared { density: HAZE_DENSITY },
    }
}

/// Keeps the camera's fog the haze of the time of day: put on the camera
/// once it is there, and written again only as its colour changes.
fn haze(
    sky: Res<Sky>,
    mut cameras: Query<(Entity, Option<&mut DistanceFog>), With<ThirdPersonCamera>>,
    mut commands: Commands,
) {
    if !HAZE {
        return;
    }
    let wanted = mist(&sky.last.look);
    for (camera, fog) in &mut cameras {
        match fog {
            Some(mut fog) => {
                if fog.color != wanted.color || fog.directional_light_color != wanted.directional_light_color {
                    fog.color = wanted.color;
                    fog.directional_light_color = wanted.directional_light_color;
                }
            }
            None => {
                commands.entity(camera).insert(wanted.clone());
            }
        }
    }
}

/// Everything about the sky at one time of day.
#[derive(Clone, Copy, PartialEq, Debug)]
struct SkyState {
    time: f32,
    /// The way to the sun and to the moon.
    sun_dir: Vec3,
    moon_dir: Vec3,
    /// The sun's light by day, the moon's by night: how strong, what colour,
    /// and the way to it.
    key: f32,
    key_color: [f32; 3],
    key_dir: Vec3,
    fill: f32,
    fill_color: [f32; 3],
    fill_dir: Vec3,
    ambient: f32,
    ambient_color: [f32; 3],
    /// What the sky is drawn in.
    look: Look,
    /// How bright the stars are, from 0, out, to 1.
    stars: f32,
    lamps: f32,
    unlit: f32,
}

/// The sky `time` seconds into the day and night.
fn sky_at(time: f32) -> SkyState {
    let t = time.rem_euclid(CYCLE_SECS);
    let (d, s, r) = (DAY_SECS, SUNSET_SECS, SUNRISE_SECS);
    let sun_dir = sun_way(t);
    let moon_dir = moon_way(t);
    let (sun_height, moon_height) = (sun_dir.y, moon_dir.y);
    // How far the sun's light is up, and how warm, from white overhead to an
    // orange low down.
    let sunlit = smoothstep(0.0, 0.35, sun_height);
    let warmth = 1.0 - smoothstep(WARM_UNDER.0, WARM_UNDER.1, sun_height);
    let moonlit = smoothstep(0.0, 0.25, moon_height);
    let (key, key_color, key_dir) = if sun_height > 0.0 || moon_height <= 0.0 {
        (
            SUN_ILLUMINANCE * sunlit,
            mix3(SUN_COLOR, SUN_LOW_COLOR, warmth),
            sun_dir,
        )
    } else {
        (MOON_ILLUMINANCE * moonlit, MOON_COLOR, moon_dir)
    };
    let fill_dir = fill_way(key_dir);
    let (fill, fill_color) = if sun_height > 0.0 || moon_height <= 0.0 {
        (
            lerp(NIGHT_FILL_ILLUMINANCE, FILL_ILLUMINANCE, sunlit),
            mix3(FILL_NIGHT_COLOR, mix3(FILL_COLOR, FILL_LOW_COLOR, warmth), sunlit),
        )
    } else {
        (NIGHT_FILL_ILLUMINANCE, FILL_NIGHT_COLOR)
    };

    let ambient = sample(
        t,
        &[
            (0.0, AMBIENT_BRIGHTNESS),
            (d * 0.88, AMBIENT_BRIGHTNESS),
            (d, GOLDEN_AMBIENT),
            (d + s * 0.6, SUNSET_AMBIENT),
            (SUNSET_END, TWILIGHT_AMBIENT),
            (SUNSET_END + TWILIGHT_SECS, NIGHT_AMBIENT),
            (NIGHT_END - TWILIGHT_SECS, NIGHT_AMBIENT),
            (NIGHT_END, TWILIGHT_AMBIENT),
            (NIGHT_END + r * 0.5, SUNSET_AMBIENT),
            (CYCLE_SECS, AMBIENT_BRIGHTNESS),
        ],
    );
    let ambient_color = sample_rgb(
        t,
        &[
            (0.0, [1.0, 1.0, 1.0]),
            (d * 0.88, [1.0, 1.0, 1.0]),
            (d, [1.0, 0.86, 0.70]),
            (d + s * 0.5, [1.0, 0.70, 0.58]),
            (d + s * 0.8, [0.70, 0.56, 0.82]),
            (SUNSET_END + TWILIGHT_SECS * 0.5, NIGHT_AMBIENT_COLOR),
            (NIGHT_END - TWILIGHT_SECS * 0.5, NIGHT_AMBIENT_COLOR),
            (NIGHT_END + r * 0.2, [0.66, 0.56, 0.84]),
            (NIGHT_END + r * 0.5, [1.0, 0.76, 0.68]),
            (CYCLE_SECS, [1.0, 1.0, 1.0]),
        ],
    );
    let stars = sample(
        t,
        &[
            (0.0, 0.0),
            (d + s * 0.6, 0.0),
            (SUNSET_END, 1.0),
            (NIGHT_END, 1.0),
            (NIGHT_END + r * 0.45, 0.0),
            (CYCLE_SECS, 0.0),
        ],
    );

    SkyState {
        time,
        sun_dir,
        moon_dir,
        key,
        key_color,
        key_dir,
        fill,
        fill_color,
        fill_dir,
        ambient,
        ambient_color,
        look: look_at(t),
        stars,
        // On as the sun goes down from 11° up to the horizon, as the light
        // goes, and off again as it comes back up through them.
        lamps: 1.0 - smoothstep(0.0, 0.2, sun_height),
        unlit: ((on_the_ground(key, key_dir, fill, fill_dir, ambient) / noon_on_the_ground()
            * 64.0)
            .round()
            / 64.0)
            .clamp(UNLIT_AT_NIGHT, 1.0),
    }
}

/// The way to the fill light, with the key light, the sun or the moon, the
/// way `key` is: from above, and a little away from it.
fn fill_way(key: Vec3) -> Vec3 {
    Vec3::new(-key.x * 0.45, 0.9, -key.z * 0.45).normalize()
}

/// How much light the sky throws on the ground, in lux: the key light's and
/// the fill's, as high as each is, and the ambient light's, a brightness,
/// which lights what faces it as π times as many lux would.
fn on_the_ground(key: f32, key_dir: Vec3, fill: f32, fill_dir: Vec3, ambient: f32) -> f32 {
    key * key_dir.y.max(0.0) + fill * fill_dir.y.max(0.0) + ambient * PI
}

/// As much at noon.
fn noon_on_the_ground() -> f32 {
    let sun = sun_way(DAY_SECS * 0.5);
    on_the_ground(SUN_ILLUMINANCE, sun, FILL_ILLUMINANCE, fill_way(sun), AMBIENT_BRIGHTNESS)
}

/// The way to the sun `t` seconds into the day and night: up at
/// [`SUN_LOW_DEG`] as the day begins, climbing quickly to its noon and
/// staying near it ([`plateau`]), down to the same height as the day ends,
/// under the horizon through the sunset, and up through it again in the
/// sunrise, on the other side. Through the night it waits under the horizon
/// where it went down.
fn sun_way(t: f32) -> Vec3 {
    let half = 0.5;
    let twilight = TWILIGHT_SWEEP_DEG / DAY_SWEEP_DEG;
    let (elevation, along) = if t < DAY_SECS {
        let s = t / DAY_SECS;
        (lerp(SUN_LOW_DEG, SUN_ELEVATION_DEG, plateau(s)), s - half)
    } else if t < SUNSET_END {
        let u = smoothstep(DAY_SECS, SUNSET_END, t);
        (lerp(SUN_LOW_DEG, SUN_DOWN_DEG, u), half + twilight * u)
    } else if t < NIGHT_END {
        (SUN_DOWN_DEG, half + twilight)
    } else {
        let u = smoothstep(NIGHT_END, CYCLE_SECS, t);
        (lerp(SUN_DOWN_DEG, SUN_LOW_DEG, u), -half - twilight * (1.0 - u))
    };
    dir_from_elev_azim(
        elevation.to_radians(),
        (SUN_AZIMUTH_DEG + along * DAY_SWEEP_DEG).to_radians(),
    )
}

/// The way to the moon `t` seconds into the day and night: up through the
/// night, across the sky from the sun's noon, and under the horizon the rest
/// of the time.
fn moon_way(t: f32) -> Vec3 {
    let (elevation, along) = if (SUNSET_END..NIGHT_END).contains(&t) {
        let n = (t - SUNSET_END) / NIGHT_SECS;
        (lerp(MOON_DOWN_DEG, MOON_ELEVATION_DEG, plateau(n)), n - 0.5)
    } else {
        (MOON_DOWN_DEG, 0.5)
    };
    dir_from_elev_azim(
        elevation.to_radians(),
        (MOON_AZIMUTH_DEG + along * DAY_SWEEP_DEG).to_radians(),
    )
}

/// How far up from its lowest to its highest the sun is, `s` of the way
/// through the day, or the moon through the night: 0 at either end and 1 in
/// the middle, climbing quickly and staying near the top. The sun is over
/// 30° from a tenth of the way into the day to nine tenths of it, and over
/// 40° for the middle three fifths. It climbs no faster at the start than it
/// went on climbing through the sunrise.
fn plateau(s: f32) -> f32 {
    let arc = (PI * s).sin().clamp(0.0, 1.0);
    1.0 - (1.0 - arc) * (1.0 - arc)
}

fn dir_from_elev_azim(elev: f32, azim: f32) -> Vec3 {
    Vec3::new(elev.cos() * azim.cos(), elev.sin(), elev.cos() * azim.sin()).normalize()
}

fn light_transform(dir: Vec3) -> Transform {
    let up = if dir.y.abs() > 0.94 {
        Vec3::X
    } else {
        Vec3::Y
    };
    Transform::from_translation(dir * LIGHT_DISTANCE).looking_at(Vec3::ZERO, up)
}

fn sea_material() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(SEA[0], SEA[1], SEA[2], SEA_ALPHA),
        perceptual_roughness: 0.38,
        reflectance: 0.28,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The colour `keys` give at `time`, eased from one key to the next.
fn sample_rgb(time: f32, keys: &[(f32, [f32; 3])]) -> [f32; 3] {
    for pair in keys.windows(2) {
        let ((t0, a), (t1, b)) = (pair[0], pair[1]);
        if time <= t1 {
            return mix3(a, b, smoothstep(t0, t1, time));
        }
    }
    keys.last().map_or([0.0; 3], |key| key.1)
}

/// The number `keys` give at `time`, eased from one key to the next.
fn sample(time: f32, keys: &[(f32, f32)]) -> f32 {
    for pair in keys.windows(2) {
        let ((t0, a), (t1, b)) = (pair[0], pair[1]);
        if time <= t1 {
            return lerp(a, b, smoothstep(t0, t1, time));
        }
    }
    keys.last().map_or(0.0, |key| key.1)
}

fn srgb(rgb: [f32; 3]) -> Color {
    Color::srgb(rgb[0], rgb[1], rgb[2])
}

fn hash01(n: u32, lane: u32) -> f32 {
    let mut x = n
        .wrapping_add(1)
        .wrapping_mul(0x9E37_79B9)
        ^ lane.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x >> 8) as f32 / 16_777_216.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIDNIGHT: f32 = SUNSET_END + NIGHT_SECS * 0.5;

    /// Every step of a whole day and night.
    fn whole_day() -> impl Iterator<Item = f32> {
        (0..(CYCLE_SECS / STEP) as u32).map(|step| step as f32 * STEP)
    }

    #[test]
    fn noon_is_the_town_as_hajun_chose_its_light() {
        let noon = sky_at(NOON);
        let approved = dir_from_elev_azim(
            SUN_ELEVATION_DEG.to_radians(),
            SUN_AZIMUTH_DEG.to_radians(),
        );
        assert!(noon.sun_dir.distance(approved) < 1e-5, "{}", noon.sun_dir);
        assert_eq!(noon.key_dir, noon.sun_dir);
        assert_eq!(noon.key, SUN_ILLUMINANCE);
        assert_eq!(noon.key_color, SUN_COLOR);
        assert_eq!(noon.fill, FILL_ILLUMINANCE);
        assert_eq!(noon.fill_color, FILL_COLOR);
        let fill = Vec3::new(-approved.x * 0.45, 0.9, -approved.z * 0.45).normalize();
        assert!(noon.fill_dir.distance(fill) < 1e-5);
        assert_eq!(noon.ambient, AMBIENT_BRIGHTNESS);
        assert_eq!(noon.ambient_color, [1.0, 1.0, 1.0]);
        // The light as he chose it on 2026-10-13, to the number.
        assert_eq!((SUN_ILLUMINANCE, FILL_ILLUMINANCE, AMBIENT_BRIGHTNESS), (7_800.0, 2_000.0, 445.0));
        assert_eq!((SUN_COLOR, FILL_COLOR), ([1.0, 0.97, 0.90], [0.80, 0.90, 1.0]));
        // And the sky's look the day's, with the plain sky's colour of that
        // day under the horizon, where Bridge Wars' islands stand over it.
        assert_eq!(noon.look, DAY);
        assert_eq!(DAY.below, [0.55, 0.82, 0.97]);
        // And low in the sky, which is all of it there is on the screen as
        // you walk about, that same blue and no paler (Hajun, 2026-12-02:
        // "i only see a white sky so it seems foggy").
        assert_eq!(DAY.low, DAY.below);
        // Nor is the low sky pale at either end of the day, away from the
        // sun: bluer than it is red by a fifth and more.
        for look in [DAY, MORNING, GOLDEN] {
            assert!(look.low[2] - look.low[0] > 0.2, "{:?}", look.low);
        }
        assert_eq!((noon.stars, noon.lamps, noon.unlit), (0.0, 0.0, 1.0));
        assert!(noon.sun_dir.y > 0.0 && noon.moon_dir.y < 0.0);
    }

    #[test]
    fn most_of_the_day_the_sun_is_high_and_the_light_unchanged() {
        for step in 0..=100 {
            let t = DAY_SECS * (0.1 + 0.78 * step as f32 / 100.0);
            let sky = sky_at(t);
            let elevation = sky.sun_dir.y.asin().to_degrees();
            assert!(elevation > 30.0, "{elevation} at {t}");
            assert_eq!(sky.look, DAY, "at {t}");
            assert_eq!(sky.lamps, 0.0, "at {t}");
        }
    }

    #[test]
    fn the_sun_is_up_by_day_and_the_moon_by_night() {
        for t in whole_day() {
            let sky = sky_at(t);
            if t < DAY_SECS {
                assert!(sky.sun_dir.y > 0.25 && sky.moon_dir.y < 0.0, "at {t}");
            }
            if (SUNSET_END..NIGHT_END).contains(&t) {
                assert!(sky.sun_dir.y < 0.0, "at {t}");
            }
            if (SUNSET_END + 20.0..NIGHT_END - 20.0).contains(&t) {
                assert!(sky.moon_dir.y > 0.0, "at {t}");
            }
            // Never both: the one light is the sun's or the moon's.
            assert!(sky.sun_dir.y <= 0.0 || sky.moon_dir.y <= 0.0, "at {t}");
        }
        let midnight = sky_at(MIDNIGHT);
        assert_eq!(midnight.key_dir, midnight.moon_dir);
        assert!(midnight.moon_dir.y > 0.0 && midnight.sun_dir.y < 0.0);
        assert!((midnight.moon_dir.y.asin().to_degrees() - MOON_ELEVATION_DEG).abs() < 1e-3);
    }

    #[test]
    fn the_lamps_are_off_all_day_and_on_all_night() {
        for t in whole_day() {
            let sky = sky_at(t);
            assert!((UNLIT_AT_NIGHT..=1.0).contains(&sky.unlit), "at {t}");
            if t < DAY_SECS {
                assert_eq!(sky.lamps, 0.0, "at {t}");
            }
            if (DAY_SECS * 0.3..DAY_SECS * 0.7).contains(&t) {
                assert!(sky.unlit > 0.9, "{} at {t}", sky.unlit);
            }
            if (SUNSET_END..NIGHT_END).contains(&t) {
                assert_eq!(sky.lamps, 1.0, "at {t}");
                assert_eq!(sky.unlit, UNLIT_AT_NIGHT, "at {t}");
                assert!(sky.stars > 0.99 || t < SUNSET_END + 1.0, "at {t}");
            }
        }
        // They come on while the sun is going down, before it is dark.
        let on = whole_day()
            .find(|&t| t > DAY_SECS && sky_at(t).lamps > 0.0)
            .unwrap();
        assert!(on < SUNSET_END && sky_at(on).sun_dir.y > 0.0, "{on}");
    }

    #[test]
    fn the_day_goes_by_without_a_jump() {
        // From one step to the next, nothing the eye can follow jumps: not
        // the light, the sky or the clouds, and not the way the light comes
        // from or its colour while there is any of it. (Where the sun's
        // light hands over to the moon's, both are out.)
        let mut was = sky_at(0.0);
        for t in whole_day().skip(1).chain([0.0]) {
            let now = sky_at(t);
            let close = |a: f32, b: f32, most: f32| (a - b).abs() <= most;
            assert!(close(now.key, was.key, 100.0), "key light {} to {} at {t}", was.key, now.key);
            assert!(close(now.fill, was.fill, 25.0), "fill at {t}");
            assert!(close(now.ambient, was.ambient, 3.0), "ambient at {t}");
            let (look, before) = (now.look, was.look);
            for k in 0..3 {
                for (what, a, b) in [
                    ("the top of the sky", look.zenith, before.zenith),
                    ("the low sky", look.low, before.low),
                    ("the sun's side", look.sunward, before.sunward),
                    ("under the horizon", look.below, before.below),
                    ("the sun", look.sun, before.sun),
                    ("the clouds", look.cloud, before.cloud),
                    ("the clouds' shade", look.cloud_shade, before.cloud_shade),
                    ("the wisps", look.cirrus, before.cirrus),
                    ("the fill's colour", now.fill_color, was.fill_color),
                    ("the ambient light's colour", now.ambient_color, was.ambient_color),
                ] {
                    assert!(close(a[k], b[k], 0.02), "{what} at {t}");
                }
                // The haze, which is light: as the eye takes it.
                assert!(close(look.haze[k].cbrt(), before.haze[k].cbrt(), 0.03), "the haze at {t}");
            }
            assert!(close(look.reach, before.reach, 0.02), "the glow's reach at {t}");
            assert!(close(now.stars, was.stars, 0.02), "stars at {t}");
            assert!(close(now.lamps, was.lamps, 0.05), "lamps at {t}");
            assert!(close(now.unlit, was.unlit, 0.04), "unlit at {t}");
            if now.key > 1.0 && was.key > 1.0 {
                assert!(now.key_dir.angle_between(was.key_dir) < 0.01, "light's way at {t}");
                for k in 0..3 {
                    assert!(close(now.key_color[k], was.key_color[k], 0.02), "key colour at {t}");
                }
            }
            // The glow in the low sky is on the side of whichever light it
            // is: where that goes over from the sun's side to the moon's,
            // there is none of it to see jump.
            if now.key_dir.xz().angle_to(was.key_dir.xz()).abs() > 0.05 {
                assert!(look.reach < 0.01 && before.reach < 0.01, "the glow changes sides at {t}");
                assert!(look.haze_glow * now.key < 1.0, "the haze's glow changes sides at {t}");
            }
            was = now;
        }
    }

    #[test]
    fn the_night_is_light_enough_to_play_in_and_the_dusk_no_darker() {
        let ground = |t: f32| {
            let sky = sky_at(t);
            on_the_ground(sky.key, sky.key_dir, sky.fill, sky.fill_dir, sky.ambient)
        };
        let noon = noon_on_the_ground();
        let midnight = ground(MIDNIGHT);
        // About a fifth of noon's light, where it was a seventeenth.
        assert!((0.17..0.24).contains(&(midnight / noon)), "{}", midnight / noon);
        // From the sun's going to its coming, never much under midnight's:
        // not the dusk, before the moon is up, nor the end of the night.
        for t in whole_day().filter(|t| (DAY_SECS + SUNSET_SECS * 0.5..CYCLE_SECS - SUNRISE_SECS * 0.5).contains(t)) {
            assert!(ground(t) > midnight * 0.78, "{} of midnight's at {t}", ground(t) / midnight);
        }
        // Still night: the lamps' pools and the unlit water as they were.
        assert_eq!(sky_at(MIDNIGHT).unlit, UNLIT_AT_NIGHT);
    }

    #[test]
    fn every_look_is_a_colour_the_screen_can_show() {
        for (name, look) in [
            ("day", DAY),
            ("golden", GOLDEN),
            ("sunset", SUNSET),
            ("afterglow", AFTERGLOW),
            ("dusk", DUSK),
            ("night", NIGHT),
            ("moonlit", MOONLIT),
            ("predawn", PREDAWN),
            ("dawn", DAWN),
            ("morning", MORNING),
        ] {
            for colour in [
                look.zenith,
                look.low,
                look.sunward,
                look.below,
                look.sun,
                look.cloud,
                look.cloud_shade,
                look.cloud_rim,
                look.cirrus,
            ] {
                assert!(colour.iter().all(|part| (0.0..=1.0).contains(part)), "{name}: {colour:?}");
            }
            assert!(look.haze.iter().all(|part| *part >= 0.0), "{name}");
            assert!((0.0..=1.0).contains(&look.reach) && (0.0..=1.0).contains(&look.cloud_solid), "{name}");
            assert!(look.steep >= 1.0 && look.wisps >= 0.0 && look.haze_glow >= 0.0, "{name}");
            // The sky is lighter low down than straight up, by day and by
            // night.
            let light = |colour: [f32; 3]| colour[0] + colour[1] + colour[2];
            assert!(light(look.low) > light(look.zenith), "{name}");
        }
        // The night is a blue, not black.
        assert!(NIGHT.zenith[2] > 0.12 && MOONLIT.low[2] > 0.3);
    }

    #[test]
    fn the_haze_is_thin_across_the_town_and_thick_at_the_sea_s_edge() {
        let share = |metres: f32| 1.0 - (-(metres * HAZE_DENSITY).powi(2)).exp();
        assert!(share(150.0) < 0.006, "{}", share(150.0));
        assert!(share(420.0) < 0.04, "{}", share(420.0));
        assert!(share(SEA_SIZE * 0.5) > 0.5, "{}", share(SEA_SIZE * 0.5));
        let fog = mist(&DAY);
        assert!(matches!(fog.falloff, FogFalloff::ExponentialSquared { .. }));
        assert_eq!(fog.color, Color::linear_rgb(DAY.haze[0], DAY.haze[1], DAY.haze[2]));
    }

    #[test]
    fn the_time_of_day_is_the_clock_s() {
        assert_eq!(time_of_day(0.0), 0.0);
        assert_eq!(time_of_day(f64::from(CYCLE_SECS) * 1000.0 + 61.5), 61.5);
        // Today, by the clock: still well inside one day and night.
        let now = time_of_day(1_792_000_000.25);
        assert!((0.0..CYCLE_SECS).contains(&now));
    }

    #[test]
    fn bridge_race_is_always_noon_and_everywhere_else_goes_by_the_clock() {
        // By night, by the clock: noon on Bridge Race's islands alone.
        assert_eq!(sky_time(Some(Venue::BridgeRace), MIDNIGHT), NOON);
        assert_eq!(sky_time(Some(Venue::BridgeRace), 61.3), NOON);
        for venue in [Venue::Town, Venue::Arena(roundtown_net::ArenaMap::Town), Venue::Arena(roundtown_net::ArenaMap::Mars), Venue::KnockOff, Venue::LastStand, Venue::BlendIn] {
            assert_eq!(sky_time(Some(venue), MIDNIGHT), MIDNIGHT, "{venue:?}");
        }
        // A step at a time, as ever; and with nobody yet, the clock's.
        assert_eq!(sky_time(Some(Venue::Town), 61.3), 61.25);
        assert_eq!(sky_time(None, 61.3), 61.25);
        // Noon is a step of the day's, so that the sky is set once there.
        assert_eq!((NOON / STEP).floor() * STEP, NOON);
        let noon = sky_at(NOON);
        assert_eq!((noon.lamps, noon.stars), (0.0, 0.0));
    }

    #[test]
    fn rt_time_of_day_names_a_time() {
        assert_eq!(pinned("night"), Some(MIDNIGHT));
        assert_eq!(pinned("day"), Some(NOON));
        assert_eq!(pinned(" sunset "), Some(DAY_SECS + SUNSET_SECS * 0.5));
        assert_eq!(pinned("1250"), Some(50.0));
        assert_eq!(pinned("-10"), Some(CYCLE_SECS - 10.0));
        assert_eq!(pinned("tea time"), None);
        assert_eq!(pinned("NaN"), None);
    }

    /// Since 2026-12-17 (Hajun: "the pond keeps changing colors back and
    /// forth between dark blue and light blue"): in his town of that evening
    /// the pond's floor lies at the sea's own height, and the sea's sheet,
    /// bobbing, lay over it half the time. No sea under a pond; and all the
    /// hole takes besides has land over it, so no sea is missed.
    #[test]
    fn there_is_no_sea_under_the_town_s_pond_and_land_over_the_rest_of_the_hole() {
        use crate::island::{self, Island, glb};
        use bevy::mesh::VertexAttributeValues;

        let parts = glb::read_venue(Venue::Town);
        let wet = |part: &glb::Part| part.material.as_deref().is_some_and(|name| island::is_material(name, island::WATER_MATERIAL));
        let of = |wanted: bool| -> Vec<[Vec3; 3]> {
            parts.iter().filter(|part| !part.skinned && wet(part) == wanted).flat_map(|part| part.triangles.iter().copied()).collect()
        };
        let (land, water) = (Island::new(&of(false)), Island::new(&of(true)));
        let ponds: Vec<Rect> = parts.iter().filter(|part| wet(part)).filter_map(|part| pond(&part.triangles)).collect();
        assert_eq!(ponds.len(), 1, "{ponds:?}");
        let hole = ponds[0];
        // The pond's own: fifty metres across, about the middle of the town.
        assert!(hole.contains(Vec2::ZERO) && hole.width() > 40.0 && hole.width() < 60.0 && hole.height() > 40.0, "{hole:?}");
        // Its floor is not over the sea at its highest, which is why.
        let floor = land.floor(Vec2::new(3.0, 0.0), 0.4).expect("the pond has a floor");
        assert!(floor < SEA_TOP, "{floor}");

        let sheet = sheet_without(&ponds);
        let Some(VertexAttributeValues::Float32x3(positions)) = sheet.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("the sheet has no corners");
        };
        let indices: Vec<usize> = sheet.indices().expect("the sheet has an order").iter().collect();
        let at = |index: usize| Vec3::from(positions[index]);
        let mut area = 0.0_f64;
        for triangle in indices.chunks_exact(3) {
            let [a, b, c] = [at(triangle[0]), at(triangle[1]), at(triangle[2])];
            // Facing up, flat, and none of it inside the hole.
            let facing = (b - a).cross(c - a);
            assert!(facing.y > 0.0 && facing.x == 0.0 && facing.z == 0.0, "{facing}");
            assert!(!hole.contains(((a + b + c) / 3.0).xz()), "{a} {b} {c}");
            area += f64::from(facing.y) * 0.5;
        }
        // The whole sea but the hole, with no square twice.
        let whole = f64::from(SEA_SIZE) * f64::from(SEA_SIZE) - f64::from(hole.width()) * f64::from(hole.height());
        assert!((area - whole).abs() < whole * 1e-5, "{area} of {whole}");
        // No sea with no pond is every sea's sheet, whole.
        let plain = sheet_without(&[]);
        assert_eq!(plain.indices().map(|indices| indices.len()), Some(SEA_SQUARES * SEA_SQUARES * 6));

        // Every half metre of the hole: under the pond's water, or under land
        // that stands over the sea.
        let (mut wet_spots, mut dry_spots) = (0, 0);
        let mut x = hole.min.x + 0.05;
        while x < hole.max.x {
            let mut z = hole.min.y + 0.05;
            while z < hole.max.y {
                let spot = Vec2::new(x, z);
                if water.floor(spot, 50.0).is_some() {
                    wet_spots += 1;
                } else {
                    let over = land.floor(spot, 50.0);
                    assert!(over.is_some_and(|over| over > SEA_TOP + 0.1), "{spot}: {over:?}");
                    dry_spots += 1;
                }
                z += 0.5;
            }
            x += 0.5;
        }
        assert!(wet_spots > 5_000 && dry_spots > 1_000, "{wet_spots} {dry_spots}");
    }
}
