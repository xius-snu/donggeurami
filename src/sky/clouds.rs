//! The clouds' shapes: what `dome` hangs in the sky as one mesh, and
//! `clouds.wgsl` draws.
//!
//! Every cloud is a heap of balls, as the first of 2026-12-02 were; but
//! those were twenty-five heaps made one way, a mound with bumps on it at
//! three sizes, each ball with a hard edge. Hajun, having seen them: "i
//! think every cloud look similar. they should look different. also i think
//! u should make the cloud's outer edges more soft".
//!
//! **Six kinds** ([`Kind`]), each made its own way and thrown differently
//! every time: a *heap* (a row of balls bigger toward its highest, more
//! heaped on them, smooth or budded all over), a *tower* (rows of balls one
//! on another, narrowing, leaning, as high as it is wide), a *bank* (a long
//! low row that rises and falls), a *tuft* (a ball or three), a *streak* (a
//! long thin band with no foot) and *scraps* (shreds beside the big ones).
//! They hang in three rings ([`sky_of_clouds`]), each ring's orders written
//! out one after another so that no two neighbours are of a kind (but
//! the tufts, which come in twos), with more clear sky before some than
//! others: 31 clouds and 14 scraps, the widest seven times as wide as the
//! narrowest and the highest ten times as high as the lowest.
//!
//! And since later that day, his asks again: **one heart** ([`heart`]), a
//! small cloud of eight balls in the widest clear stretch of the lower
//! sky; **ten patches high overhead** ([`patch`]), where there were none,
//! made to be seen from under; and every ring drifting **twice as fast**
//! ([`FAR_DRIFT`]).
//!
//! **A cloud is only ever seen from one side.** The camera is always in the
//! middle of the sky and a cloud only goes round it (`clouds.wgsl`), so
//! what the eye sees of each never changes; and what depends on where the
//! eye is can be worked out here, once, and told to each corner:
//!
//! - **the edge of the whole cloud** ([`Hung::whole`], fourth): where a ball
//!   has only sky behind it, as the eye sees it, and not another ball of its
//!   cloud. There its edge is soft and wide, and fades away into the sky;
//!   among the others it is as firm as it was ([`FIRM`]), so that a cloud
//!   keeps its billows and loses its outline;
//! - **the shade under a billow** ([`CREASE`]): a ball is darker just under
//!   the edge of a nearer one;
//! - **a billow's own top and underside** ([`BILLOW_LIFT`]): each ball is
//!   lighter toward its top as the eye sees it and darker under.
//!
//! The last two are added to how brightly the cloud is lit (a corner's
//! first colour), and cost the shader nothing.
//!
//! **No more of the sky than before**: the balls of the first sky of
//! 2026-12-02 covered 7,715 square degrees between them, as the eye sees
//! them, 2,722 in the one look of the camera's with the most in it, and how
//! much is drawn see-through is what the clouds cost; a test keeps these
//! under that. (The patches overhead are in no look with the towers.)

use std::f32::consts::TAU;

use bevy::math::{Vec2, Vec3};

use super::{dir_from_elev_azim, hash01, smoothstep};

/// How wide a ball's soft edge is among the others of its cloud: how
/// squarely a point of it has to face the eye to be all there (at 0.36,
/// the outer fifteenth of it is soft). Where it is the edge of the whole
/// cloud it is wider (`clouds.wgsl`, `OUTER_SOFT`).
const FIRM: f32 = 0.36;
/// And of a small ball lying on the face of a bigger.
const MELTING: f32 = 0.7;
/// How far out from the edge of a ball the one behind it is in its shade,
/// as a share of the nearer ball's reach; and how deep that shade is, as
/// so much of the way from a cloud's lit colour to its shaded.
const CREASE_REACH: f32 = 0.55;
const CREASE: f32 = 0.26;
/// How much lighter the top of each ball is than its middle, as the eye
/// sees it, and its underside darker, by the same measure: a billow, lit
/// from the sky above it whatever the sun does.
const BILLOW_LIFT: f32 = 0.13;
/// And how much darker the middle of a ball seen from under is than its
/// edge, for a cloud overhead.
const PATCH_SHADE: f32 = 0.2;

/// How many times round the sky in an hour each ring of clouds drifts, the
/// nearer the quicker: a whole number each, the frame's time going back to
/// nothing every hour (`clouds.wgsl`). Twice what they were until later on
/// 2026-12-02 (1, 2 and 3; Hajun: "i want the cloud to move a bit more"):
/// the far ones cross the screen in eight minutes, the near in under three.
const FAR_DRIFT: f32 = 2.0;
const LOWER_DRIFT: f32 = 4.0;
const HIGH_DRIFT: f32 = 6.0;
const OVERHEAD_DRIFT: f32 = 5.0;

/// The mesh's corners and faces, as `dome` hands them to Bevy.
pub(super) struct Built {
    pub(super) positions: Vec<[f32; 3]>,
    pub(super) normals: Vec<[f32; 3]>,
    pub(super) whole: Vec<[f32; 4]>,
    pub(super) uvs: Vec<[f32; 2]>,
    pub(super) colours: Vec<[f32; 4]>,
    pub(super) indices: Vec<u32>,
}

/// One ball of a cloud, in the cloud's own measure: across it, up from its
/// foot, and away from the eye.
#[derive(Clone, Copy, Debug)]
struct Puff {
    middle: Vec3,
    reach: Vec3,
    /// How wide its soft edge is ([`FIRM`]).
    soft: f32,
    /// How solid it is at most.
    solid: f32,
    /// How much of a billow's dark underside it has ([`BILLOW_LIFT`]): a
    /// small ball lying on the face of a bigger has none, or it is a spot
    /// with a dark rim under it.
    under: f32,
}

impl Puff {
    fn round(x: f32, y: f32, z: f32, reach: f32) -> Self {
        Self {
            middle: Vec3::new(x, y, z),
            reach: Vec3::new(reach, reach * 0.86, reach * 0.9),
            soft: FIRM,
            solid: 1.0,
            under: 1.0,
        }
    }

    /// A bud, or a billow lying on the face of the cloud: soft all round,
    /// so that it melts into what it lies on, and with no dark underside.
    fn melting(mut self) -> Self {
        self.soft = MELTING;
        self.under = 0.0;
        self
    }
}

/// What kind of cloud one is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Heap,
    Tower,
    Bank,
    Tuft,
    Streak,
    Scrap,
    /// The one cloud that is a heart.
    Heart,
    /// A cloud high overhead, seen from under it.
    Patch,
}

/// A cloud: what it is made of, where it hangs, and how it goes.
#[derive(Clone, Debug)]
struct Cloud {
    kind: Kind,
    puffs: Vec<Puff>,
    /// Whether it stands on a flat foot, nothing of it under that.
    footed: bool,
    azimuth: f32,
    /// How high its foot hangs.
    elevation: f32,
    distance: f32,
    /// How far it is turned about its own upright, from lying square to
    /// the eye.
    yaw: f32,
    /// How many times round the sky it drifts in an hour: a whole number,
    /// the frame's time going back to nothing every hour (`clouds.wgsl`).
    drift: f32,
    /// How brightly it is lit beside the rest, about 1.
    bright: f32,
    /// How much of the soft edge a whole cloud has it has, from 0, none: as
    /// firm round its outline as its balls are among each other.
    edge: f32,
    /// How far off it is, from 0 to 1: how much of the low sky's colour it
    /// takes.
    far: f32,
}

impl Cloud {
    /// The two level ways of it: along it, and away from the eye.
    /// (Along, up and away as a right hand has them, so that a ball's faces
    /// still face out of it: mirrored, every one would face in, and none be
    /// drawn.)
    fn ways(&self) -> (Vec3, Vec3) {
        let (sin, cos) = self.azimuth.sin_cos();
        let along = Vec3::new(sin, 0.0, -cos);
        let away = Vec3::new(cos, 0.0, sin);
        let (s, c) = self.yaw.sin_cos();
        (along * c + away * s, away * c - along * s)
    }

