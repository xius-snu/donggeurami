//! The clouds' shapes: what `dome` hangs in the sky as one mesh, and
//! `clouds.wgsl` draws.
//!
//! **They are flat, as a picture's are** (since 2026-12-03). Hajun, of the
//! soft heaps of balls they were, and with a picture of what he wanted
//! (`skyclouddesign.jpg`, an evening sky drawn flat: his to look at, a
//! stock picture, not the game's to hand on): "i dont rly like the
//! sky/cloud design thattt much now, its ok, but not the best it could be
//! better ... i want the clouds to be this kind of shape and overall
//! vibe/design and that kind of color scheme during sunset/sunrise".
//!
//! What that picture's clouds are, and these: **round lobes with a clean
//! edge**, big domes with small ones budding on their shoulders and
//! standing in front of them, heaped on a level foot; **a few flat
//! colours and no more**, the body, and along the foot of it a darker
//! underside, scalloped, with a band of the colour between along its top,
//! a thin lit wave across it and a lit sliver along its very edge (pink at
//! sunset; the cloud's darkest by day); thin dark crescents where one dome
//! stands in front of another, and a lighter patch high on the big ones;
//! **long thin tails** drawn out level from under the foot, coming to a
//! point; and far off along the horizon, banks of them all but one pale
//! colour.
//!
//! So a cloud is a handful of [`Lobe`]s, each a flat round, drawn one
//! over another ([`whole`]): its tails, and then its body from the foot
//! up, so that each dome stands in front of the ones under it. Each is
//! eight corners in the mesh, flat to the eye, which the camera always is
//! in the middle of (a cloud only goes round it, `clouds.wgsl`), and its
//! shader cuts the round out of them and colours it: the underside is the
//! lower part of each lobe of the foot itself, what of it is outside a
//! round bigger than the lobe that stands over it, so it costs no more of
//! the sky than the body does. (Hung under the body as lobes of its own,
//! two rows of them, as it first was, it was more than half of all that
//! was drawn: 11,500 square degrees for the 7,715 the test at the foot of
//! this allows.) Where there were 39,100 corners of balls there are an
//! eighth as many.
//!
//! **The kinds** ([`Kind`]) are as they were since the 2nd, made flat: a
//! *heap*, a *tower*, a *bank*, a *tuft*, a *streak* and *scraps*, hung in
//! three rings, no two neighbours of a kind (but the tufts); and high
//! overhead *puffs*, round heaps of lobes with no foot, since a cloud up
//! there is looked up at from under, where a flat one has no foot to stand
//! on (with feet and tails, looked straight up at, they lay round the top
//! of the sky on their sides, each a different way up). **The heart is
//! turned off** ([`HEART`]; Hajun, the day after asking for it: "i dont
//! like the heart cloud, remove it").
//!
//! **No more of the sky than before**: the balls of the first sky of
//! 2026-12-02 covered 7,715 square degrees between them, as the eye sees
//! them, 2,722 in the one look of the camera's with the most in it, and how
//! much is drawn see-through is what the clouds cost; a test keeps these
//! under that, counting every corner of every lobe.

use std::f32::consts::TAU;

use bevy::math::{Vec2, Vec3};

use super::{dir_from_elev_azim, hash01, smoothstep};

/// Whether one small cloud is a heart. It was, for a day (2026-12-02,
/// Hajun: "make just one of the small cloud to be a cute heart shape
/// cloud"; and on the 3rd: "i dont like the heart cloud, remove it").
const HEART: bool = false;

/// How many times round the sky in an hour each ring of clouds drifts, the
/// nearer the quicker: a whole number each, the frame's time going back to
/// nothing every hour (`clouds.wgsl`). Twice what they were until later on
/// 2026-12-02 (1, 2 and 3; Hajun: "i want the cloud to move a bit more"):
/// the far ones cross the screen in eight minutes, the near in under three.
const FAR_DRIFT: f32 = 2.0;
const LOWER_DRIFT: f32 = 4.0;
const HIGH_DRIFT: f32 = 6.0;
const OVERHEAD_DRIFT: f32 = 5.0;

/// How many corners a lobe has in the mesh: the round is cut out of them by
/// the shader, so they need only hold it.
const CORNERS: usize = 8;

/// A tail that is all of the rim's colour ([`Part::Tail`], `rim`): the
/// round its sliver is cut by is then clear of it.
const ALL_RIM: f32 = 2.0;

/// The mesh's corners and faces, as `dome` hands them to Bevy.
pub(super) struct Built {
    pub(super) positions: Vec<[f32; 3]>,
    /// Where in its lobe each corner is, across and up, 1 at the lobe's
    /// edge; and what the lobe is: 0 of the body, 1 a tail.
    pub(super) lobes: Vec<[f32; 3]>,
    /// Whether another lobe of the body lies behind it at this corner (for
    /// the crescent drawn along the foot of a dome that stands in front of
    /// another); how big a lighter patch it has; how thick the cloud's
    /// underside is on it, in its reaches, in the middle of its foot; and
    /// how thick the lit sliver along its edge is, in its reaches.
    pub(super) told: Vec<[f32; 4]>,
    /// How many times round the sky an hour the cloud drifts; and the
    /// lobe's own number, from 0 to 1.
    pub(super) uvs: Vec<[f32; 2]>,
    /// How brightly the cloud is lit beside the rest, about 1; how far off
    /// it is, from 0 to 1 (how much of the far clouds' one colour it
    /// takes); whether its underside has a band of the colour between
    /// along its top, 1, or none, 0; and how solid it is.
    pub(super) colours: Vec<[f32; 4]>,
    pub(super) indices: Vec<u32>,
}

/// What a lobe is of its cloud.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    /// Of the body, the cloud's lightest colour. `shine`: how big a lighter
    /// patch it has high on it, from 0, none, to 1. `under`: how thick the
    /// cloud's underside, its darkest colour, is on it, in its reaches, in
    /// the middle of its foot: what of the lobe is outside a round bigger
    /// than itself standing that much over its foot (`clouds.wgsl`,
    /// `under_a_round`), a crescent that comes to a point at either end
    /// (none for a lobe that stands on others). `banded`: whether that
    /// begins with a band of the colour between the two. `rim`: how thick
    /// the sliver of the rim's colour along its very edge is, in its
    /// reaches, at its thickest.
    Body { shine: f32, under: f32, banded: bool, rim: f32 },
    /// A tail, or the level streak a cloud stands on: the darkest colour,
    /// with a sliver of the rim's along its foot, `rim` of its reaches
    /// thick ([`ALL_RIM`] for all of it).
    Tail { rim: f32 },
}

/// One round of a cloud, flat, in the cloud's own measure: across it, and
/// up from the line its body stands on.
#[derive(Clone, Copy, Debug)]
struct Lobe {
    at: Vec2,
    reach: Vec2,
    part: Part,
}

impl Lobe {
    /// A round one of the body standing on the line `foot` up, `reach` from
    /// its middle to its edge.
    fn standing(x: f32, foot: f32, reach: f32) -> Self {
        Self::round(x, foot + reach * 0.94, reach)
    }

    /// A round one of the body, a little wider than it is high.
    fn round(x: f32, y: f32, reach: f32) -> Self {
        Self {
            at: Vec2::new(x, y),
            reach: Vec2::new(reach, reach * 0.94),
            part: Part::Body {
                shine: 0.0,
                under: 0.0,
                banded: false,
                rim: 0.0,
            },
        }
    }

    fn is_body(&self) -> bool {
        matches!(self.part, Part::Body { .. })
    }

    #[cfg(test)]
    fn foot(&self) -> f32 {
        self.at.y - self.reach.y
    }

    #[cfg(test)]
    fn top(&self) -> f32 {
        self.at.y + self.reach.y
    }

    /// How far out of its middle `point` is: 1 on its edge.
    fn out(&self, point: Vec2) -> f32 {
        ((point - self.at) / self.reach).length()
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
    /// A round heap with no foot, the same whichever way up: what hangs
    /// high overhead ([`puff`]).
    Puff,
    /// The one cloud that is a heart ([`HEART`]).
    Heart,
}

/// A cloud: what it is made of, in the order it is drawn in, where it
/// hangs, and how it goes.
#[derive(Clone, Debug)]
struct Cloud {
    kind: Kind,
    lobes: Vec<Lobe>,
    /// How wide its body is, its tails aside.
    wide: f32,
    azimuth: f32,
    /// How high the lowest of it hangs.
    elevation: f32,
    distance: f32,
    /// How many times round the sky it drifts in an hour.
    drift: f32,
    /// How brightly it is lit beside the rest, about 1.
    bright: f32,
    /// How far off it is, from 0 to 1: how much of the far clouds' one
    /// colour it takes.
    far: f32,
}

impl Cloud {
    /// From its least to its most, across and up, in its own measure.
    fn reaches(&self) -> (Vec2, Vec2) {
        let mut least = Vec2::splat(f32::INFINITY);
        let mut most = Vec2::splat(f32::NEG_INFINITY);
        for lobe in &self.lobes {
            least = least.min(lobe.at - lobe.reach);
            most = most.max(lobe.at + lobe.reach);
        }
        (least, most)
    }

    /// How wide it is, tails and all.
    fn width(&self) -> f32 {
        let (least, most) = self.reaches();
        most.x - least.x
    }

    /// The way to the lowest of it, and across it to the eye's right and
    /// up it as the eye sees it: it hangs flat to the eye.
    fn ways(&self) -> (Vec3, Vec3, Vec3) {
        let toward = dir_from_elev_azim(self.elevation, self.azimuth);
        let across = Vec3::new(-self.azimuth.sin(), 0.0, self.azimuth.cos());
        (toward, across, across.cross(toward))
    }