    fn foot(&self) -> Vec3 {
        dir_from_elev_azim(self.elevation, self.azimuth) * self.distance
    }

    /// From its least to its most, each way, in its own measure.
    fn reaches(&self) -> (Vec3, Vec3) {
        let mut least = Vec3::splat(f32::INFINITY);
        let mut most = Vec3::splat(f32::NEG_INFINITY);
        for puff in &self.puffs {
            least = least.min(puff.middle - puff.reach);
            most = most.max(puff.middle + puff.reach);
        }
        if self.footed {
            least.y = least.y.max(0.0);
        }
        (least, most)
    }

    fn width(&self) -> f32 {
        let (least, most) = self.reaches();
        most.x - least.x
    }
}

/// Throws of a die, the same every time for the same seed.
struct Dice {
    seed: u32,
    thrown: u32,
}

impl Dice {
    fn new(seed: u32) -> Self {
        Self { seed, thrown: 0 }
    }

    fn roll(&mut self) -> f32 {
        self.thrown += 1;
        hash01(self.seed, self.thrown)
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }

    /// Either side of nothing, as far as `spread`.
    fn about(&mut self, spread: f32) -> f32 {
        (self.roll() * 2.0 - 1.0) * spread
    }

    fn chance(&mut self, share: f32) -> bool {
        self.roll() < share
    }

    fn upto(&mut self, low: u32, high: u32) -> u32 {
        low + (self.roll() * (high - low + 1) as f32).min((high - low) as f32) as u32
    }
}

// ------------------------------------------------------------- the kinds

/// A heap: a row of balls along its foot, bigger toward where it is
/// highest, which is seldom its middle, more heaped on those, and a top on
/// the biggest; smooth, or budded all over, as it is thrown.
fn heap(dice: &mut Dice, width: f32) -> Vec<Puff> {
    let along = dice.upto(3, 6);
    let peak = dice.between(0.24, 0.76);
    let knobbly = dice.between(0.0, 0.7);
    let mut puffs = Vec::new();
    for i in 0..along {
        let share = (i as f32 + 0.5) / along as f32;
        let off = if share < peak { (peak - share) / peak } else { (share - peak) / (1.0 - peak) };
        let swell = 1.0 - off * off * 0.78;
        let reach = width / along as f32 * dice.between(0.62, 0.88) * (0.64 + 0.58 * swell);
        let x = (share - 0.5) * width * 0.88 + dice.about(reach * 0.15);
        let z = dice.about(reach * 0.25);
        let mut foot = Puff::round(x, reach * 0.4, z, reach);
        foot.reach.y = reach * dice.between(0.74, 0.9);
        puffs.push(foot);
        if swell > 0.45 {
            let upper = reach * dice.between(0.58, 0.82);
            let over = Puff::round(
                x + dice.about(reach * 0.4),
                foot.middle.y + reach * dice.between(0.6, 0.82),
                z + reach * 0.25,
                upper,
            );
            puffs.push(over);
            if swell > 0.8 && dice.chance(0.6) {
                let crown = upper * dice.between(0.56, 0.78);
                puffs.push(Puff::round(
                    over.middle.x + dice.about(upper * 0.4),
                    over.middle.y + upper * dice.between(0.6, 0.78),
                    over.middle.z + upper * 0.2,
                    crown,
                ));
            }
        }
    }
    // A billow or two in front of it, low down.
    for _ in 0..dice.upto(0, 2) {
        let reach = width * dice.between(0.09, 0.14);
        puffs.push(Puff::round(dice.about(width * 0.3), reach * 0.5, -reach * 1.3, reach));
    }
    knobs(dice, &mut puffs, knobbly);
    puffs
}

/// Small balls budding out of the upper side of the balls there are: of
/// so great a share of them.
fn knobs(dice: &mut Dice, puffs: &mut Vec<Puff>, share: f32) {
    for i in 0..puffs.len() {
        let under = puffs[i];
        if !dice.chance(share) {
            continue;
        }
        // Behind the ball it buds from, so that it shows over that ball's
        // edge and not as a spot on its face.
        let lean = dice.about(1.1);
        let out = Vec3::new(lean.sin(), lean.cos(), 0.0);
        let reach = under.reach.x * dice.between(0.36, 0.52);
        let at = under.middle + out * under.reach * 0.92;
        puffs.push(Puff::round(at.x, at.y.max(reach * 0.4), under.middle.z + under.reach.z * 0.3, reach).melting());
    }
}

/// A tower: rows of balls one on another, each row narrower than the one
/// under it and a little to one side of it, billows in front, and buds on
/// some. (A column of balls, each on the last, tried first, was a snowman.)
fn tower(dice: &mut Dice, width: f32) -> Vec<Puff> {
    let mut puffs = Vec::new();
    let rows = dice.upto(3, 5);
    let lean = dice.about(0.12);
    let narrows = dice.between(0.6, 0.76);
    let mut across = width;
    let mut middle = 0.0;
    let mut foot = 0.0;
    for row in 0..rows {
        let count = ((across / width * 4.0).round() as u32).max(1);
        let reach = (across / count as f32 * dice.between(0.64, 0.74)).min(width * 0.21);
        for i in 0..count {
            let share = (i as f32 + 0.5) / count as f32;
            let ball = reach * dice.between(0.84, 1.16);
            puffs.push(Puff::round(
                middle + (share - 0.5) * across * 0.78 + dice.about(ball * 0.22),
                foot + ball * dice.between(0.36, 0.56),
                row as f32 * 1.6 + dice.about(ball * 0.25),
                ball,
            ));
        }
        // A billow in front of the row, between two of its balls.
        if row + 1 < rows && dice.chance(0.5) {
            let ball = reach * dice.between(0.7, 0.92);
            let billow = Puff::round(
                middle + dice.about(across * 0.32),
                foot + ball * dice.between(0.3, 0.5),
                row as f32 * 1.6 - reach * 0.9,
                ball,
            );
            puffs.push(if row == 0 { billow } else { billow.melting() });
        }
        foot += reach * dice.between(0.78, 1.0);
        middle += lean * across + dice.about(across * 0.06);
        across *= narrows;
    }
    knobs(dice, &mut puffs, 0.3);
    puffs
}

/// A bank: a long low row of balls, rising and falling along it, its ends
/// tapering away.
fn bank(dice: &mut Dice, width: f32) -> Vec<Puff> {
    let along = dice.upto(7, 11);
    let waves = dice.between(1.1, 2.4);
    let phase = dice.roll() * TAU;
    let mut puffs = Vec::new();
    for i in 0..along {
        let share = (i as f32 + 0.5) / along as f32;
        let taper = smoothstep(0.0, 0.22, share) * smoothstep(1.0, 0.78, share);
        let wave = 0.5 + 0.5 * (share * waves * TAU + phase).sin();
        let high = taper * (0.35 + 0.65 * wave);
        let reach = width / along as f32 * dice.between(0.72, 0.95) * (0.55 + 0.7 * high);
        let x = (share - 0.5) * width * 0.92 + dice.about(reach * 0.2);
        let z = dice.about(reach * 0.3);
        let mut foot = Puff::round(x, reach * 0.34, z, reach);
        foot.reach.x = reach * 1.2;
        foot.reach.y = reach * dice.between(0.7, 0.86);
        puffs.push(foot);
        if high > 0.62 && dice.chance(0.6) {
            let upper = reach * dice.between(0.5, 0.72);
            puffs.push(Puff::round(
                x + dice.about(reach * 0.5),
                foot.middle.y + reach * dice.between(0.5, 0.7),
                z + reach * 0.2,
                upper,
            ));
        }
    }
    puffs
}