    /// Lit from under so much as it was made: a cloud high in the sky has
    /// less of a rim than one low in it, which the low sun is under.
    fn lit_from_under(mut self, share: f32) -> Self {
        for lobe in &mut self.lobes {
            match &mut lobe.part {
                Part::Body { rim, .. } => *rim *= share,
                Part::Tail { rim } if *rim < ALL_RIM => *rim *= share,
                Part::Tail { .. } => {}
            }
        }
        self
    }
}

/// How much of the rim a cloud so high in the sky has: all of it low down,
/// a third of it overhead.
fn rimmed(elevation: f32) -> f32 {
    1.0 - 0.65 * smoothstep(0.35, 1.0, elevation)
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

/// The body of a cloud, before anything is put under it: the lobes
/// standing along its foot, those heaped on them, and the small ones
/// budding out of them and standing in front of them. In any measure: it
/// is made as wide as it is asked for after ([`Body::as_wide_as`]).
#[derive(Default)]
struct Body {
    foot: Vec<Lobe>,
    heaped: Vec<Lobe>,
    buds: Vec<Lobe>,
}

impl Body {
    /// From the left of its foot to the right of it.
    fn across(&self) -> (f32, f32) {
        let left = self.foot.iter().map(|lobe| lobe.at.x - lobe.reach.x).fold(f32::INFINITY, f32::min);
        let right = self.foot.iter().map(|lobe| lobe.at.x + lobe.reach.x).fold(f32::NEG_INFINITY, f32::max);
        (left, right)
    }

    /// The same body `width` across its foot, its middle over nothing.
    fn as_wide_as(mut self, width: f32) -> Self {
        let (left, right) = self.across();
        let (middle, by) = ((left + right) * 0.5, width / (right - left).max(1e-3));
        for lobe in self.foot.iter_mut().chain(&mut self.heaped).chain(&mut self.buds) {
            lobe.at = Vec2::new((lobe.at.x - middle) * by, lobe.at.y * by);
            lobe.reach *= by;
        }
        self
    }
}

/// Lobes standing in a row on the line `foot` up, near enough, each of the
/// reach given and so far into the next that the two are one shape: nearer
/// than they would be touching, by a third or so.
fn row(dice: &mut Dice, reaches: &[f32], foot: f32) -> Vec<Lobe> {
    let mut x = 0.0;
    let mut lobes = Vec::with_capacity(reaches.len());
    for (i, &reach) in reaches.iter().enumerate() {
        if i > 0 {
            x += (reaches[i - 1] + reach) * dice.between(0.56, 0.72);
        }
        lobes.push(Lobe::standing(x, foot + dice.about(reach * 0.07), reach));
    }
    lobes
}

/// Small lobes budding out of the upper side of a cloud's lobes, which
/// make its outline bumpy, and smaller ones standing in front of them,
/// which only the crescents under them show: of so great a share of its
/// lobes, one or two of each.
fn buds(dice: &mut Dice, body: &mut Body, share: f32) {
    let on: Vec<Lobe> = body.foot.iter().chain(&body.heaped).copied().collect();
    for under in on {
        if !dice.chance(share) {
            continue;
        }
        // Out of its shoulders.
        for _ in 0..dice.upto(1, 2) {
            let lean = dice.about(1.3);
            let reach = under.reach.x * dice.between(0.22, 0.4);
            let at = under.at + Vec2::new(lean.sin(), lean.cos()) * under.reach * dice.between(0.8, 1.0);
            body.buds.push(Lobe::round(at.x, at.y.max(reach), reach));
        }
        // In front of it, over its upper half: its foot is its underside.
        for _ in 0..dice.upto(0, 1) {
            let lean = dice.about(1.2);
            let reach = under.reach.x * dice.between(0.2, 0.36);
            let at = under.at + Vec2::new(lean.sin(), lean.cos()) * under.reach * dice.between(0.3, 0.62);
            body.buds.push(Lobe::round(at.x, at.y.max(reach), reach));
        }
    }
}

/// A heap: lobes standing in a row, bigger toward where it is highest,
/// which is seldom its middle, more heaped on those and a top on the
/// biggest; smooth, or budded all over, as it is thrown.
fn heap(dice: &mut Dice) -> Body {
    let along = dice.upto(3, 5);
    let peak = dice.between(0.22, 0.78);
    let budded = dice.between(0.45, 0.95);
    let reaches: Vec<f32> = (0..along)
        .map(|i| {
            let share = (i as f32 + 0.5) / along as f32;
            let off = if share < peak { (peak - share) / peak } else { (share - peak) / (1.0 - peak) };
            (1.0 - 0.62 * off) * dice.between(0.86, 1.14)
        })
        .collect();
    let mut body = Body {
        foot: row(dice, &reaches, 0.0),
        ..Body::default()
    };
    for foot in body.foot.clone() {
        if foot.reach.x < 0.6 || !dice.chance(0.85) {
            continue;
        }
        let upper = foot.reach.x * dice.between(0.6, 0.84);
        let over = Lobe::round(
            foot.at.x + dice.about(foot.reach.x * 0.45),
            foot.at.y + foot.reach.y * dice.between(0.55, 0.9),
            upper,
        );
        body.heaped.push(over);
        if foot.reach.x > 0.86 && dice.chance(0.6) {
            let crown = upper * dice.between(0.55, 0.8);
            body.heaped.push(Lobe::round(
                over.at.x + dice.about(upper * 0.5),
                over.at.y + upper * dice.between(0.6, 0.9),
                crown,
            ));
        }
    }
    buds(dice, &mut body, budded);
    body
}

/// A tower: lobes two or three abreast standing in a row, and tier on tier
/// of them over those, each tier narrower than the one under it and a
/// little to one side, its lobes of no one size, up to a single dome.
fn tower(dice: &mut Dice) -> Body {
    let high = dice.between(1.7, 2.3);
    let lean = dice.about(0.3);
    let mut body = Body::default();
    let mut up = 0.0;
    while up < high {
        // How far out to each side the tower reaches at this height, and
        // how many lobes abreast fill that.
        let out = 1.0 - 0.62 * (up / high).powf(1.3);
        let abreast = if out > 0.8 {
            dice.upto(2, 3)
        } else if out > 0.5 {
            dice.upto(1, 2)
        } else {
            1
        };
        let reach = 2.0 * out / (2.0 + 1.28 * (abreast - 1) as f32);
        let reaches: Vec<f32> = (0..abreast).map(|_| reach * dice.between(0.8, 1.2)).collect();
        let mut tier = row(dice, &reaches, 0.0);
        let (left, right) = tier.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(left, right), lobe| {
            (left.min(lobe.at.x - lobe.reach.x), right.max(lobe.at.x + lobe.reach.x))
        });
        let middle = lean * up + dice.about(0.1) - (left + right) * 0.5;
        for lobe in &mut tier {
            lobe.at.x += middle;
            if up > 0.0 {
                // (Into the tier under it.)
                lobe.at.y = up + lobe.reach.y * dice.between(0.5, 0.9);
            }
        }
        let least = reaches.iter().cloned().fold(f32::INFINITY, f32::min);
        if up == 0.0 {
            body.foot = tier;
        } else {
            body.heaped.extend(tier);
        }
        up += least * dice.between(0.9, 1.2);
    }
    buds(dice, &mut body, 0.8);
    body
}

/// A bank: a long low row of lobes, rising and falling along it, its ends
/// tapering away.
fn bank(dice: &mut Dice) -> Body {
    let along = dice.upto(6, 9);
    let waves = dice.between(1.1, 2.4);
    let phase = dice.roll() * TAU;
    let mut high = Vec::new();
    let reaches: Vec<f32> = (0..along)
        .map(|i| {
            let share = (i as f32 + 0.5) / along as f32;
            let taper = smoothstep(0.0, 0.25, share) * smoothstep(1.0, 0.75, share);
            let wave = 0.5 + 0.5 * (share * waves * TAU + phase).sin();
            high.push(taper * (0.35 + 0.65 * wave));
            (0.42 + 0.58 * taper * (0.35 + 0.65 * wave)) * dice.between(0.88, 1.12)
        })
        .collect();
    let mut body = Body {
        foot: row(dice, &reaches, 0.0),
        ..Body::default()
    };
    for (foot, high) in body.foot.clone().into_iter().zip(high) {
        if high > 0.6 && dice.chance(0.6) {
            let upper = foot.reach.x * dice.between(0.5, 0.74);
            body.heaped.push(Lobe::round(
                foot.at.x + dice.about(foot.reach.x * 0.5),
                foot.at.y + foot.reach.y * dice.between(0.45, 0.75),
                upper,
            ));
        }
    }
    buds(dice, &mut body, 0.55);
    body
}

/// A tuft: one lobe and a smaller at one side of it or at both, budded.
fn tuft(dice: &mut Dice) -> Body {
    let mut reaches = vec![1.0];
    let both = dice.chance(0.6);
    if both || dice.chance(0.5) {
        reaches.insert(0, dice.between(0.45, 0.72));
    }
    if both || reaches.len() == 1 {
        reaches.push(dice.between(0.4, 0.68));
    }
    let mut body = Body {
        foot: row(dice, &reaches, 0.0),
        ..Body::default()
    };
    buds(dice, &mut body, 1.0);
    body
}

/// A streak: a small tuft on a long thin tail ([`Kind::Streak`]'s
/// [`Style`]).
fn streak(dice: &mut Dice) -> Body {
    let mut reaches = vec![dice.between(0.5, 0.7), 1.0];
    if dice.chance(0.6) {
        reaches.push(dice.between(0.4, 0.65));
    }
    let mut body = Body {
        foot: row(dice, &reaches, 0.0),
        ..Body::default()
    };
    buds(dice, &mut body, 0.7);
    body
}

/// A scrap: a shred torn off something bigger, two lobes or three.
fn scrap(dice: &mut Dice) -> Body {
    let reaches: Vec<f32> = (0..dice.upto(2, 3)).map(|_| dice.between(0.5, 1.0)).collect();
    Body {
        foot: row(dice, &reaches, 0.0),
        ..Body::default()
    }
}

/// A puff, `width` across: one lobe and four to six round it, each well
/// into it, the whole a little longer one way than the other, and a bud or
/// two; no foot, no underside and no tail, so that it is the same cloud
/// from under it whichever way the eye is turned. In the order it is drawn
/// in, from the lowest up, as every cloud is.
fn puff(dice: &mut Dice, width: f32) -> Vec<Lobe> {
    let round = dice.upto(4, 6);
    let start = dice.roll() * TAU;
    let long = Vec2::from_angle(dice.roll() * TAU);
    let longer = dice.between(0.0, 0.4);
    let mut lobes = vec![Lobe::round(0.0, 0.0, 1.0)];
    for i in 0..round {
        let way = Vec2::from_angle(start + (i as f32 + dice.about(0.3)) / round as f32 * TAU);
        let at = way * dice.between(0.62, 0.86);
        let at = at + long * at.dot(long) * longer;
        lobes.push(Lobe::round(at.x, at.y, dice.between(0.48, 0.74)));
    }
    // A bud on the outside of one or two of those round it.
    for i in 1..lobes.len() {
        if !dice.chance(0.3) {
            continue;
        }
        let on = lobes[i];
        let out = on.at.try_normalize().unwrap_or(Vec2::Y);
        let at = on.at + Vec2::from_angle(dice.about(0.7)).rotate(out) * on.reach * dice.between(0.8, 1.0);
        lobes.push(Lobe::round(at.x, at.y, on.reach.x * dice.between(0.3, 0.45)));
    }
    // A lighter patch on the bigger ones.
    for lobe in &mut lobes {
        let likely = if lobe.reach.x > 0.5 { 0.7 } else { 0.25 };
        if let Part::Body { shine, .. } = &mut lobe.part
            && dice.chance(likely)
        {
            *shine = dice.between(0.55, 1.0);
        }
    }
    // As wide as asked, its middle over nothing.
    let left = lobes.iter().map(|lobe| lobe.at.x - lobe.reach.x).fold(f32::INFINITY, f32::min);
    let right = lobes.iter().map(|lobe| lobe.at.x + lobe.reach.x).fold(f32::NEG_INFINITY, f32::max);
    let (middle, by) = ((left + right) * 0.5, width / (right - left).max(1e-3));
    for lobe in &mut lobes {
        lobe.at = Vec2::new((lobe.at.x - middle) * by, lobe.at.y * by);
        lobe.reach *= by;
    }
    lobes.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    lobes
}

/// A heart ([`HEART`]): two round lobes side by side with the notch
/// between them, and under them lobes each smaller than the last, down to
/// a point. Each in so many parts of its width: across, up from its point,
/// and its reach.
const HEART_LOBES: [(f32, f32, f32); 8] = [
    (-0.25, 0.66, 0.27),
    (0.25, 0.66, 0.27),
    (0.0, 0.52, 0.25),
    (-0.18, 0.38, 0.215),
    (0.18, 0.38, 0.215),
    (-0.085, 0.22, 0.16),
    (0.085, 0.22, 0.16),
    (0.0, 0.085, 0.095),
];

fn heart(width: f32) -> Vec<Lobe> {
    HEART_LOBES
        .iter()
        .map(|&(x, y, reach)| Lobe {
            at: Vec2::new(x, y) * width,
            reach: Vec2::splat(reach * width),
            ..Lobe::round(0.0, 0.0, 1.0)
        })
        .collect()
}

/// How a kind of cloud is finished along its foot.
struct Style {
    /// How thick its underside is on each lobe of its foot (from, to), in
    /// the lobe's reaches ([`Part::Body`], `under`).
    under: (f32, f32),
    /// Whether the underside begins with a band of the colour between.
    banded: bool,
    /// How likely each end is to have a tail, and how far past the end it
    /// reaches, as so much of the cloud's width (from, to).
    tailed: f32,
    tail: (f32, f32),
    /// How likely the level streak behind its foot is to be all of the
    /// rim's colour and drawn out past both its ends: a small cloud
    /// standing on a lit foot.
    lit_foot: f32,
}

/// A cloud whole, in the order it is drawn in: its keel and its tails,
/// and then its body from the foot up and its buds, each lobe in front of
/// the ones under it.
fn whole(dice: &mut Dice, mut body: Body, style: &Style) -> Vec<Lobe> {
    let (left, right) = body.across();
    let width = (right - left).max(1e-3);
    // The underside: the foot of each lobe that stands on the cloud's own.
    for foot in &mut body.foot {
        foot.part = Part::Body {
            shine: 0.0,
            under: dice.between(style.under.0, style.under.1),
            banded: style.banded,
            rim: dice.between(0.05, 0.085),
        };
    }
    // The keel: a level streak behind the lobes of its foot, which fills
    // the notches between them, so that the cloud's foot is all but level
    // and only scalloped a little. Under a small cloud it may be lit, all
    // of the rim's colour, and is then drawn out past both its ends.
    let mean = body.foot.iter().map(|lobe| lobe.reach.y).sum::<f32>() / body.foot.len() as f32;
    let lit = dice.chance(style.lit_foot);
    let mut tails = Vec::new();
    let keel = if lit { width * dice.between(0.58, 0.8) } else { width * dice.between(0.34, 0.4) };
    let thick = (mean * dice.between(0.16, 0.24)).min(keel * 0.2);
    tails.push(Lobe {
        at: Vec2::new((left + right) * 0.5 + dice.about(width * 0.04), thick * dice.between(0.75, 1.1)),
        reach: Vec2::new(keel, thick),
        part: Part::Tail {
            rim: if lit { ALL_RIM } else { dice.between(0.3, 0.5) },
        },
    });
    // The tails: out of one end or both, long thin lobes begun inside the
    // cloud, which come to a point as nearly as a round does; and now and
    // then a second, thinner, a little over the first.
    // (Seldom at both ends: a cloud trails one way.)
    let trails = if dice.chance(0.5) { -1.0 } else { 1.0 };
    for (end, hand) in [(left, -1.0f32), (right, 1.0)] {
        let likely = if hand == trails { style.tailed } else { style.tailed * 0.3 };
        if lit || !dice.chance(likely) {
            continue;
        }
        let past = width * dice.between(style.tail.0, style.tail.1);
        let inside = width * dice.between(0.12, 0.24);
        let half = (past + inside) * 0.5;
        let thick = (mean * dice.between(0.1, 0.17)).clamp(half * 0.04, half * 0.14);
        let tail = Lobe {
            at: Vec2::new(end + hand * (past - inside) * 0.5, thick + mean * dice.between(0.02, 0.16)),
            reach: Vec2::new(half, thick),
            part: Part::Tail {
                rim: dice.between(0.35, 0.7),
            },
        };
        if dice.chance(0.4) {
            let long = half * dice.between(0.5, 0.8);
            tails.push(Lobe {
                at: tail.at + Vec2::new(-hand * (half - long) * dice.between(0.2, 0.9), thick * dice.between(1.0, 1.8)),
                reach: Vec2::new(long, thick * dice.between(0.45, 0.7)),
                part: Part::Tail { rim: 0.0 },
            });
        }
        tails.push(tail);
    }
    // A lighter patch high on the bigger lobes, and on a few of the buds.
    let biggest = body.foot.iter().chain(&body.heaped).map(|lobe| lobe.reach.x).fold(0.0f32, f32::max);
    let mut domes: Vec<Lobe> = body.foot.into_iter().chain(body.heaped).collect();
    let mut buds = body.buds;
    for lobe in domes.iter_mut().chain(&mut buds) {
        let (likely, size) = if lobe.reach.x > biggest * 0.5 { (0.75, (0.6, 1.0)) } else { (0.3, (0.45, 0.8)) };
        if let Part::Body { shine, .. } = &mut lobe.part
            && dice.chance(likely)
        {
            *shine = dice.between(size.0, size.1);
        }
    }
    // From the foot up: a dome stands in front of the ones under it.
    domes.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    buds.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    let mut all = tails;
    all.extend(domes);
    all.extend(buds);
    all
}

// ------------------------------------------------------- the sky of them

/// One cloud asked for in a ring of them: its kind, how wide its body is
/// (from, to), how high the lowest of it hangs in degrees (from, to), and
/// how much clear sky comes before it, beside the others' shares.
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

/// The lobes of a cloud of a kind, its body `width` across, in the order
/// they are drawn in.
fn made(dice: &mut Dice, kind: Kind, width: f32) -> Vec<Lobe> {
    let (body, style) = match kind {
        Kind::Heap => (
            heap(dice),
            Style {
                under: (0.45, 0.72),
                banded: true,
                tailed: 0.8,
                tail: (0.2, 0.5),
                lit_foot: 0.0,
            },
        ),
        Kind::Tower => (
            tower(dice),
            Style {
                under: (0.45, 0.72),
                banded: true,
                tailed: 0.6,
                tail: (0.15, 0.4),
                lit_foot: 0.0,
            },
        ),
        Kind::Bank => (
            bank(dice),
            Style {
                under: (0.4, 0.66),
                banded: true,
                tailed: 0.8,
                tail: (0.12, 0.3),
                lit_foot: 0.0,
            },
        ),
        Kind::Tuft => (
            tuft(dice),
            Style {
                under: (0.3, 0.5),
                banded: false,
                tailed: 0.85,
                tail: (0.3, 0.7),
                lit_foot: 0.5,
            },
        ),
        Kind::Streak => (
            streak(dice),
            Style {
                under: (0.3, 0.5),
                banded: false,
                tailed: 1.0,
                tail: (0.8, 1.7),
                lit_foot: 0.0,
            },
        ),
        Kind::Scrap => (
            scrap(dice),
            Style {
                under: (0.3, 0.5),
                banded: false,
                tailed: 0.7,
                tail: (0.3, 0.8),
                lit_foot: 0.35,
            },
        ),
        Kind::Puff => return puff(dice, width),
        Kind::Heart => return heart(width),
    };
    let mut lobes = whole(dice, body.as_wide_as(width), &style);
    // As often the other way round.
    if dice.chance(0.5) {
        for lobe in &mut lobes {
            lobe.at.x = -lobe.at.x;
        }
    }
    lobes
}

fn ring(all: &mut Vec<Cloud>, ring: &Ring, orders: &[Order]) {
    let mut dice = Dice::new(ring.seed);
    let mut clouds: Vec<Cloud> = orders
        .iter()
        .map(|order| {
            let wide = dice.between(order.width.0, order.width.1);
            let elevation = dice.between(order.elevation.0, order.elevation.1).to_radians();
            Cloud {
                kind: order.kind,
                lobes: made(&mut dice, order.kind, wide),
                wide,
                azimuth: 0.0,
                elevation,
                distance: dice.between(ring.distance.0, ring.distance.1),
                drift: ring.drift,
                bright: dice.between(ring.bright.0, ring.bright.1),
                far: dice.between(ring.far.0, ring.far.1),
            }
            .lit_from_under(rimmed(elevation))
        })
        .collect();
    // Round the sky: each as wide as it is, tails and all, and the clear
    // sky between shared out as the orders ask.
    let across = |cloud: &Cloud| cloud.width() / cloud.distance;
    let taken: f32 = clouds.iter().map(across).sum();
    let gaps: f32 = orders.iter().map(|order| order.gap).sum();
    let clear = (TAU - taken).max(0.0) / gaps.max(1e-3);
    let mut azimuth = ring.start * TAU;
    for (cloud, order) in clouds.iter_mut().zip(orders) {
        // (Its middle is the middle of its body: a tail may reach further
        // one way than the other.)
        let (least, most) = cloud.reaches();
        azimuth += order.gap * clear - least.x / cloud.distance;
        cloud.azimuth = azimuth.rem_euclid(TAU);
        azimuth += most.x / cloud.distance;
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
            let wide = cloud.wide * dice.between(0.09, 0.16);
            let beside = cloud.wide * dice.between(0.6, 0.85) / cloud.distance;
            let up = (most.y - least.y) * dice.between(0.3, 0.8) / cloud.distance;
            shreds.push(
                Cloud {
                    kind: Kind::Scrap,
                    lobes: made(&mut dice, Kind::Scrap, wide),
                    wide,
                    azimuth: (cloud.azimuth + hand * beside).rem_euclid(TAU),
                    elevation: cloud.elevation + up,
                    distance: cloud.distance - 3.0,
                    ..cloud.clone()
                }
                .lit_from_under(rimmed(cloud.elevation + up)),
            );
        }
    }
    all.append(&mut clouds);
    all.append(&mut shreds);
}

/// Every cloud in the sky: the big ones far off along the horizon, their
/// feet in the haze, all but one colour; heaps, banks and tufts over the
/// lower sky; small ones higher up, nearer; and puffs high overhead. Each
/// ring drifts the same way, the nearer the quicker.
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
            bright: (0.98, 1.02),
            far: (0.7, 0.94),
        },
        &[
            order(Heap, (46.0, 58.0), (1.2, 2.4), 1.0),
            order(Bank, (64.0, 84.0), (1.0, 2.2), 0.6),
            order(Tuft, (16.0, 22.0), (2.4, 4.0), 1.2),
            order(Bank, (40.0, 52.0), (1.2, 2.4), 0.7),
            order(Streak, (9.0, 13.0), (7.5, 10.0), 0.3),
            order(Heap, (52.0, 66.0), (1.0, 2.2), 1.6),
            order(Bank, (46.0, 58.0), (1.4, 3.0), 0.7),
            order(Tower, (30.0, 38.0), (1.2, 2.4), 1.4),
            order(Heap, (34.0, 44.0), (1.6, 3.2), 0.5),
            order(Bank, (64.0, 84.0), (1.0, 2.2), 0.9),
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
            bright: (0.98, 1.02),
            far: (0.08, 0.26),
        },
        &[
            order(Heap, (36.0, 48.0), (10.0, 15.0), 1.0),
            order(Tuft, (12.0, 17.0), (18.0, 24.0), 0.6),
            order(Tuft, (8.0, 12.0), (12.0, 18.0), 0.25),
            order(Streak, (8.0, 11.0), (9.0, 13.0), 0.9),
            order(Bank, (34.0, 46.0), (14.0, 20.0), 0.8),
            order(Tower, (24.0, 32.0), (9.0, 13.0), 0.8),
            order(Tuft, (13.0, 18.0), (20.0, 26.0), 0.5),
            order(Heap, (26.0, 34.0), (12.0, 20.0), 1.3),
            order(Tuft, (9.0, 13.0), (10.0, 15.0), 0.9),
            order(Tuft, (14.0, 19.0), (16.0, 22.0), 0.2),
            order(Heap, (40.0, 52.0), (10.0, 15.0), 1.1),
            order(Bank, (30.0, 40.0), (17.0, 23.0), 0.7),
            order(Tuft, (11.0, 15.0), (21.0, 27.0), 0.6),
        ],
    );
    // Higher up, nearer: small ones.
    ring(
        &mut all,
        &Ring {
            seed: 37,
            start: 0.2,
            drift: HIGH_DRIFT,
            distance: (90.0, 100.0),
            bright: (0.98, 1.02),
            far: (0.0, 0.06),
        },
        &[
            order(Tuft, (11.0, 15.0), (31.0, 41.0), 1.0),
            order(Heap, (20.0, 27.0), (30.0, 37.0), 1.2),
            order(Streak, (6.0, 8.0), (34.0, 42.0), 0.5),
            order(Tuft, (8.0, 11.0), (35.0, 45.0), 0.9),
            order(Tuft, (12.0, 16.0), (30.0, 36.0), 0.3),
            order(Heap, (22.0, 30.0), (32.0, 41.0), 1.6),
            order(Bank, (24.0, 32.0), (31.0, 39.0), 1.1),
            order(Tuft, (9.0, 13.0), (37.0, 45.0), 0.7),
        ],
    );
    // And high overhead, puffs: each so far round the sky and so high, in
    // degrees, and so wide.
    let mut dice = Dice::new(53);
    for (round, up, wide) in [
        (40.0f32, 76.0f32, 11.0),
        (84.0, 64.0, 17.0),
        (124.0, 54.0, 14.0),
        (166.0, 70.0, 15.0),
        (204.0, 53.0, 19.0),
        (240.0, 66.0, 12.0),
        (278.0, 77.0, 10.0),
        (306.0, 56.0, 18.0),
        (338.0, 68.0, 13.0),
        (4.0, 83.0, 9.0),
    ] {
        let elevation = (up + dice.about(2.0)).to_radians();
        let kind = Puff;
        all.push(
            Cloud {
                kind,
                lobes: made(&mut dice, kind, wide),
                wide,
                azimuth: (round + dice.about(8.0)).to_radians().rem_euclid(TAU),
                elevation,
                distance: dice.between(84.0, 90.0),
                drift: OVERHEAD_DRIFT,
                bright: dice.between(0.98, 1.02),
                far: 0.0,
            }
            .lit_from_under(rimmed(elevation)),
        );
    }
    if HEART {
        // In the widest clear stretch of the lower sky's ring.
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
            lobes: heart(13.0),
            wide: 13.0,
            azimuth: clear.1.rem_euclid(TAU),
            elevation: 22.0f32.to_radians(),
            distance: 112.0,
            drift: LOWER_DRIFT,
            bright: 1.02,
            far: 0.08,
        });
    }
    all
}