/// A tuft: one ball, a smaller at one side of it or at both, and as often
/// as not one in front or on top.
fn tuft(dice: &mut Dice, width: f32) -> Vec<Puff> {
    let reach = width * dice.between(0.3, 0.36);
    let mut puffs = vec![Puff::round(dice.about(width * 0.06), reach * 0.45, 0.0, reach)];
    if dice.chance(0.5) {
        let front = reach * dice.between(0.5, 0.65);
        puffs.push(Puff::round(dice.about(reach * 0.6), front * 0.45, -reach, front));
    }
    for hand in [-1.0, 1.0] {
        if hand < 0.0 || dice.chance(0.8) {
            let side = reach * dice.between(0.55, 0.78);
            puffs.push(Puff::round(hand * reach * dice.between(0.78, 1.0), side * 0.4, dice.about(1.0), side));
        }
    }
    if dice.chance(0.4) {
        let bump = reach * dice.between(0.45, 0.6);
        puffs.push(Puff::round(dice.about(reach * 0.5), reach * dice.between(0.9, 1.1), 0.6, bump));
    }
    puffs
}

/// A streak: a long thin band of cloud, of low wide balls, thicker and
/// thinner along it, its ends thinning away; low in the sky, where it lies
/// level. (Long flat see-through wisps, tried first, were a string of
/// beads, each seen through the next; one long ball, a flying saucer; and
/// a band high in the sky is seen from under it, a dark stick.)
fn streak(dice: &mut Dice, length: f32) -> Vec<Puff> {
    let along = dice.upto(6, 9);
    let thick = length * dice.between(0.045, 0.065);
    let waves = dice.between(0.8, 1.9);
    let phase = dice.roll() * TAU;
    let mut puffs = Vec::new();
    for i in 0..along {
        let share = (i as f32 + 0.5) / along as f32;
        let taper = smoothstep(0.0, 0.34, share) * smoothstep(1.0, 0.66, share);
        let wave = 0.5 + 0.5 * (share * waves * TAU + phase).sin();
        let high = thick * (0.28 + 0.72 * taper * (0.5 + 0.5 * wave)) * dice.between(0.85, 1.15);
        let reach = length / along as f32 * dice.between(0.9, 1.15);
        puffs.push(Puff {
            middle: Vec3::new((share - 0.5) * length * 0.9 + dice.about(reach * 0.12), high * 0.35 + dice.about(thick * 0.12), dice.about(reach * 0.2)),
            reach: Vec3::new(reach, high, reach * 0.6),
            soft: 0.6,
            solid: 1.0,
            under: 1.0,
        });
    }
    puffs
}

/// A scrap: a shred torn off something bigger, a few small soft balls.
fn scrap(dice: &mut Dice, size: f32) -> Vec<Puff> {
    let mut puffs = Vec::new();
    let mut x = 0.0;
    for _ in 0..dice.upto(2, 4) {
        let reach = size * dice.between(0.35, 1.0);
        let mut shred = Puff::round(x, dice.about(size * 0.2), dice.about(1.0), reach);
        shred.reach.y = reach * dice.between(0.55, 0.8);
        shred.soft = dice.between(0.62, 0.85);
        puffs.push(shred);
        x += reach * dice.between(0.6, 0.95);
    }
    puffs
}

/// A heart (Hajun, 2026-12-02: "make just one of the small cloud to be a
/// cute heart shape cloud"): two round lobes side by side with the notch
/// between them, and under them balls each smaller than the last, down to
/// a point. Each in so many parts of its width: across, up from its point,
/// and its reach.
const HEART: [(f32, f32, f32); 8] = [
    (-0.25, 0.66, 0.27),
    (0.25, 0.66, 0.27),
    (0.0, 0.52, 0.25),
    (-0.18, 0.38, 0.215),
    (0.18, 0.38, 0.215),
    (-0.085, 0.22, 0.16),
    (0.085, 0.22, 0.16),
    (0.0, 0.085, 0.095),
];

fn heart(width: f32) -> Vec<Puff> {
    HEART
        .iter()
        .map(|&(x, y, reach)| Puff {
            middle: Vec3::new(x * width, y * width, 0.0),
            reach: Vec3::new(reach * width, reach * width, reach * width * 0.8),
            soft: FIRM,
            solid: 1.0,
            under: 0.4,
        })
        .collect()
}

/// A patch: a cloud high overhead, which is seen from under it. Low wide
/// balls scattered flat, the bigger toward its middle: from under, a ring
/// of round edges with its thick middle a little grey. (A heap on a flat
/// foot, seen from under, is a blot, its foot all there is of it.)
fn patch(dice: &mut Dice, width: f32) -> Vec<Puff> {
    let count = dice.upto(5, 8);
    let mut puffs = Vec::new();
    for i in 0..count {
        let out = (i as f32 / count as f32).sqrt();
        let turn = dice.roll() * TAU;
        let reach = width * dice.between(0.2, 0.3) * (1.0 - 0.5 * out);
        puffs.push(Puff {
            middle: Vec3::new(turn.cos() * out * width * 0.38, dice.about(reach * 0.15), turn.sin() * out * width * 0.3),
            reach: Vec3::new(reach, reach * 0.45, reach),
            soft: FIRM,
            solid: 1.0,
            under: 1.0,
        });
    }
    puffs
}

// ------------------------------------------------------- the sky of them

/// One cloud asked for in a ring of them: its kind, how wide (from, to),
/// how high its foot hangs in degrees (from, to), and how much clear sky
/// comes before it, beside the others' shares.
struct Order {
    kind: Kind,
    width: (f32, f32),
    elevation: (f32, f32),
    gap: f32,
}

const fn order(kind: Kind, width: (f32, f32), elevation: (f32, f32), gap: f32) -> Order {
    Order {
        kind,
        width,
        elevation,
        gap,
    }
}

/// A ring of clouds round the sky, all drifting at one pace.
struct Ring {
    seed: u32,
    /// Where round the sky the first of them hangs, in turns.
    start: f32,
    drift: f32,
    distance: (f32, f32),
    bright: (f32, f32),
    far: (f32, f32),
}

/// The balls of a cloud of a kind, `width` across, and whether it stands on
/// a flat foot.
fn made(dice: &mut Dice, kind: Kind, width: f32) -> (Vec<Puff>, bool) {
    let mut puffs = match kind {
        Kind::Heap => heap(dice, width),
        Kind::Tower => tower(dice, width),
        Kind::Bank => bank(dice, width),
        Kind::Tuft => tuft(dice, width),
        Kind::Streak => streak(dice, width),
        Kind::Scrap => scrap(dice, width),
        Kind::Heart => heart(width),
        Kind::Patch => patch(dice, width),
    };
    // As often the other way round.
    if dice.chance(0.5) {
        for puff in &mut puffs {
            puff.middle.x = -puff.middle.x;
        }
    }
    (puffs, !matches!(kind, Kind::Streak | Kind::Scrap | Kind::Heart | Kind::Patch))
}