// ------------------------------------------------------------ hanging it

/// A lobe of a cloud where it hangs in the sky, with what its corners are
/// told ([`Built`]).
struct Hung {
    #[cfg(test)]
    kind: Kind,
    #[cfg(test)]
    body: bool,
    /// How far off its cloud hangs.
    #[cfg(test)]
    out: f32,
    /// How much of the sky it covers, in square degrees: its eight corners.
    #[cfg(test)]
    spread: f32,
    positions: [[f32; 3]; CORNERS],
    lobes: [[f32; 3]; CORNERS],
    told: [[f32; 4]; CORNERS],
    uvs: [[f32; 2]; CORNERS],
    colours: [[f32; 4]; CORNERS],
}

/// Where a lobe's eight corners are, each way from its middle: round a
/// round of 1, which they hold whole (its edge touches the middle of each
/// of their sides, and a side lies level under it).
fn corners() -> [Vec2; CORNERS] {
    let out = 1.0 / (TAU / 16.0).cos();
    std::array::from_fn(|corner| Vec2::from_angle((corner as f32 + 0.5) * TAU / CORNERS as f32) * out)
}

/// Hangs a cloud: each of its lobes where it is in the sky, flat to the
/// eye, in the order they are drawn in.
fn hang(cloud: &Cloud, hung: &mut Vec<Hung>) {
    let (toward, across, up) = cloud.ways();
    let (least, _) = cloud.reaches();
    // The lowest of it is where it is said to hang.
    let foot = toward * cloud.distance - up * least.y;
    let rounds = corners();
    for (i, lobe) in cloud.lobes.iter().enumerate() {
        let number = hash01(i as u32, (cloud.azimuth * 1000.0) as u32);
        let mut ball = Hung {
            #[cfg(test)]
            kind: cloud.kind,
            #[cfg(test)]
            body: lobe.is_body(),
            #[cfg(test)]
            out: cloud.distance,
            #[cfg(test)]
            spread: 8.0 * (TAU / 16.0).tan() * lobe.reach.x * lobe.reach.y / (cloud.distance * cloud.distance)
                * 57.295_78
                * 57.295_78,
            positions: [[0.0; 3]; CORNERS],
            lobes: [[0.0; 3]; CORNERS],
            told: [[0.0; 4]; CORNERS],
            uvs: [[0.0; 2]; CORNERS],
            colours: [[0.0; 4]; CORNERS],
        };
        for (k, corner) in rounds.into_iter().enumerate() {
            let at = lobe.at + corner * lobe.reach;
            ball.positions[k] = (foot + across * at.x + up * at.y).to_array();
            ball.uvs[k] = [cloud.drift, number];
            match lobe.part {
                Part::Body { shine, under, banded, rim } => {
                    // Whether a lobe of the body drawn before it lies behind
                    // it here, a little in from its edge: where one does, a
                    // thin crescent of a darker colour is drawn along the
                    // foot of this one, which is how a dome standing in
                    // front of another is told from it.
                    let within = lobe.at + corner.normalize() * lobe.reach * 0.9;
                    let behind = cloud.lobes[..i]
                        .iter()
                        .filter(|other| other.is_body())
                        .map(|other| other.out(within))
                        .fold(f32::INFINITY, f32::min);
                    ball.lobes[k] = [corner.x, corner.y, 0.0];
                    ball.told[k] = [1.0 - smoothstep(0.82, 1.0, behind), shine, under, rim];
                    ball.colours[k] = [cloud.bright, cloud.far, if banded { 1.0 } else { 0.0 }, 1.0];
                }
                Part::Tail { rim } => {
                    ball.lobes[k] = [corner.x, corner.y, 1.0];
                    ball.told[k] = [0.0, 0.0, 0.0, rim];
                    ball.colours[k] = [cloud.bright, cloud.far, 0.0, 1.0];
                }
            }
        }
        hung.push(ball);
    }
}

/// Every lobe of every cloud, hung: the furthest cloud first, and each
/// cloud from what is under it up.
fn hung_clouds() -> Vec<Hung> {
    let mut clouds = sky_of_clouds();
    clouds.sort_by(|a, b| b.distance.total_cmp(&a.distance));
    let mut hung = Vec::new();
    for cloud in &clouds {
        hang(cloud, &mut hung);
    }
    hung
}

/// Every cloud, as one mesh's corners and faces, in the order to draw them
/// in: the furthest cloud first, which seen from the middle of them, where
/// the camera always is, is the order from anywhere.
pub(super) fn build() -> Built {
    let hung = hung_clouds();
    let corners = hung.len() * CORNERS;
    let mut built = Built {
        positions: Vec::with_capacity(corners),
        lobes: Vec::with_capacity(corners),
        told: Vec::with_capacity(corners),
        uvs: Vec::with_capacity(corners),
        colours: Vec::with_capacity(corners),
        indices: Vec::with_capacity(hung.len() * (CORNERS - 2) * 3),
    };
    for ball in hung {
        let first = built.positions.len() as u32;
        for corner in 1..CORNERS as u32 - 1 {
            built.indices.extend([first, first + corner, first + corner + 1]);
        }
        built.positions.extend(ball.positions);
        built.lobes.extend(ball.lobes);
        built.told.extend(ball.told);
        built.uvs.extend(ball.uvs);
        built.colours.extend(ball.colours);
    }
    built
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [Kind; 7] = [
        Kind::Heap,
        Kind::Tower,
        Kind::Bank,
        Kind::Tuft,
        Kind::Streak,
        Kind::Scrap,
        Kind::Puff,
    ];

    #[test]
    fn a_lobe_s_eight_corners_hold_its_round_whole() {
        let all = corners();
        for (k, corner) in all.iter().enumerate() {
            // The middle of each side is on the round's edge, and nowhere
            // is a side inside it.
            let next = all[(k + 1) % CORNERS];
            assert!((((*corner + next) * 0.5).length() - 1.0).abs() < 1e-5);
            assert!(corner.length() > 1.0);
        }
        // A side lies level under it: nothing of a lobe is lower than its
        // round.
        let lowest = all.iter().map(|corner| corner.y).fold(f32::INFINITY, f32::min);
        assert!((lowest + 1.0).abs() < 1e-5, "{lowest}");
    }

    #[test]
    fn the_clouds_are_one_mesh_the_furthest_cloud_first_and_each_from_its_tails_up() {
        let hung = hung_clouds();
        assert!(hung.len() > 300 && hung.len() < 1_100, "{} lobes", hung.len());
        assert!(hung.windows(2).all(|pair| pair[0].out >= pair[1].out));
        let built = build();
        assert_eq!(built.positions.len(), hung.len() * CORNERS);
        assert_eq!(built.indices.len(), hung.len() * (CORNERS - 2) * 3);
        for told in [built.lobes.len(), built.told.len(), built.uvs.len(), built.colours.len()] {
            assert_eq!(told, built.positions.len());
        }
        assert!(built.indices.iter().all(|&index| (index as usize) < built.positions.len()));
        // Under a quarter of the corners the balls had.
        assert!(built.positions.len() < 9_000, "{}", built.positions.len());
        // Each face is wound to face the eye in the middle of the sky.
        for face in built.indices.chunks(3) {
            let [a, b, c] = [face[0], face[1], face[2]].map(|corner| Vec3::from(built.positions[corner as usize]));
            assert!((b - a).cross(c - a).dot(-a) > 0.0);
        }
        // Each cloud from under it up: its tails, and then its body.
        for cloud in sky_of_clouds() {
            let bodies = cloud.lobes.iter().position(Lobe::is_body).expect("a cloud has a body");
            assert!(cloud.lobes[bodies..].iter().all(Lobe::is_body), "{:?}", cloud.kind);
        }
    }

    #[test]
    fn a_cloud_has_a_darker_underside_with_a_lit_sliver_along_its_foot_and_tails() {
        // Hajun's picture, 2026-12-03: the body, a darker underside along
        // the lobes of its foot, scalloped, a thin lit rim along its edge;
        // and tails drawn out level.
        let clouds = sky_of_clouds();
        let mut tailed = 0;
        for cloud in &clouds {
            let bodies: Vec<&Lobe> = cloud.lobes.iter().filter(|lobe| lobe.is_body()).collect();
            let mut footed = 0;
            for lobe in &bodies {
                let Part::Body { shine, under, rim, .. } = lobe.part else {
                    unreachable!()
                };
                assert!((0.0..=1.0).contains(&shine));
                if under > 0.0 {
                    footed += 1;
                    // The underside is the lesser part of its lobe, and the
                    // sliver along its edge the lesser part of that; and it
                    // is a lobe of the foot, which stands on the cloud's
                    // own and not on another.
                    assert!(under > 0.2 && under < 0.8, "{under}");
                    assert!(rim > 0.0 && rim < under * 0.4, "{rim} of {under}");
                    assert!(lobe.foot().abs() < lobe.reach.y * 0.1, "{}", lobe.foot());
                } else {
                    assert_eq!(rim, 0.0);
                }
            }
            // (A puff, high overhead, has no foot at all.)
            if cloud.kind == Kind::Puff {
                assert_eq!(footed, 0);
                assert!(cloud.lobes.iter().all(Lobe::is_body));
            } else {
                assert!(footed >= 1 && footed <= bodies.len(), "{:?}: {footed} of {}", cloud.kind, bodies.len());
            }
            for lobe in cloud.lobes.iter().filter(|lobe| !lobe.is_body()) {
                let Part::Tail { rim } = lobe.part else { unreachable!() };
                assert!((0.0..0.8).contains(&rim) || rim == ALL_RIM, "{rim}");
                // Long, thin and level, at the cloud's foot.
                assert!(lobe.reach.x > lobe.reach.y * 4.5, "{lobe:?}");
                assert!(lobe.at.y > 0.0 && lobe.foot() > -lobe.reach.y);
            }
            // (A keel, and a tail or two.)
            if cloud.lobes.iter().filter(|lobe| !lobe.is_body()).count() > 1 {
                tailed += 1;
            }
        }
        // Two in five of them have a tail, at the least.
        assert!(tailed * 5 > clouds.len() * 2, "{tailed} of {}", clouds.len());
        // A cloud high in the sky has less of a rim than one low in it.
        assert!(rimmed(0.1) == 1.0 && rimmed(1.3) < 0.4);
    }

    #[test]
    fn a_dome_in_front_of_another_has_a_crescent_along_its_foot() {
        let clouds = sky_of_clouds();
        let mut hung = Vec::new();
        for cloud in &clouds {
            hang(cloud, &mut hung);
        }
        // Some corners of the body have a lobe behind them, and some have
        // only sky; none of what hangs under has either.
        let (mut behind, mut clear) = (0, 0);
        for ball in &hung {
            for (lobe, told) in ball.lobes.iter().zip(&ball.told) {
                if lobe[2] == 0.0 {
                    assert!((0.0..=1.0).contains(&told[0]) && (0.0..=1.0).contains(&told[1]));
                    if told[0] > 0.99 {
                        behind += 1;
                    } else if told[0] < 0.01 {
                        clear += 1;
                    }
                } else {
                    assert_eq!((told[0], told[1], told[2]), (0.0, 0.0, 0.0));
                }
            }
        }
        assert!(behind > 500 && clear > 500, "{behind} behind, {clear} clear");
        // The first lobe of a body has nothing behind it.
        let cloud = &clouds[0];
        let mut one = Vec::new();
        hang(cloud, &mut one);
        let first = one.iter().find(|ball| ball.body).expect("a body");
        assert!(first.told.iter().all(|told| told[0] == 0.0));
    }

    #[test]
    fn no_two_clouds_side_by_side_are_of_a_kind_and_they_are_of_every_size() {
        // Hajun, 2026-12-02: "i think every cloud look similar. they
        // should look different."
        let clouds = sky_of_clouds();
        for kind in KINDS {
            let count = clouds.iter().filter(|cloud| cloud.kind == kind).count();
            assert!(count >= 2, "{kind:?}: {count}");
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
        }
        // The highest many times the lowest.
        let body_of = |cloud: &Cloud| -> (f32, f32) {
            let body: Vec<&Lobe> = cloud.lobes.iter().filter(|lobe| lobe.is_body()).collect();
            let wide = body.iter().map(|lobe| lobe.at.x + lobe.reach.x).fold(f32::NEG_INFINITY, f32::max)
                - body.iter().map(|lobe| lobe.at.x - lobe.reach.x).fold(f32::INFINITY, f32::min);
            let high = body.iter().map(|lobe| lobe.top()).fold(f32::NEG_INFINITY, f32::max)
                - body.iter().map(|lobe| lobe.foot()).fold(f32::INFINITY, f32::min);
            (wide, high)
        };
        let whole: Vec<&Cloud> = clouds.iter().filter(|cloud| !matches!(cloud.kind, Kind::Scrap | Kind::Streak)).collect();
        let heights: Vec<f32> = whole.iter().map(|cloud| body_of(cloud).1 / cloud.distance).collect();
        let span = |all: &[f32]| all.iter().cloned().fold(0.0, f32::max) / all.iter().cloned().fold(f32::INFINITY, f32::min);
        assert!(span(&heights) > 5.0, "{}", span(&heights));
        // A tower is as high as it is wide, near enough; a bank is long and
        // low.
        for cloud in &whole {
            let (wide, high) = body_of(cloud);
            match cloud.kind {
                Kind::Tower => assert!(high / wide > 0.6, "{}", high / wide),
                Kind::Bank => assert!(high / wide < 0.42, "{}", high / wide),
                _ => {}
            }
        }
    }

    #[test]
    fn every_cloud_hangs_over_the_horizon_and_clear_of_the_camera() {
        for cloud in sky_of_clouds() {
            assert!(cloud.elevation > 0.015, "a cloud's foot under the horizon");
            // None right overhead, where it would only turn on the spot.
            assert!(cloud.elevation < 1.48, "{}", cloud.elevation);
            assert!(!cloud.lobes.is_empty());
            // Round the sky a whole number of times an hour, so that it is
            // where it was when the frame's time goes back to nothing; and
            // quicker than they first were.
            assert!(cloud.drift >= 2.0 && cloud.drift.fract() == 0.0);
            for lobe in &cloud.lobes {
                assert!(lobe.reach.min_element() > 0.02, "{lobe:?}");
            }
            // The lobes of its foot are one shape: each into the next.
            let mut foot: Vec<&Lobe> = cloud
                .lobes
                .iter()
                .filter(|lobe| matches!(lobe.part, Part::Body { under, .. } if under > 0.0))
                .collect();
            foot.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
            for pair in foot.windows(2) {
                assert!(pair[1].at.x - pair[0].at.x < (pair[0].reach.x + pair[1].reach.x) * 0.8, "{:?}", cloud.kind);
            }
        }
        for ball in hung_clouds() {
            for corner in &ball.positions {
                // Nothing of the sky comes near the camera in its middle,
                // nor hangs under the horizon.
                assert!(Vec3::from(*corner).length() > 40.0, "{corner:?}");
                assert!(corner[1] > 0.0, "{corner:?} of a {:?}", ball.kind);
            }
            for lobe in &ball.lobes {
                assert!(Vec2::new(lobe[0], lobe[1]).length() < 1.1 && [0.0, 1.0].contains(&lobe[2]));
            }
            for uv in &ball.uvs {
                assert!((0.0..=1.0).contains(&uv[1]));
            }
            for colour in &ball.colours {
                assert!(colour[0] > 0.9 && colour[0] < 1.1 && (0.0..=1.0).contains(&colour[1]));
                assert!([0.0, 1.0].contains(&colour[2]) && colour[3] == 1.0);
            }
        }
    }

    #[test]
    fn there_are_clouds_overhead_and_the_far_ones_are_all_but_one_colour() {
        // Hajun, 2026-12-02: "it seems there is not much cloud directly
        // above the sky, so add some cloud above too".
        let clouds = sky_of_clouds();
        let overhead: Vec<&Cloud> = clouds.iter().filter(|cloud| cloud.elevation > 0.85).collect();
        assert!(overhead.len() >= 8);
        assert!(overhead.iter().any(|cloud| cloud.elevation > 78.0f32.to_radians()));
        for quarter in 0..4 {
            let from = quarter as f32 * TAU / 4.0;
            assert!(overhead.iter().any(|cloud| (cloud.azimuth - from).rem_euclid(TAU) < TAU / 4.0), "none in quarter {quarter}");
        }
        // The banks along the horizon are far off, the ones overhead not.
        for cloud in &clouds {
            if cloud.drift == FAR_DRIFT {
                assert!(cloud.far > 0.5);
            }
            if cloud.elevation > 0.85 {
                assert_eq!(cloud.far, 0.0);
            }
            // What is looked up at from under is a puff, which has no way
            // up; what is seen from the side stands on a foot.
            assert_eq!(cloud.kind == Kind::Puff, cloud.elevation > 0.85, "{:?} at {}", cloud.kind, cloud.elevation);
        }
        // A puff is as high as it is wide, near enough, round its middle.
        for cloud in clouds.iter().filter(|cloud| cloud.kind == Kind::Puff) {
            let (least, most) = cloud.reaches();
            let (wide, high) = (most.x - least.x, most.y - least.y);
            assert!(high / wide > 0.6 && high / wide < 1.4, "{}", high / wide);
            assert!((least.x + most.x).abs() < wide * 0.01);
            assert!(cloud.lobes.len() >= 5);
        }
    }

    #[test]
    fn the_heart_is_a_heart_and_is_turned_off() {
        // Hajun, 2026-12-03: "i dont like the heart cloud, remove it".
        assert!(!HEART);
        assert!(sky_of_clouds().iter().all(|cloud| cloud.kind != Kind::Heart));
        // (Kept: two lobes with the notch between them, narrowing to a
        // point.)
        let lobes = heart(13.0);
        let across = |y: f32| {
            let mut span: Option<(f32, f32)> = None;
            for lobe in &lobes {
                let off = (y - lobe.at.y) / lobe.reach.y;
                if off.abs() < 1.0 {
                    let half = lobe.reach.x * (1.0 - off * off).sqrt();
                    let (from, to) = (lobe.at.x - half, lobe.at.x + half);
                    span = Some(span.map_or((from, to), |(a, b): (f32, f32)| (a.min(from), b.max(to))));
                }
            }
            span
        };
        let wide = |y: f32| across(y).map_or(0.0, |(from, to)| to - from);
        assert!(wide(13.0 * 0.66) > wide(13.0 * 0.3) * 1.25 && wide(13.0 * 0.3) > wide(13.0 * 0.05) * 2.0);
        let top = 13.0 * 0.9;
        assert!(across(top).is_some() && lobes.iter().all(|lobe| lobe.out(Vec2::new(0.0, top)) > 1.0));
    }

    #[test]
    fn the_clouds_cover_no_more_of_the_sky_than_those_before_them() {
        // What is drawn see-through is what the clouds cost. The first sky
        // of 2026-12-02 (APK 76): 312 balls, 7,715 square degrees between
        // them as the eye sees them, and 2,722 in the one look with the
        // most in it, the camera's 98 degrees by 66. Here it is every
        // corner of every lobe that is counted, the round and what is cut
        // away round it.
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
                        let way = ball.positions.iter().map(|corner| Vec3::from(*corner)).sum::<Vec3>().normalize();
                        let ahead = way.dot(forward);
                        ahead > 0.0 && (way.dot(right) / ahead).abs() < across && (way.dot(over) / ahead).abs() < up
                    })
                    .map(|ball| ball.spread)
                    .sum();
                most = most.max(inside);
            }
        }
        assert!(most < 2_722.0, "{most}");
        // Every kind is some of it; and the body is nearly all of it, the
        // tails thin.
        let of = |kind: Kind| hung.iter().filter(|ball| ball.kind == kind).map(|ball| ball.spread).sum::<f32>();
        for kind in KINDS {
            assert!(of(kind) > 15.0, "{kind:?}: {}", of(kind));
        }
        let bodies: f32 = hung.iter().filter(|ball| ball.body).map(|ball| ball.spread).sum();
        assert!(bodies > spread * 0.85 && bodies < spread, "{bodies} of {spread}");
    }
}