/// Hangs a ring of clouds, as `orders` ask for them one after another
/// round the sky, with shreds beside the big ones.
fn ring(all: &mut Vec<Cloud>, ring: &Ring, orders: &[Order]) {
    let mut dice = Dice::new(ring.seed);
    let mut clouds: Vec<Cloud> = orders
        .iter()
        .map(|order| {
            let width = dice.between(order.width.0, order.width.1);
            let (puffs, footed) = made(&mut dice, order.kind, width);
            Cloud {
                kind: order.kind,
                puffs,
                footed,
                azimuth: 0.0,
                elevation: dice.between(order.elevation.0, order.elevation.1).to_radians(),
                distance: dice.between(ring.distance.0, ring.distance.1),
                yaw: if order.kind == Kind::Streak { 0.0 } else { dice.about(0.3) },
                drift: ring.drift,
                bright: dice.between(ring.bright.0, ring.bright.1),
                edge: 1.0,
                far: dice.between(ring.far.0, ring.far.1),
            }
        })
        .collect();
    // Round the sky: each as wide as it is, and the clear sky between
    // shared out as the orders ask.
    let across = |cloud: &Cloud| cloud.width() / cloud.distance;
    let taken: f32 = clouds.iter().map(across).sum();
    let gaps: f32 = orders.iter().map(|order| order.gap).sum();
    let clear = (TAU - taken).max(0.0) / gaps.max(1e-3);
    let mut azimuth = ring.start * TAU;
    for (cloud, order) in clouds.iter_mut().zip(orders) {
        let half = across(cloud) * 0.5;
        azimuth += order.gap * clear + half;
        cloud.azimuth = azimuth.rem_euclid(TAU);
        azimuth += half;
    }
    // Shreds torn off the big ones, beside them.
    let mut shreds = Vec::new();
    for cloud in &clouds {
        if !matches!(cloud.kind, Kind::Heap | Kind::Tower) {
            continue;
        }
        let (least, most) = cloud.reaches();
        for _ in 0..dice.upto(0, 2) {
            let hand = if dice.chance(0.5) { 1.0 } else { -1.0 };
            let size = (most.x - least.x) * dice.between(0.07, 0.12);
            let (puffs, footed) = made(&mut dice, Kind::Scrap, size);
            let beside = (most.x - least.x) * dice.between(0.5, 0.68) / cloud.distance;
            let up = most.y * dice.between(0.15, 0.7) / cloud.distance;
            shreds.push(Cloud {
                kind: Kind::Scrap,
                puffs,
                footed,
                azimuth: (cloud.azimuth + hand * beside).rem_euclid(TAU),
                elevation: cloud.elevation + up,
                distance: cloud.distance - 3.0,
                yaw: 0.0,
                ..cloud.clone()
            });
        }
    }
    all.append(&mut clouds);
    all.append(&mut shreds);
}

/// Every cloud in the sky: the big ones far off along the horizon, their
/// feet in the haze; heaps, banks and tufts over the lower sky; small ones
/// higher up, nearer; each ring drifting the same way, the nearer the
/// quicker; one heart among the lower sky's; and patches high overhead,
/// which are made to be seen from under (a heap seen from right underneath
/// is a blot).
fn sky_of_clouds() -> Vec<Cloud> {
    use Kind::*;
    let mut all = Vec::new();
    // Far off along the horizon, their feet in the haze.
    ring(
        &mut all,
        &Ring {
            seed: 11,
            start: 0.03,
            drift: FAR_DRIFT,
            distance: (126.0, 138.0),
            bright: (0.96, 1.02),
            far: (0.3, 0.46),
        },
        &[
            order(Tower, (62.0, 74.0), (2.6, 4.0), 1.0),
            order(Bank, (72.0, 92.0), (2.6, 4.2), 0.6),
            order(Heap, (38.0, 50.0), (3.0, 6.0), 1.6),
            order(Tower, (40.0, 50.0), (2.6, 4.0), 0.5),
            order(Streak, (60.0, 84.0), (7.0, 10.0), 0.3),
            order(Bank, (54.0, 70.0), (2.6, 4.0), 1.6),
            order(Heap, (46.0, 60.0), (3.0, 5.5), 0.7),
            order(Tower, (50.0, 62.0), (2.6, 4.0), 1.4),
            order(Bank, (70.0, 90.0), (2.6, 4.0), 0.5),
            order(Heap, (30.0, 40.0), (3.5, 6.0), 0.9),
        ],
    );
    // Over the lower sky.
    ring(
        &mut all,
        &Ring {
            seed: 23,
            start: 0.11,
            drift: LOWER_DRIFT,
            distance: (106.0, 120.0),
            bright: (0.97, 1.04),
            far: (0.08, 0.24),
        },
        &[
            order(Heap, (36.0, 48.0), (10.0, 16.0), 1.0),
            order(Tuft, (13.0, 18.0), (17.0, 23.0), 0.6),
            order(Tuft, (9.0, 13.0), (13.0, 19.0), 0.25),
            order(Streak, (56.0, 76.0), (8.0, 12.0), 0.9),
            order(Bank, (34.0, 46.0), (14.0, 20.0), 0.8),
            order(Tower, (30.0, 38.0), (9.0, 13.0), 0.8),
            order(Tuft, (14.0, 19.0), (19.0, 25.0), 0.5),
            order(Heap, (26.0, 34.0), (12.0, 20.0), 1.3),
            order(Tuft, (10.0, 14.0), (11.0, 16.0), 0.9),
            order(Tuft, (15.0, 20.0), (15.0, 21.0), 0.2),
            order(Heap, (40.0, 52.0), (10.0, 15.0), 1.1),
            order(Bank, (30.0, 40.0), (17.0, 23.0), 0.7),
            order(Tuft, (12.0, 16.0), (20.0, 26.0), 0.6),
        ],
    );
    // And higher up, nearer: small ones.
    ring(
        &mut all,
        &Ring {
            seed: 37,
            start: 0.2,
            drift: HIGH_DRIFT,
            distance: (90.0, 100.0),
            bright: (0.99, 1.04),
            far: (0.03, 0.06),
        },
        &[
            order(Tuft, (12.0, 16.0), (30.0, 40.0), 1.0),
            order(Heap, (20.0, 27.0), (29.0, 36.0), 1.2),
            order(Tuft, (8.0, 11.0), (33.0, 42.0), 0.5),
            order(Tuft, (9.0, 12.0), (34.0, 44.0), 0.9),
            order(Tuft, (13.0, 17.0), (29.0, 35.0), 0.3),
            order(Heap, (22.0, 30.0), (31.0, 40.0), 1.6),
            order(Bank, (24.0, 32.0), (30.0, 38.0), 1.1),
            order(Tuft, (10.0, 14.0), (36.0, 44.0), 0.7),
        ],
    );
    // One small heart, in the widest clear stretch of the lower sky's ring,
    // square to the eye, its outline firmer than a cloud's so that it is a
    // heart.
    let mut lower: Vec<(f32, f32)> = all
        .iter()
        .filter(|cloud| cloud.drift == LOWER_DRIFT && cloud.kind != Scrap)
        .map(|cloud| (cloud.azimuth, cloud.width() / cloud.distance * 0.5))
        .collect();
    lower.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut clear = (0.0f32, 0.0f32);
    for (i, &(azimuth, half)) in lower.iter().enumerate() {
        let (next, next_half) = lower[(i + 1) % lower.len()];
        let from = azimuth + half;
        let wide = (next - next_half - from).rem_euclid(TAU);
        if wide > clear.0 {
            clear = (wide, from + wide * 0.5);
        }
    }
    all.push(Cloud {
        kind: Heart,
        puffs: heart(13.0),
        footed: false,
        azimuth: clear.1.rem_euclid(TAU),
        elevation: 22.0f32.to_radians(),
        distance: 112.0,
        yaw: 0.0,
        drift: LOWER_DRIFT,
        bright: 1.04,
        edge: 0.35,
        far: 0.08,
    });
    // And high overhead, where there were none until later on 2026-12-02
    // (Hajun: "it seems there is not much cloud directly above the sky, so
    // add some cloud above too"): patches, seen from under them. Each so
    // far round the sky and so high, in degrees, and so wide.
    let mut dice = Dice::new(53);
    for (round, up, width) in [
        (40.0f32, 77.0f32, 19.0),
        (84.0, 66.0, 24.0),
        (124.0, 56.0, 30.0),
        (166.0, 71.0, 22.0),
        (204.0, 55.0, 32.0),
        (240.0, 67.0, 25.0),
        (278.0, 78.0, 20.0),
        (306.0, 58.0, 30.0),
        (338.0, 69.0, 22.0),
        (4.0, 84.0, 16.0),
    ] {
        let (puffs, footed) = made(&mut dice, Patch, width);
        all.push(Cloud {
            kind: Patch,
            puffs,
            footed,
            azimuth: (round + dice.about(8.0)).to_radians().rem_euclid(TAU),
            elevation: (up + dice.about(2.0)).to_radians(),
            distance: dice.between(84.0, 90.0),
            yaw: dice.roll() * TAU,
            drift: OVERHEAD_DRIFT,
            bright: dice.between(1.0, 1.04),
            edge: 1.0,
            far: 0.0,
        });
    }
    all
}

// ------------------------------------------------------------ hanging it

/// A ball of a cloud where it hangs in the sky, with what its corners are
/// told.
struct Hung {
    #[cfg(test)]
    kind: Kind,
    /// How far its middle is from the middle of the sky.
    out: f32,
    /// How much of the sky it covers, in square degrees.
    #[cfg(test)]
    spread: f32,
    positions: Vec<[f32; 3]>,
    /// The way each corner of the ball faces, as a round ball's would.
    normals: Vec<[f32; 3]>,
    /// The way the whole cloud faces at each corner, taken as one long
    /// rounded shape, which the shader lights it by for the most part, so
    /// that a cloud is lit as one heap and not as so many balls; and,
    /// fourth, how much of the edge of the whole cloud the corner is, as
    /// the eye sees it: 1 with only sky behind it, 0 over another ball of
    /// its own cloud.
    whole: Vec<[f32; 4]>,
    /// How many times round the sky an hour the cloud drifts; and how high
    /// in its cloud the corner is, from 0 at the foot to 1 at the top.
    uvs: Vec<[f32; 2]>,
    /// How brightly the corner is lit, about 1 ([`BILLOW_LIFT`],
    /// [`CREASE`]); how far off the cloud is; how wide the ball's soft edge
    /// is; and how solid the ball is at most.
    colours: Vec<[f32; 4]>,
}

/// How the eye, in the middle of the sky, sees a cloud: the way to it, and
/// across and up what it sees.
struct View {
    toward: Vec3,
    right: Vec3,
    up: Vec3,
}

impl View {
    /// Where `point` of the sky is in what the eye sees: across and up, at
    /// one step away.
    fn seen(&self, point: Vec3) -> Vec2 {
        Vec2::new(point.dot(self.right), point.dot(self.up)) / point.dot(self.toward)
    }
}

/// The outline of a ball as the eye sees it: a long round.
struct Outline {
    middle: Vec2,
    xx: f32,
    xy: f32,
    yy: f32,
    #[cfg(test)]
    spread: f32,
}

impl Outline {
    /// Of a ball whose middle is at `middle`, reaching `ways` each way.
    fn of(ways: [Vec3; 3], middle: Vec3, view: &View) -> Self {
        let depth = middle.dot(view.toward);
        let flat = |way: Vec3| Vec2::new(way.dot(view.right), way.dot(view.up)) / depth;
        let [a, b, c] = ways.map(flat);
        let xx = a.x * a.x + b.x * b.x + c.x * c.x;
        let xy = a.x * a.y + b.x * b.y + c.x * c.y;
        let yy = a.y * a.y + b.y * b.y + c.y * c.y;
        let det = (xx * yy - xy * xy).max(1e-12);
        Self {
            middle: view.seen(middle),
            xx: yy / det,
            xy: -xy / det,
            yy: xx / det,
            #[cfg(test)]
            spread: std::f32::consts::PI * det.sqrt() * 57.295_78 * 57.295_78,
        }
    }

    /// How far out of its middle `point` is: 1 on its edge.
    fn out(&self, point: Vec2) -> f32 {
        let off = point - self.middle;
        (self.xx * off.x * off.x + 2.0 * self.xy * off.x * off.y + self.yy * off.y * off.y)
            .max(0.0)
            .sqrt()
    }
}

/// How well a ball hides what is behind it: the softer its edge, the less.
fn hides(puff: &Puff) -> f32 {
    (1.4 - puff.soft).clamp(0.0, 1.0) * puff.solid
}

/// Hangs a cloud: each of its balls where it is in the sky, with what each
/// corner is told.
fn hang(cloud: &Cloud, corners: &[Vec3], hung: &mut Vec<Hung>) {
    let (along, away) = cloud.ways();
    let foot = cloud.foot();
    let place = |local: Vec3| foot + along * local.x + Vec3::Y * local.y + away * local.z;
    let turned = |way: Vec3| along * way.x + Vec3::Y * way.y + away * way.z;
    let (least, most) = cloud.reaches();
    let size = most - least;
    // The whole cloud as one long rounded shape, from a little way up it.
    let middle = Vec3::new((least.x + most.x) * 0.5, least.y + size.y * 0.25, (least.z + most.z) * 0.5);
    let one_shape = Vec3::new(size.x * 0.5, size.y * 0.85, (size.z * 0.5).max(size.x * 0.2));
    // And as the eye sees it, which it does from the one place always.
    let toward = place(Vec3::new(middle.x, least.y + size.y * 0.5, middle.z)).normalize();
    // (Straight overhead there is no across to be had from up: the
    // cloud's own way along does.)
    let right = Vec3::Y.cross(toward).try_normalize().unwrap_or(along);
    let view = View {
        toward,
        right,
        up: toward.cross(right),
    };
    let outlines: Vec<Outline> = cloud
        .puffs
        .iter()
        .map(|puff| {
            Outline::of(
                [along * puff.reach.x, Vec3::Y * puff.reach.y, away * puff.reach.z],
                place(puff.middle),
                &view,
            )
        })
        .collect();
    let outs: Vec<f32> = cloud.puffs.iter().map(|puff| place(puff.middle).length()).collect();
    for (i, puff) in cloud.puffs.iter().enumerate() {
        let mut ball = Hung {
            #[cfg(test)]
            kind: cloud.kind,
            out: outs[i],
            #[cfg(test)]
            spread: outlines[i].spread,
            positions: Vec::with_capacity(corners.len()),
            normals: Vec::with_capacity(corners.len()),
            whole: Vec::with_capacity(corners.len()),
            uvs: Vec::with_capacity(corners.len()),
            colours: Vec::with_capacity(corners.len()),
        };
        for &corner in corners {
            // Nothing of a ball hangs under a cloud's foot: what would is
            // pressed flat against it, so that the cloud stands on a flat
            // foot, which from underneath is its dark underside. (Faded
            // out there instead, the first clouds were hollow from below:
            // arcs, the far side of each ball not being drawn.)
            let mut local = puff.middle + corner * puff.reach;
            if cloud.footed {
                local.y = local.y.max(0.0);
            }
            let position = place(local);
            // (The way out of the one rounded shape, and no more: with the
            // way out of its neighbours mixed in, a ball that stood partly
            // in another was lit from inside that one, and dark.)
            let from_middle = local - middle;
            let mut whole = (from_middle / (one_shape * one_shape)).normalize_or(corner);
            if cloud.kind == Kind::Patch {
                // Seen from under, and thin: lit as its top is, the light
                // coming through it.
                whole = Vec3::new(whole.x, whole.y.abs() + 0.6, whole.z).normalize();
            }
            let seen = view.seen(position);
            // Behind this corner, as the eye sees it, another ball of its
            // cloud, or only sky.
            let mut covered = 0.0f32;
            // In the shade of a nearer ball of its cloud, just outside that
            // ball's edge as the eye sees it: what gives a heap its billows.
            let mut creased = 0.0f32;
            for (j, other) in cloud.puffs.iter().enumerate() {
                if j != i {
                    let out = outlines[j].out(seen);
                    covered = covered.max((1.0 - smoothstep(0.6, 0.98, out)) * hides(other));
                    if outs[j] < outs[i] {
                        // Deep under the nearer ball, the light coming
                        // from above more often than not; over it and
                        // beside it, where the further ball rises behind
                        // it, faint and wide (as deep there, the further
                        // balls were dark all over, holes in the cloud).
                        let under = smoothstep(-0.15, -0.85, (seen.y - outlines[j].middle.y) * outlines[j].yy.sqrt());
                        let reach = CREASE_REACH * (2.0 - under);
                        let shade = (1.0 - smoothstep(1.0, 1.0 + reach, out)) * (0.14 + 0.86 * under);
                        creased = creased.max(shade * hides(other));
                    }
                }
            }
            let height = if cloud.footed {
                local.y / most.y.max(1e-3)
            } else {
                // Clear of the foot's shade, and of where a low cloud's
                // foot thins away (`clouds.wgsl`): it has none.
                0.4 + 0.6 * (local.y - least.y) / size.y.max(1e-3)
            };
            ball.positions.push(position.to_array());
            ball.normals.push(turned(corner).to_array());
            ball.whole.push(turned(whole).extend((1.0 - covered) * cloud.edge).to_array());
            ball.uvs.push([cloud.drift, height]);
            let lifted = if cloud.kind == Kind::Patch {
                // From under there is no top to a ball: its thick middle a
                // little grey, its thin edge light; and no ball's shade to
                // one side of it.
                creased *= 0.4;
                (0.3 - turned(corner).dot(-view.toward).max(0.0)) * PATCH_SHADE
            } else {
                let up = turned(corner).dot(view.up);
                up * BILLOW_LIFT * if up < 0.0 { puff.under } else { 1.0 }
            };
            ball.colours.push([cloud.bright + lifted - creased * CREASE, cloud.far, puff.soft, puff.solid]);
        }
        hung.push(ball);
    }
}

/// A ball: the corners of a twenty-sided shape whose every side is cut
/// into nine, 92 of them, each as far from the middle as the rest, and its
/// faces, each wound to face out.
fn ball() -> (Vec<Vec3>, Vec<u32>) {
    const CUTS: u32 = 3;
    let t = (1.0 + 5.0f32.sqrt()) / 2.0;
    let twelve = [
        Vec3::new(-1.0, t, 0.0),
        Vec3::new(1.0, t, 0.0),
        Vec3::new(-1.0, -t, 0.0),
        Vec3::new(1.0, -t, 0.0),
        Vec3::new(0.0, -1.0, t),
        Vec3::new(0.0, 1.0, t),
        Vec3::new(0.0, -1.0, -t),
        Vec3::new(0.0, 1.0, -t),
        Vec3::new(t, 0.0, -1.0),
        Vec3::new(t, 0.0, 1.0),
        Vec3::new(-t, 0.0, -1.0),
        Vec3::new(-t, 0.0, 1.0),
    ];
    let twenty: [[usize; 3]; 20] = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    let mut corners: Vec<Vec3> = Vec::new();
    let mut faces = Vec::new();
    let mut corner = |at: Vec3| -> u32 {
        let at = at.normalize();
        match corners.iter().position(|have| have.distance_squared(at) < 1e-8) {
            Some(index) => index as u32,
            None => {
                corners.push(at);
                corners.len() as u32 - 1
            }
        }
    };
    for [a, b, c] in twenty {
        let (a, b, c) = (twelve[a], twelve[b], twelve[c]);
        let mut at = |i: u32, j: u32| {
            let (u, v) = (i as f32 / CUTS as f32, j as f32 / CUTS as f32);
            corner(a * (1.0 - u - v) + b * u + c * v)
        };
        for i in 0..CUTS {
            for j in 0..CUTS - i {
                faces.extend([at(i, j), at(i + 1, j), at(i, j + 1)]);
                if i + j < CUTS - 1 {
                    faces.extend([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
        }
    }
    (corners, faces)
}

/// Every ball of every cloud, hung, the furthest first.
fn hung_clouds() -> Vec<Hung> {
    let (corners, _) = ball();
    let mut hung = Vec::new();
    for cloud in sky_of_clouds() {
        hang(&cloud, &corners, &mut hung);
    }
    hung.sort_by(|a, b| b.out.total_cmp(&a.out));
    hung
}

/// Every cloud, as one mesh's corners and faces, the furthest ball first:
/// seen from the middle of them, which is where the camera always is, that
/// is the order to draw them in from anywhere.
pub(super) fn build() -> Built {
    let (_, faces) = ball();
    let hung = hung_clouds();
    let corners: usize = hung.iter().map(|ball| ball.positions.len()).sum();
    let mut built = Built {
        positions: Vec::with_capacity(corners),
        normals: Vec::with_capacity(corners),
        whole: Vec::with_capacity(corners),
        uvs: Vec::with_capacity(corners),
        colours: Vec::with_capacity(corners),
        indices: Vec::with_capacity(faces.len() * hung.len()),
    };
    for ball in hung {
        let first = built.positions.len() as u32;
        built.indices.extend(faces.iter().map(|index| first + index));
        built.positions.extend(ball.positions);
        built.normals.extend(ball.normals);
        built.whole.extend(ball.whole);
        built.uvs.extend(ball.uvs);
        built.colours.extend(ball.colours);
    }
    built
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    const KINDS: [Kind; 8] = [
        Kind::Heap,
        Kind::Tower,
        Kind::Bank,
        Kind::Tuft,
        Kind::Streak,
        Kind::Scrap,
        Kind::Heart,
        Kind::Patch,
    ];

    #[test]
    fn a_ball_has_92_corners_and_every_face_of_it_faces_out() {
        let (corners, faces) = ball();
        assert_eq!(corners.len(), 92);
        assert_eq!(faces.len(), 180 * 3);
        for face in faces.chunks(3) {
            let [a, b, c] = [face[0], face[1], face[2]].map(|corner| corners[corner as usize]);
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0);
        }
        for corner in &corners {
            assert!((corner.length() - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn the_clouds_are_one_mesh_the_furthest_ball_first() {
        let hung = hung_clouds();
        assert!(hung.len() > 200 && hung.len() < 460, "{} balls", hung.len());
        // Furthest first: drawn in that order from the middle of them, a
        // nearer ball is laid over a further.
        assert!(hung.windows(2).all(|pair| pair[0].out >= pair[1].out));
        let built = build();
        assert_eq!(built.positions.len(), hung.len() * 92);
        assert_eq!(built.indices.len(), hung.len() * 180 * 3);
        for told in [built.normals.len(), built.whole.len(), built.uvs.len(), built.colours.len()] {
            assert_eq!(told, built.positions.len());
        }
        assert!(built.indices.iter().all(|&index| (index as usize) < built.positions.len()));
        // Not so much that the sky is a tenth of what there is to draw.
        assert!(built.positions.len() < 42_000, "{}", built.positions.len());
    }

    #[test]
    fn no_two_clouds_side_by_side_are_of_a_kind_and_they_are_of_every_size() {
        // Hajun, 2026-12-02: "i think every cloud look similar. they
        // should look different."
        let clouds = sky_of_clouds();
        for kind in KINDS {
            let count = clouds.iter().filter(|cloud| cloud.kind == kind).count();
            // (One heart, and only the one.)
            assert!(if kind == Kind::Heart { count == 1 } else { count >= 2 }, "{kind:?}: {count}");
            // And no kind is most of the sky.
            assert!(count * 5 < clouds.len() * 2, "{kind:?}: {count} of {}", clouds.len());
        }
        // Round each ring, as it was asked for: a neighbour of another
        // kind, but for the tufts, which come in twos.
        for drift in [FAR_DRIFT, LOWER_DRIFT, HIGH_DRIFT] {
            let mut ring: Vec<&Cloud> = clouds.iter().filter(|cloud| cloud.drift == drift && cloud.kind != Kind::Scrap).collect();
            ring.sort_by(|a, b| a.azimuth.total_cmp(&b.azimuth));
            assert!(ring.len() >= 8);
            for i in 0..ring.len() {
                let (one, next) = (ring[i], ring[(i + 1) % ring.len()]);
                assert!(one.kind != next.kind || one.kind == Kind::Tuft, "two of {:?} side by side", one.kind);
            }
            // Once round the sky and no more, with clear sky to spare.
            let taken: f32 = ring.iter().map(|cloud| cloud.width() / cloud.distance).sum();
            assert!(taken < TAU * 0.8, "{taken}");
        }
        // The widest many times the narrowest, and the highest the lowest.
        let whole: Vec<&Cloud> = clouds.iter().filter(|cloud| !matches!(cloud.kind, Kind::Scrap | Kind::Patch)).collect();
        let widths: Vec<f32> = whole.iter().map(|cloud| cloud.width() / cloud.distance).collect();
        let heights: Vec<f32> = whole.iter().map(|cloud| (cloud.reaches().1.y - cloud.reaches().0.y) / cloud.distance).collect();
        let span = |all: &[f32]| all.iter().cloned().fold(0.0, f32::max) / all.iter().cloned().fold(f32::INFINITY, f32::min);
        assert!(span(&widths) > 6.0, "{}", span(&widths));
        assert!(span(&heights) > 6.0, "{}", span(&heights));
        // A tower is about as high as it is wide; a bank and a streak are
        // long and low.
        for cloud in &whole {
            let (least, most) = cloud.reaches();
            let slim = (most.y - least.y) / (most.x - least.x);
            match cloud.kind {
                Kind::Tower => assert!(slim > 0.5, "{slim}"),
                Kind::Bank => assert!(slim < 0.4, "{slim}"),
                Kind::Streak => assert!(slim < 0.16, "{slim}"),
                _ => {}
            }
        }
    }

    #[test]
    fn every_cloud_hangs_over_the_horizon_and_clear_of_the_camera() {
        for cloud in sky_of_clouds() {
            assert!(cloud.elevation > 0.03, "a cloud's foot under the horizon");
            // None but a patch, which is made to be seen from under, higher
            // than half way up the sky; and no patch right overhead, where
            // it would only turn on the spot.
            assert!(cloud.elevation < if cloud.kind == Kind::Patch { 1.48 } else { 0.9 }, "{}", cloud.elevation);
            assert_eq!(cloud.kind == Kind::Patch, cloud.elevation > 0.85);
            assert!(!cloud.puffs.is_empty());
            // Round the sky a whole number of times an hour, so that it is
            // where it was when the frame's time goes back to nothing.
            assert_eq!(cloud.drift.fract(), 0.0);
            assert!(cloud.drift >= 1.0);
            for puff in &cloud.puffs {
                assert!(puff.reach.min_element() > 0.2, "{puff:?}");
                assert!(puff.soft > 0.2 && puff.soft <= 1.0 && puff.solid > 0.5 && puff.solid <= 1.0);
            }
        }
        for ball in hung_clouds() {
            for corner in &ball.positions {
                // Nothing of the sky comes near the camera in its middle,
                // nor hangs under the horizon.
                assert!(Vec3::from(*corner).length() > 40.0, "{corner:?}");
                assert!(corner[1] > 0.0, "{corner:?}");
            }
            for normal in &ball.normals {
                assert!((Vec3::from(*normal).length() - 1.0).abs() < 1e-3);
            }
            for whole in &ball.whole {
                assert!((Vec3::new(whole[0], whole[1], whole[2]).length() - 1.0).abs() < 1e-3);
                assert!((0.0..=1.0).contains(&whole[3]));
            }
            for uv in &ball.uvs {
                assert!((-1e-4..=1.0 + 1e-4).contains(&uv[1]), "{}", uv[1]);
                // Quicker than they were, and still a whole number of
                // times round in an hour.
                assert!(uv[0] >= 2.0 && uv[0].fract() == 0.0);
            }
            for colour in &ball.colours {
                // Lit about as brightly as the rest, a billow's lift and a
                // crease's shade at most off.
                assert!(colour[0] > 0.96 - BILLOW_LIFT - CREASE - 1e-3 && colour[0] < 1.04 + BILLOW_LIFT + 1e-3, "{}", colour[0]);
            }
        }
    }

    #[test]
    fn every_ball_of_a_cloud_faces_out() {
        // Its faces wound as a ball's are, each facing the way its corners
        // do: what faces in is not drawn, and a ball hung mirrored was
        // none of it drawn (the first clouds of 2026-12-02, which were not
        // there).
        let (_, faces) = ball();
        for hung in hung_clouds().iter().step_by(7) {
            for face in faces.chunks(3) {
                let [a, b, c] = [face[0], face[1], face[2]].map(|corner| Vec3::from(hung.positions[corner as usize]));
                let facing = (b - a).cross(c - a);
                let out = [face[0], face[1], face[2]].map(|corner| Vec3::from(hung.normals[corner as usize])).iter().sum::<Vec3>();
                // (A face pressed flat against the cloud's foot still
                // faces down, as the foot of its ball did.)
                assert!(facing.dot(out) >= -1e-4);
            }
        }
    }

    /// Two balls side by side, the second a little nearer the eye, hung low
    /// in the sky.
    fn two_balls() -> (Cloud, Vec<Hung>, Vec<Vec3>) {
        let cloud = Cloud {
            kind: Kind::Tuft,
            puffs: vec![Puff::round(-3.0, 6.0, 0.0, 5.0), Puff::round(3.0, 6.0, -2.0, 5.0)],
            footed: true,
            azimuth: 0.7,
            elevation: 0.2,
            distance: 110.0,
            yaw: 0.0,
            drift: 2.0,
            bright: 1.0,
            edge: 1.0,
            far: 0.1,
        };
        let (corners, _) = ball();
        let mut hung = Vec::new();
        hang(&cloud, &corners, &mut hung);
        (cloud, hung, corners)
    }

    #[test]
    fn the_edge_of_a_cloud_is_where_only_sky_is_behind_it() {
        // Hajun, 2026-12-02: "make the cloud's outer edges more soft".
        let (cloud, hung, corners) = two_balls();
        assert!(hung[1].out < hung[0].out, "the second is the nearer");
        let (along, _) = cloud.ways();
        // (The further ball is on the left as its cloud is made, x less.)
        for (i, corner) in corners.iter().enumerate() {
            let edge = hung[0].whole[i][3];
            if corner.x < -0.6 {
                // Its far side from the other: nothing but sky behind.
                assert_eq!(edge, 1.0, "{corner}");
            }
            if corner.x > 0.75 && corner.y.abs() < 0.3 {
                // The side of it that lies over the other ball.
                assert!(edge < 0.05, "{corner}: {edge}");
            }
        }
        // Each ball alone is all edge.
        let lone = Cloud {
            puffs: vec![cloud.puffs[0]],
            ..cloud.clone()
        };
        let mut alone = Vec::new();
        hang(&lone, &corners, &mut alone);
        assert!(alone[0].whole.iter().all(|whole| whole[3] == 1.0));
        // And where each corner is told to be is where the ball is.
        let foot = cloud.foot();
        let middle = foot + along * cloud.puffs[0].middle.x + Vec3::Y * cloud.puffs[0].middle.y;
        for corner in &hung[0].positions {
            assert!(Vec3::from(*corner).distance(middle) < 5.01);
        }
    }

    #[test]
    fn a_billow_is_light_on_top_dark_under_and_shades_the_ball_behind_it() {
        let (_, hung, corners) = two_balls();
        let (further, nearer) = (&hung[0], &hung[1]);
        let top = corners.iter().position(|corner| corner.y > 0.99).or_else(|| {
            (0..corners.len()).max_by(|&a, &b| corners[a].y.total_cmp(&corners[b].y))
        });
        let top = top.unwrap();
        let bottom = (0..corners.len()).min_by(|&a, &b| corners[a].y.total_cmp(&corners[b].y)).unwrap();
        // The nearer ball is in nobody's shade: its top lighter than its
        // underside by a billow's lift each way, about.
        assert!(nearer.colours[top][0] > 1.0 + BILLOW_LIFT * 0.8);
        assert!(nearer.colours[bottom][0] < 1.0 - BILLOW_LIFT * 0.8);
        let least = |ball: &Hung| ball.colours.iter().map(|colour| colour[0]).fold(f32::INFINITY, f32::min);
        assert!(least(nearer) > 1.0 - BILLOW_LIFT - 1e-3);
        // The further is darker than that where it lies under the nearer
        // one's edge.
        assert!(least(further) < 1.0 - BILLOW_LIFT - CREASE * 0.3, "{}", least(further));
        // A bud has no dark underside.
        let bud = Puff::round(0.0, 6.0, 0.0, 2.0).melting();
        assert_eq!((bud.soft, bud.under), (MELTING, 0.0));
    }

    #[test]
    fn the_clouds_cover_no_more_of_the_sky_than_those_before_them() {
        // What is drawn see-through is what the clouds cost. The first sky
        // of 2026-12-02 (APK 76): 312 balls, 7,715 square degrees between
        // them as the eye sees them, and 2,722 in the one look with the
        // most in it, the camera's 98 degrees by 66. (7,975 and 2,747 by a
        // rougher sum, until the clouds overhead wanted a look that could
        // be up.)
        let hung = hung_clouds();
        let spread: f32 = hung.iter().map(|ball| ball.spread).sum();
        assert!(spread < 7_715.0, "{spread}");
        let (across, up) = (49.0f32.to_radians().tan(), 33.0f32.to_radians().tan());
        let mut most = 0.0f32;
        for pitch in (0..90).step_by(5) {
            for round in (0..360).step_by(5) {
                let (pitch, round) = ((pitch as f32).to_radians(), (round as f32).to_radians());
                let forward = dir_from_elev_azim(pitch, round);
                let right = Vec3::new(-round.sin(), 0.0, round.cos());
                let over = forward.cross(right);
                let over = if over.y < 0.0 { -over } else { over };
                let inside: f32 = hung
                    .iter()
                    .filter(|ball| {
                        let way = Vec3::from(ball.positions[0]).normalize();
                        let ahead = way.dot(forward);
                        ahead > 0.0 && (way.dot(right) / ahead).abs() < across && (way.dot(over) / ahead).abs() < up
                    })
                    .map(|ball| ball.spread)
                    .sum();
                most = most.max(inside);
            }
        }
        assert!(most < 2_722.0, "{most}");
        // Every kind is some of it, the towers and the heaps the most.
        let of = |kind: Kind| hung.iter().filter(|ball| ball.kind == kind).map(|ball| ball.spread).sum::<f32>();
        for kind in KINDS {
            assert!(of(kind) > 30.0, "{kind:?}: {}", of(kind));
        }
        assert!(of(Kind::Tower) + of(Kind::Heap) > spread * 0.45);
    }

    #[test]
    fn one_small_cloud_is_a_heart() {
        // Hajun, 2026-12-02: "make just one of the small cloud to be a cute
        // heart shape cloud".
        let clouds = sky_of_clouds();
        let heart = clouds.iter().find(|cloud| cloud.kind == Kind::Heart).unwrap();
        // Small, square to the eye, low enough to be seen from the side,
        // and with an outline firmer than a cloud's.
        let (least, most) = heart.reaches();
        let (wide, high) = (most.x - least.x, most.y - least.y);
        assert!(wide / heart.distance < 0.14 && (wide / high - 1.0).abs() < 0.25, "{wide} by {high}");
        assert!(heart.yaw == 0.0 && heart.elevation < 0.5 && heart.edge < 0.5 && !heart.footed);
        // What its balls cover, across it at a height: from where to where.
        let across = |y: f32| {
            let mut span: Option<(f32, f32)> = None;
            for puff in &heart.puffs {
                let off = (y - puff.middle.y) / puff.reach.y;
                if off.abs() < 1.0 {
                    let half = puff.reach.x * (1.0 - off * off).sqrt();
                    let (from, to) = (puff.middle.x - half, puff.middle.x + half);
                    span = Some(span.map_or((from, to), |(a, b): (f32, f32)| (a.min(from), b.max(to))));
                }
            }
            span
        };
        // The same either side of its middle, widest at its lobes, and
        // narrowing all the way down to its point.
        let mut last = f32::INFINITY;
        for step in (1..=12).rev() {
            let y = least.y + high * step as f32 / 16.0;
            let (from, to) = across(y).unwrap();
            assert!((from + to).abs() < wide * 0.01, "lopsided at {y}");
            assert!(to - from < last + wide * 0.01, "no narrower at {y}");
            last = to - from;
        }
        assert!(last < wide * 0.4);
        // And the notch between its lobes: at its very top there is cloud
        // either side of the middle and none in it.
        let top = most.y - high * 0.06;
        let in_the_middle = heart.puffs.iter().any(|puff| {
            let off = (Vec2::new(0.0, top) - puff.middle.truncate()) / puff.reach.truncate();
            off.length() < 1.0
        });
        assert!(across(top).is_some() && !in_the_middle);
        // It hangs in clear sky: no cloud of its ring within its own width
        // of it either side.
        for cloud in clouds.iter().filter(|cloud| cloud.drift == heart.drift && cloud.kind != Kind::Heart && cloud.kind != Kind::Scrap) {
            let apart = ((cloud.azimuth - heart.azimuth + PI).rem_euclid(TAU) - PI).abs();
            assert!(apart > (cloud.width() * 0.5 + wide * 1.5) / heart.distance, "{:?} at {apart}", cloud.kind);
        }
    }

    #[test]
    fn there_are_clouds_overhead_made_to_be_seen_from_under() {
        // Hajun, 2026-12-02: "it seems there is not much cloud directly
        // above the sky, so add some cloud above too".
        let clouds = sky_of_clouds();
        let patches: Vec<&Cloud> = clouds.iter().filter(|cloud| cloud.kind == Kind::Patch).collect();
        assert!(patches.len() >= 6);
        // All round the top of the sky, from half way up it to near the
        // top: one within twelve degrees of straight up, and no quarter of
        // the sky without one.
        assert!(patches.iter().any(|patch| patch.elevation > 78.0f32.to_radians()));
        for quarter in 0..4 {
            let from = quarter as f32 * TAU / 4.0;
            assert!(patches.iter().any(|patch| (patch.azimuth - from).rem_euclid(TAU) < TAU / 4.0), "none in quarter {quarter}");
        }
        for patch in &patches {
            // No flat foot, which from under would be all of it; flat and
            // wide; and lit from the way the eye looks at it.
            assert!(!patch.footed);
            let (least, most) = patch.reaches();
            assert!((most.y - least.y) < (most.x - least.x) * 0.5);
        }
        let hung = hung_clouds();
        for ball in hung.iter().filter(|ball| ball.kind == Kind::Patch) {
            assert!(ball.whole.iter().all(|whole| whole[1] > 0.3), "a patch lit from under");
        }
    }
}
