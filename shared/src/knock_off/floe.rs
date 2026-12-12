//! The island of ice each game of Knock Off is played on (since 2026-11-27;
//! Hajun: "right now, it always forms the same shape of island (circle). i
//! want it to be so that each game, a truly random shape of island forms.
//! check out blobmaker.app, and set both the two sliders all the way to the
//! right side and click random generate, i want that kind of style of shape
//! to be generated each game (truly random based on code, not just selecting
//! from a pre-generateed random array)"): a [`Floe`], thrown afresh for every
//! table from a seed nobody chose ([`super::Island`]), as blobmaker.app throws
//! its blobs.
//!
//! **Blobmaker's own way**, read out of the code its page runs on
//! 2026-11-27, with both its sliders all the way right: twelve points evenly
//! round a middle (its "complexity" at its most, 12), each as far out as a
//! throw between all but nothing and the most (its "contrast" at its most, 8:
//! `100 - (12.5 * 8 - 0.01)` to `100` of 100), and the outline the closed
//! curve those twelve pull smooth (d3's `curveBasisClosed`, a closed cubic
//! B-spline, which passes near each point without going through it). Every
//! blob it throws has a size of its own in its box; every island here is
//! made as big as the disc of [`AREA_RADIUS`] (mine), so that every game has
//! as much ice to play on, whatever its shape.
//!
//! **To the bit.** Whether someone's middle is past the edge is the slide's
//! to say on every machine alike ([`super::Slide`]), so the outline is made
//! by `+ - * /` and the square root alone, from the seed by whole numbers
//! ([`Dice`]), its points' ways out written down rather than worked out with
//! `cos` and `sin`, and it is asked of by them alone ([`Floe::holds`]): the
//! server sends the seed and every device makes the very same outline. What
//! the rest asks of it (how far in from the edge a spot is, where the ice is
//! deepest, where to stand someone) is the asking machine's own, and goes by
//! nothing it has to agree on with another.
//!
//! **An outline for every turn.** The ice breaks from its edge at the end of
//! every turn, and since 2026-12-06 differently every game and every turn
//! (Hajun, 2026-12-05: "right now, the knock off map becomes smaller at the
//! same rate each game, but i think it should be random, so sometimes it
//! shrinks a bunch, sometimes it shrinks normal, and also the center of the
//! region it shrinks can also be random each time so sometimes just the top
//! region shrinks, somtime right, sometime center/all equally, etc, rly
//! randomly"): how much goes and where are thrown for each break
//! ([`Floe::thrown`], [`broken`]), since 2026-12-12 never less than a fifth
//! of the ice, whatever the shape ([`LEAST_TAKEN`]; Hajun: "sometime the
//! total shrink amount after a round is soo little"), from the island's own
//! seed, so that nothing more is sent and every machine has the same ice in
//! every turn, to the bit. Each turn's outline is the one before it with
//! every point brought in along its own way from the middle by its own
//! share: all round evenly, a bite out of one side, two, a straight cut, or
//! some of each.
//! Every point of the outline can be seen from that middle (it is
//! star-shaped round it, which is checked as it is made), so every outline
//! lies within the one before, never crosses itself and is one piece, and
//! whichever way someone looks out from the middle, the edge is one place.
//! Until then what was left was the whole outline made smaller toward that
//! middle, [`KEEPS`] of its size a turn; a round island still breaks so
//! ([`Floe::round`]).

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use bevy::math::Vec2;

use super::{BODY, FIRST_TURN, KEEPS, LAST_TURN, ON_THE_LINE, size_in};
use crate::bots::Dice;

/// How many points blobmaker pulls its outline round: its "complexity" at
/// its most (it goes from 3 to 12).
pub const POINTS: usize = 12;

/// The least a point may be out from the middle, as a share of the most:
/// blobmaker's "contrast" at its most (8, of 1 to 8) throws each between
/// 0.01 and 100 of 100.
const LEAST_OUT: f32 = 0.0001;

/// How many points of the outline each span of its curve, between two of
/// blobmaker's points, is drawn with; and so how many there are round the
/// whole of it ([`RIM`]): close enough that the outline is a smooth curve
/// to look at and to play on, 4 to 15 cm apart round an island of the usual
/// size.
const STEPS: usize = 16;
pub const RIM: usize = POINTS * STEPS;

/// How big every island is, in metres: as big as the disc this far out
/// (mine). The disc Knock Off was played on until 2026-11-27 was 12 m out;
/// an island of blobmaker's reaches about one and a half times further from
/// its middle than the disc as big as it does, and is fitted on the screen
/// by how far it reaches, so the disc 12 m out would have stood its players
/// half as big again further off. At 10 a game is fitted from as far off as
/// it was, or a little further.
pub const AREA_RADIUS: f32 = 10.0;

/// How far in from the edge someone who was off the ice is stood back on
/// it, in metres (mine): half a body, so that their middle is not on the
/// very line.
pub const STOOD_BACK: f32 = 0.5 * BODY;

/// How the outline's points are filed by which way they lie from the middle
/// ([`turn_of`]), to find the two a way out passes between at once: in
/// buckets of a 64th of a quarter turn each.
const QUARTER_BUCKETS: f32 = 64.0;
const BUCKETS: usize = 256;

/// Which way each of blobmaker's points lies from the middle: a twelfth of a
/// turn apart, from +x toward +z (blobmaker starts at the top of its box and
/// goes clockwise; any way round throws the same shapes). Written out, never
/// worked out with `cos` and `sin`, which two machines may round apart.
const WAYS: [(f32, f32); POINTS] = [
    (1.0, 0.0),
    (0.866_025_4, 0.5),
    (0.5, 0.866_025_4),
    (0.0, 1.0),
    (-0.5, 0.866_025_4),
    (-0.866_025_4, 0.5),
    (-1.0, 0.0),
    (-0.866_025_4, -0.5),
    (-0.5, -0.866_025_4),
    (0.0, -1.0),
    (0.5, -0.866_025_4),
    (0.866_025_4, -0.5),
];

/// What the pulls of a span's four points add up to ([`pulls`]).
const WHOLE: f32 = 6.0 * (STEPS * STEPS * STEPS) as f32;

/// What the dice an island's breaks are thrown by begin from, beside its
/// seed: a throwing of their own, so that the island a seed throws is the
/// one it threw before the breaks were thrown at all (2026-12-06).
const BREAKS: u64 = 0xB4EA_C0FF_1CE5_1205;

/// The least share of the ice any break takes, whatever its shape and
/// whichever side it takes it from (since 2026-12-12; Hajun: "sometime the
/// total shrink amount after a round is soo little. i think even tho its
/// random like which side or shape it shrinks from like it is now, it should
/// still be above a minimum total threshold for the amount of shrink"; a
/// fifth, mine). Until then two breaks in five took less than a fifth, one
/// in nine less than a tenth, and the gentlest kept 0.97 of the ice's size,
/// taking 6% of the ice.
const LEAST_TAKEN: f32 = 0.2;

/// The most of its size (how far across it is, not how much ice there is)
/// a break keeps, the gentlest a break comes: the root of the four fifths of
/// the ice [`LEAST_TAKEN`] leaves, 0.894. By the square root, which every
/// machine takes alike.
fn gentlest() -> f32 {
    (1.0 - LEAST_TAKEN).sqrt()
}

/// How much of its size the ice keeps through the harshest break (Hajun,
/// 2026-12-05: "sometimes it shrinks a bunch, sometimes it shrinks normal";
/// mine): what a break keeps is thrown for every break between the gentlest
/// ([`gentlest`]) and this, most often nearer the gentle end.
const HARSHEST: f32 = 0.55;

/// The least the first break of a game keeps (mine): everyone begins where
/// they stood before the game, and nobody should find most of the island
/// going under them in the turn they have had no move in yet. Since
/// 2026-12-12 what the first break keeps is thrown between the gentlest
/// ([`gentlest`]) and this, as every other break's is between the gentlest
/// and [`HARSHEST`]; until then a quarter of all first breaks were held
/// here, at the most a first break may take.
const FIRST_KEEPS: f32 = 0.8;

/// How far from what it was until 2026-12-06 ([`size_in`]) the ice's size
/// may stray in any turn, as so many times that, at the least and at the
/// most (mine): a run of harsh breaks is held here, and a run of gentle
/// ones, so that no game is over in three turns for want of ice, and none
/// has an island in its tenth turn that nobody can be knocked off.
const BAND: (f32, f32) = (0.72, 1.3);

/// How hard each break is drawn back toward that size (mine): how much a
/// break takes beyond the gentlest, as thrown, is made more by so many
/// times how much bigger the ice is than that size, and less by as many
/// times how much smaller (a tenth bigger, and three tenths more), never
/// less than nothing and never more than the harshest takes. After harsh
/// breaks the next are gentler more often than not, and after gentle ones
/// harsher, so that the ice seldom comes to the ends of [`BAND`] at all,
/// where every break would be alike until it left them; and since
/// 2026-12-12 no break is drawn gentler than the gentlest, nor held there
/// more often than it is thrown there. (Until then a quarter of how much
/// bigger the ice was came off what a break kept, so that a break could be
/// drawn as gentle as 0.97 of the ice's size.)
const PULL: f32 = 3.0;

/// Whether a test run throws how much each break takes as it was thrown
/// until 2026-12-12 (`RT_KO_BREAKS=before`, to measure the change by:
/// between 0.95 and [`HARSHEST`] of the ice's size, a quarter of how much
/// bigger than [`size_in`] the ice was coming off what was kept, and never
/// more than 0.97 kept). Never outside a test.
#[cfg(test)]
fn as_before() -> bool {
    std::env::var("RT_KO_BREAKS").as_deref() == Ok("before")
}
#[cfg(not(test))]
const fn as_before() -> bool {
    false
}

/// How much of what a break takes goes evenly all round, thrown for every
/// break between these and held between nothing and all of it (Hajun:
/// "sometimes just the top region shrinks, somtime right, sometime
/// center/all equally, etc, rly randomly"): so about a break in six is even
/// all round, as every break was, about one in five takes nothing but a
/// bite, and the rest are some of each.
const EVENLY: (f32, f32) = (-0.35, 1.25);

/// Of the breaks that take a side, how many take it as one straight cut,
/// and how many as two bites; the rest as one bite (mine: "now and then").
const CUTS: f32 = 0.18;
const TWO_BITES: f32 = 0.2;

/// How wide a bite is, in quarter turns either side of its middle
/// ([`turn_of`]), thrown between these: a bay a fifth of the way round the
/// island, or the whole of one side of it.
const BITE_WIDE: (f32, f32) = (0.4, 1.3);

/// How deep a bite may go at its middle, as a share of how far out the
/// edge is there: the narrowest bite and the widest (a narrow one that deep
/// would be a slot nobody could stand beside). The first break's, no
/// deeper than [`FIRST_DEEP`].
const BITE_DEEP: (f32, f32) = (0.4, 0.8);
const FIRST_DEEP: f32 = 0.5;

/// How near the middle a straight cut may pass, as a share of how far out
/// the island reaches that way; and the first break's.
const CUT_LEAVES: f32 = 0.3;
const FIRST_CUT_LEAVES: f32 = 0.5;

/// How near the middle the island was thrown round a bite or a cut may
/// come, as a share of how far out the disc as big as the ice that will be
/// left reaches: no nearer, so that a break never leaves two fields of ice
/// joined by a neck through that middle. (A point of the edge already
/// nearer than this is left where it is.)
const CORE: f32 = 0.35;

/// How many times the search for how deep a bite goes halves what is left
/// to look in: to a four-millionth of the deepest it may.
const HALVINGS: usize = 22;

/// How much each of four of blobmaker's points in a row pulls the outline,
/// `step` of [`STEPS`] along the span between the middle two: a uniform
/// cubic B-spline's weights, in [`WHOLE`]ths, whole numbers that an `f32`
/// holds exactly.
fn pulls(step: usize) -> [f32; 4] {
    let (j, n) = (step as i32, STEPS as i32);
    [
        (n - j).pow(3),
        3 * j.pow(3) - 6 * n * j * j + 4 * n.pow(3),
        -3 * j.pow(3) + 3 * n * j * j + 3 * n * n * j + n.pow(3),
        j.pow(3),
    ]
    .map(|weight| weight as f32)
}

/// Which way `(x, z)` points from the middle, as a number that rises with
/// the angle from +x toward +z, from 0 to all but 4 for a whole turn: in
/// each quarter, how much of the way's length along the two axes is across
/// it. By `+ - /` alone, for the slide. Not a number for no way at all.
fn turn_of(x: f32, z: f32) -> f32 {
    let (ax, az) = (x.abs(), z.abs());
    let across = az / (ax + az);
    match (x >= 0.0, z >= 0.0) {
        (true, true) => across,
        (false, true) => 2.0 - across,
        (false, false) => 2.0 + across,
        (true, false) => 4.0 - across,
    }
}

/// The way (of length one) whose [`turn_of`] is `turn`, from 0 to 4: by
/// `+ - * /` and the square root alone, as the breaks are thrown.
fn way_of(turn: f32) -> Vec2 {
    let quarter = (turn as u32).min(3);
    let across = turn - quarter as f32;
    let along = 1.0 - across;
    let long = (along * along + across * across).sqrt();
    let (along, across) = (along / long, across / long);
    match quarter {
        0 => Vec2::new(along, across),
        1 => Vec2::new(-across, along),
        2 => Vec2::new(-along, -across),
        _ => Vec2::new(across, -along),
    }
}

/// Twice the area inside `rim`, an outline anticlockwise as x turns toward
/// z: added up side by side from the first, the same on every machine.
fn twice(rim: &[Vec2]) -> f32 {
    let mut twice = 0.0f32;
    for i in 0..rim.len() {
        let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
        twice += a.x * b.y - b.x * a.y;
    }
    twice
}

/// The ways out from the middle that the points of every turn's outline lie
/// along, the same in every turn (a break brings each point in along its
/// own): each one's [`turn_of`], rising all round from the first, and where
/// to begin looking one up.
#[derive(Clone, PartialEq, Debug)]
struct Fan {
    turns: Vec<f32>,
    /// For each bucket of ways ([`BUCKETS`]), the last point of the outline
    /// whose way is not past the bucket's first (or the first point).
    first: Vec<u16>,
}

impl Fan {
    /// Which side of an outline a way out from the middle passes through:
    /// the one from that point to the next, by `turn`, a way's
    /// [`turn_of`].
    fn side_at(&self, turn: f32) -> usize {
        let last = RIM - 1;
        if turn.is_nan() || turn < self.turns[0] || turn >= self.turns[last] {
            return last;
        }
        let bucket = ((turn * QUARTER_BUCKETS) as usize).min(BUCKETS - 1);
        let mut at = usize::from(self.first[bucket]);
        while at < last && self.turns[at + 1] <= turn {
            at += 1;
        }
        at
    }
}

/// The ice of one turn: its outline, and what is asked of it.
#[derive(Clone, Debug)]
struct Outline {
    /// [`RIM`] points round it, anticlockwise as x turns toward z, each on
    /// its own way of the island's [`Fan`].
    rim: Vec<Vec2>,
    /// How long each side of it is, from each point to the next.
    lengths: Vec<f32>,
    /// How far from the middle it reaches at the furthest.
    furthest: f32,
    /// How big it is, as a share of the whole island: how far across, the
    /// root of its share of the island's ice.
    across: f32,
    /// Its deepest spot, the furthest in from every edge, and how far in
    /// that is: found the first time it is asked for ([`Outline::heart`]).
    heart: OnceLock<(Vec2, f32)>,
}

impl PartialEq for Outline {
    /// The same ice: the same outline (whether or not its deepest spot has
    /// been looked for yet).
    fn eq(&self, other: &Self) -> bool {
        self.rim == other.rim && self.across == other.across
    }
}

impl Outline {
    fn new(rim: Vec<Vec2>, across: f32) -> Self {
        let lengths = (0..RIM)
            .map(|i| {
                let (a, b) = (rim[i], rim[(i + 1) % RIM]);
                let (ex, ez) = (b.x - a.x, b.y - a.y);
                (ex * ex + ez * ez).sqrt()
            })
            .collect();
        let furthest = rim.iter().map(|at| at.length()).fold(0.0, f32::max);
        Self {
            rim,
            lengths,
            furthest,
            across,
            heart: OnceLock::new(),
        }
    }

    /// Whether `(x, z)` is on it, its middle no further past the edge than
    /// `slack`: by `+ - * /` alone, so that every machine says the same of
    /// the same numbers ([`super::Slide`] asks it, at every step). The very
    /// middle is on it; anything not a number, or past every number, is not.
    fn holds(&self, fan: &Fan, x: f32, z: f32, slack: f32) -> bool {
        let reach = x.abs() + z.abs();
        if reach == 0.0 {
            return true;
        }
        if !reach.is_finite() || reach <= 0.0 {
            return false;
        }
        let side = fan.side_at(turn_of(x, z));
        let (a, b) = (self.rim[side], self.rim[(side + 1) % RIM]);
        let (ex, ez) = (b.x - a.x, b.y - a.y);
        // Inside an anticlockwise outline is on the left of each side.
        ex * (z - a.y) - ez * (x - a.x) >= -slack * self.lengths[side]
    }

    /// The nearest point of it to `at`, and the side it is on.
    fn nearest_on_rim(&self, at: Vec2) -> (Vec2, usize) {
        let mut best = (f32::INFINITY, Vec2::ZERO, 0);
        for side in 0..RIM {
            let (a, b) = (self.rim[side], self.rim[(side + 1) % RIM]);
            let along = b - a;
            let share = ((at - a).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
            let on = a + along * share;
            let far = on.distance_squared(at);
            if far < best.0 {
                best = (far, on, side);
            }
        }
        (best.1, best.2)
    }

    /// How far in from its edge `at` is, in metres: less than nothing past
    /// it.
    fn depth(&self, fan: &Fan, at: Vec2) -> f32 {
        let (on, _) = self.nearest_on_rim(at);
        let far = on.distance(at);
        if self.holds(fan, at.x, at.y, 0.0) { far } else { -far }
    }

    /// Its deepest spot, and how deep it is.
    fn heart(&self, fan: &Fan) -> (Vec2, f32) {
        *self.heart.get_or_init(|| self.find_the_heart(fan))
    }

    /// Its deepest spot, and how deep it is: the best of spots out along
    /// every few of its points, then walked uphill to where it is deepest,
    /// ever finer. This machine's own sum, which nothing has to agree on
    /// with another's.
    fn find_the_heart(&self, fan: &Fan) -> (Vec2, f32) {
        let mut best = (Vec2::ZERO, self.depth(fan, Vec2::ZERO));
        for side in (0..RIM).step_by(4) {
            for k in 1..16 {
                let at = self.rim[side] * (k as f32 / 16.0);
                let deep = self.depth(fan, at);
                if deep > best.1 {
                    best = (at, deep);
                }
            }
        }
        let mut step = 0.05 * self.furthest;
        while step > 0.002 {
            let mut moved = false;
            for k in 0..8 {
                let at = best.0 + Vec2::from_angle(k as f32 * TAU / 8.0) * step;
                let deep = self.depth(fan, at);
                if deep > best.1 {
                    best = (at, deep);
                    moved = true;
                }
            }
            if !moved {
                step *= 0.5;
            }
        }
        best
    }

    /// The nearest spot to `at` on it at least `margin` in from its edge (no
    /// further in than it is deep, though): `at` itself if it is; or in from
    /// the nearest point of the edge, square to it; or, where the edge turns
    /// or narrows too much for that, as near as there is on the way from
    /// there to its deepest spot.
    fn nearest_inside(&self, fan: &Fan, at: Vec2, margin: f32) -> Vec2 {
        let margin = margin.clamp(0.0, 0.9 * self.heart(fan).1);
        if self.depth(fan, at) >= margin {
            return at;
        }
        let (on, side) = self.nearest_on_rim(at);
        let along = (self.rim[(side + 1) % RIM] - self.rim[side]).normalize_or(Vec2::X);
        // In, square to the edge: the left of an anticlockwise outline.
        let tried = on + Vec2::new(-along.y, along.x) * margin;
        if self.depth(fan, tried) >= margin * 0.98 {
            return tried;
        }
        // Where the edge turns or narrows too much for that (the tip of a
        // thin arm): the nearest to `at` of the spots deep enough on the
        // first ring round that point of the edge that has any, ring after
        // ring a fifth of a metre further out.
        let reach = 2.0 * self.furthest;
        let mut ring = 1;
        while ring as f32 * 0.2 <= reach && ring <= 500 {
            let out = ring as f32 * 0.2;
            let count = (24 + 6 * ring).min(240);
            let found = (0..count)
                .map(|k| on + Vec2::from_angle(k as f32 * TAU / count as f32) * out)
                .filter(|&spot| self.depth(fan, spot) >= margin)
                .min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)));
            if let Some(found) = found {
                return found;
            }
            ring += 1;
        }
        self.heart(fan).0
    }

    /// The nearest spot to `near` on it at least `margin` in from its edge
    /// and at least `clear` from every one of `others`: the nearest on the
    /// ice ([`Outline::nearest_inside`]), if that is clear; otherwise the
    /// first clear one looking round it, ring after ring further out; or,
    /// nowhere being clear, that nearest on the ice.
    fn free_spot(&self, fan: &Fan, near: Vec2, others: &[Vec2], margin: f32, clear: f32) -> Vec2 {
        let start = self.nearest_inside(fan, near, margin);
        let margin = margin.clamp(0.0, 0.9 * self.heart(fan).1);
        let fits = |at: Vec2| others.iter().all(|other| other.distance_squared(at) >= clear * clear) && self.depth(fan, at) >= margin;
        if fits(start) {
            return start;
        }
        let reach = 2.0 * self.furthest + clear;
        let mut ring = 1;
        while (ring as f32) * 0.25 <= reach && ring <= 400 {
            let out = ring as f32 * 0.25;
            let count = (6 * ring).clamp(8, 96);
            for k in 0..count {
                let at = start + Vec2::from_angle(k as f32 * TAU / count as f32) * out;
                if fits(at) {
                    return at;
                }
            }
            ring += 1;
        }
        start
    }

    /// How far from the middle it is along `way` (of any length), in metres.
    fn reach_toward(&self, fan: &Fan, way: Vec2) -> f32 {
        let Some(way) = way.try_normalize() else {
            return 0.0;
        };
        let side = fan.side_at(turn_of(way.x, way.y));
        let (a, b) = (self.rim[side], self.rim[(side + 1) % RIM]);
        let edge = b - a;
        // Where `way * t` meets the side from `a` to `b`.
        let across = way.perp_dot(edge);
        if across.abs() < 1e-9 {
            return a.length().min(b.length());
        }
        (a.perp_dot(edge) / across).max(0.0)
    }

    /// Where a slide from `at` along `way` (of length one) first takes its
    /// middle off it, in metres along it, if it goes no further than
    /// `reach`: none if it stays on all the way.
    fn leaves(&self, fan: &Fan, at: Vec2, way: Vec2, reach: f32) -> Option<f32> {
        if !self.holds(fan, at.x, at.y, ON_THE_LINE) {
            return Some(0.0);
        }
        let mut first: Option<f32> = None;
        for side in 0..RIM {
            let (a, b) = (self.rim[side], self.rim[(side + 1) % RIM]);
            let edge = b - a;
            let across = way.perp_dot(edge);
            if across.abs() < 1e-9 {
                continue;
            }
            let to_a = a - at;
            let along = to_a.perp_dot(edge) / across;
            let on_edge = to_a.perp_dot(way) / across;
            if along > 0.0 && along <= reach && (0.0..=1.0).contains(&on_edge) && first.is_none_or(|first| along < first) {
                first = Some(along);
            }
        }
        first
    }
}

/// The least of its way out from the middle each point of `rim` may be
/// left at by a bite or a cut, as a share of it: as near the middle as
/// `core`, in metres; a point already that near is left where it is.
fn least_kept(rim: &[Vec2], core: f32) -> Vec<f32> {
    rim.iter()
        .map(|at| {
            let out = (at.x * at.x + at.y * at.y).sqrt();
            if out > core { core / out } else { 1.0 }
        })
        .collect()
}

/// How much each side of `rim` turns about the middle: twice the area of
/// the triangle it makes with it ([`twice`] adds them up).
fn turning(rim: &[Vec2]) -> Vec<f32> {
    (0..rim.len())
        .map(|i| {
            let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
            a.x * b.y - b.x * a.y
        })
        .collect()
}

/// Twice the area that goes from an outline whose sides turn `turning`
/// about the middle when each of its points is brought in to `kept` of its
/// way out.
fn taken(turning: &[f32], kept: impl Fn(usize) -> f32) -> f32 {
    let count = turning.len();
    let (mut was, mut left) = (0.0f32, 0.0f32);
    for i in 0..count {
        was += turning[i];
        left += kept(i) * kept((i + 1) % count) * turning[i];
    }
    was - left
}

/// `rim` with a bite out of it toward `toward` (a way's [`turn_of`]), `wide`
/// quarter turns either side of that: each point within it brought in along
/// its own way from the middle, the most at the bite's middle and fading to
/// nothing at its ends, as deep as takes `take` (twice the area), but no
/// deeper at its middle than `deepest` of the way out, and nowhere nearer
/// the middle than `core`. Never more than `take`.
fn bite(fan: &Fan, rim: &[Vec2], toward: f32, wide: f32, deepest: f32, core: f32, take: f32) -> Vec<Vec2> {
    // How much of the bite each point is in: all of it at its middle, none
    // from its ends on.
    let bump: Vec<f32> = fan
        .turns
        .iter()
        .map(|&turn| {
            let mut off = (turn - toward).abs();
            if off > 2.0 {
                off = 4.0 - off;
            }
            let across = off / wide;
            if across >= 1.0 {
                0.0
            } else {
                let rest = 1.0 - across * across;
                rest * rest
            }
        })
        .collect();
    let least = least_kept(rim, core);
    let turning = turning(rim);
    let kept = |depth: f32, i: usize| (1.0 - depth * bump[i]).max(least[i]);
    let depth = if taken(&turning, |i| kept(deepest, i)) <= take {
        deepest
    } else {
        let (mut low, mut high) = (0.0f32, deepest);
        for _ in 0..HALVINGS {
            let middle = 0.5 * (low + high);
            if taken(&turning, |i| kept(middle, i)) <= take {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    };
    (0..rim.len()).map(|i| rim[i] * kept(depth, i)).collect()
}

/// `rim` with one straight cut across it, square to `toward` (of length
/// one): every point past the cut's line brought in along its own way from
/// the middle onto it, the line as near the middle as takes `take` (twice
/// the area), but no nearer than `leaves` of how far out the outline
/// reaches that way, and no point brought nearer the middle than `core`.
/// Never more than `take`.
fn cut(rim: &[Vec2], toward: Vec2, leaves: f32, core: f32, take: f32) -> Vec<Vec2> {
    let along: Vec<f32> = rim.iter().map(|at| at.x * toward.x + at.y * toward.y).collect();
    let most = along.iter().copied().fold(0.0, f32::max);
    if most <= 0.0 {
        return rim.to_vec();
    }
    let least = least_kept(rim, core);
    let turning = turning(rim);
    let kept = |line: f32, i: usize| if along[i] > line { (line / along[i]).max(least[i]) } else { 1.0 };
    let nearest = leaves * most;
    let line = if taken(&turning, |i| kept(nearest, i)) <= take {
        nearest
    } else {
        let (mut low, mut high) = (nearest, most);
        for _ in 0..HALVINGS {
            let middle = 0.5 * (low + high);
            if taken(&turning, |i| kept(middle, i)) > take {
                low = middle;
            } else {
                high = middle;
            }
        }
        high
    };
    (0..rim.len()).map(|i| rim[i] * kept(line, i)).collect()
}

/// The outline `rim` once a break has taken its edge, keeping `keep` of its
/// size (so `keep` times `keep` of its ice), thrown by `dice` (Hajun,
/// 2026-12-05: "sometimes just the top region shrinks, somtime right,
/// sometime center/all equally, etc, rly randomly"): so much of what goes,
/// thrown, goes evenly all round ([`EVENLY`]), every point brought in
/// toward the middle by the same share, as every break did until then; the
/// rest goes out of a side thrown for it: one bite, or two, or a straight
/// cut ([`bite`], [`cut`]). Each point is brought in along its own way from
/// the middle and never out, so what is left lies within what was, is seen
/// whole from the middle as it was, and is one piece. By `+ - * /` and the
/// square root alone, from whole-number dice: the same on every machine, to
/// the bit. The first break of a game is `mild`: one bite at the most, no
/// deeper than [`FIRST_DEEP`], or a cut no nearer the middle than
/// [`FIRST_CUT_LEAVES`].
fn broken(fan: &Fan, rim: &[Vec2], dice: &mut Dice, keep: f32, mild: bool) -> Vec<Vec2> {
    let now = twice(rim);
    let left = now * keep * keep;
    let evenly = dice.between(EVENLY.0, EVENLY.1).clamp(0.0, 1.0);
    let uneven = (1.0 - evenly) * (now - left);
    let core = CORE * (left / TAU).sqrt();
    let kind = dice.roll();
    let mut bitten = rim.to_vec();
    if uneven > 0.0 {
        if kind < CUTS {
            let toward = way_of(4.0 * dice.roll());
            bitten = cut(&bitten, toward, if mild { FIRST_CUT_LEAVES } else { CUT_LEAVES }, core, uneven);
        } else {
            let (shares, bites) = if kind < CUTS + TWO_BITES && !mild {
                let first = dice.between(0.3, 0.7);
                ([first, 1.0 - first], 2)
            } else {
                ([1.0, 0.0], 1)
            };
            for share in &shares[..bites] {
                let toward = 4.0 * dice.roll();
                let wide = dice.between(BITE_WIDE.0, BITE_WIDE.1);
                let deepest = BITE_DEEP.0 + (BITE_DEEP.1 - BITE_DEEP.0) * (wide - BITE_WIDE.0) / (BITE_WIDE.1 - BITE_WIDE.0);
                let deepest = if mild { deepest.min(FIRST_DEEP) } else { deepest };
                bitten = bite(fan, &bitten, toward, wide, deepest, core, share * uneven);
            }
        }
    }
    // And the rest of what goes, evenly: to just the ice the break leaves.
    let evenly = (left / twice(&bitten)).sqrt().min(1.0);
    bitten.iter().map(|&at| at * evenly).collect()
}

/// The island of ice a game of Knock Off is played on: its outline in every
/// turn, round the middle of the world, the first turn's the whole of it.
#[derive(Clone, PartialEq, Debug)]
pub struct Floe {
    fan: Fan,
    /// The ice of every turn there is ([`LAST_TURN`] of them), the first
    /// turn's first.
    ices: Vec<Outline>,
}

impl Floe {
    /// An island of blobmaker's, thrown from `seed`, and how its edge breaks
    /// at the end of every turn, thrown from it too ([`broken`]): the same
    /// seed, the same island and the same ice in every turn, to the bit, on
    /// every machine. Should twelve throws ever make an outline that cannot
    /// be seen whole from its middle (none did in thousands tried), the next
    /// twelve are thrown, and so on; and should the dice somehow never make
    /// one, a round island.
    pub fn thrown(seed: u64) -> Self {
        let mut dice = Dice::new(seed);
        for _ in 0..64 {
            let out: [f32; POINTS] = std::array::from_fn(|_| LEAST_OUT + (1.0 - LEAST_OUT) * dice.roll());
            if let Some((fan, whole)) = Self::whole(&out, AREA_RADIUS) {
                let ices = Self::broken_as_thrown(&fan, whole, &mut Dice::new(seed ^ BREAKS));
                return Self { fan, ices };
            }
        }
        Self::round(AREA_RADIUS)
    }

    /// A round island as big as the disc `radius` out (its outline within
    /// a tenth of a per cent of that disc's), for trying things on: made as
    /// every island is, of blobmaker's twelve points, all as far out, and
    /// breaking evenly all round, [`KEEPS`] of its size left each turn, as
    /// every island broke until 2026-12-06.
    pub fn round(radius: f32) -> Self {
        Self::of(&[1.0; POINTS], radius).expect("a round island can be seen whole from its middle")
    }

    /// The island whose twelve points are each `out[i]` out (as shares of
    /// the most) along [`WAYS`], as big as the disc `area_radius` out,
    /// breaking evenly all round ([`size_in`]); none if it cannot be seen
    /// whole from its middle.
    pub fn of(out: &[f32; POINTS], area_radius: f32) -> Option<Self> {
        let (fan, whole) = Self::whole(out, area_radius)?;
        let later: Vec<Outline> = (FIRST_TURN + 1..=LAST_TURN)
            .map(|turn| {
                let size = size_in(turn);
                Outline::new(whole.rim.iter().map(|&at| at * size).collect(), size)
            })
            .collect();
        let mut ices = vec![whole];
        ices.extend(later);
        Some(Self { fan, ices })
    }

    /// The whole island whose twelve points are each `out[i]` out, as big as
    /// the disc `area_radius` out, and the ways its outline's points lie
    /// along; none if it cannot be seen whole from its middle.
    fn whole(out: &[f32; POINTS], area_radius: f32) -> Option<(Fan, Outline)> {
        let points: [(f32, f32); POINTS] = std::array::from_fn(|i| (out[i] * WAYS[i].0, out[i] * WAYS[i].1));
        let mut rim: Vec<(f32, f32)> = Vec::with_capacity(RIM);
        for i in 0..POINTS {
            let four = [points[(i + POINTS - 1) % POINTS], points[i], points[(i + 1) % POINTS], points[(i + 2) % POINTS]];
            for step in 0..STEPS {
                let pull = pulls(step);
                let x = (pull[0] * four[0].0 + pull[1] * four[1].0 + pull[2] * four[2].0 + pull[3] * four[3].0) / WHOLE;
                let z = (pull[0] * four[0].1 + pull[1] * four[1].1 + pull[2] * four[2].1 + pull[3] * four[3].1) / WHOLE;
                rim.push((x, z));
            }
        }
        // As big as the disc: its area, twice over, round the outline.
        let mut twice = 0.0f32;
        for i in 0..RIM {
            let (a, b) = (rim[i], rim[(i + 1) % RIM]);
            twice += a.0 * b.1 - b.0 * a.1;
        }
        if twice.is_nan() || twice <= 0.0 || !area_radius.is_finite() || area_radius <= 0.0 {
            return None;
        }
        let scale = (2.0 * PI * area_radius * area_radius / twice).sqrt();
        let mut rim: Vec<Vec2> = rim.into_iter().map(|(x, z)| Vec2::new(x * scale, z * scale)).collect();
        // From the point whose way has the least turn, so that the ways rise
        // all round.
        let turn = |at: Vec2| turn_of(at.x, at.y);
        let least = (0..RIM).min_by(|&a, &b| turn(rim[a]).total_cmp(&turn(rim[b])))?;
        rim.rotate_left(least);
        let turns: Vec<f32> = rim.iter().map(|&at| turn(at)).collect();
        // Seen whole from the middle: each point a little further round than
        // the one before it, all the way round and back to the first.
        for i in 0..RIM {
            let (a, b) = (rim[i], rim[(i + 1) % RIM]);
            let turning = a.x * b.y - a.y * b.x;
            let next_on = i + 1 == RIM || (turns[i + 1].is_finite() && turns[i + 1] > turns[i]);
            if turning.is_nan() || turning <= 0.0 || !turns[i].is_finite() || !next_on {
                return None;
            }
        }
        let first = (0..BUCKETS)
            .map(|bucket| {
                let from = bucket as f32 / QUARTER_BUCKETS;
                turns.iter().rposition(|&turn| turn <= from).unwrap_or(0) as u16
            })
            .collect();
        Some((Fan { turns, first }, Outline::new(rim, 1.0)))
    }

    /// The ice of every turn of an island whose first turn's is `whole`,
    /// each break thrown by `dice`: how much of its size the ice keeps
    /// (Hajun, 2026-12-05: "sometimes it shrinks a bunch, sometimes it
    /// shrinks normal"), between the gentlest ([`gentlest`], which takes
    /// [`LEAST_TAKEN`] of the ice: since 2026-12-12 no break takes less) and
    /// [`HARSHEST`], the harsh ones the fewer (two throws multiplied), the
    /// first break between the gentlest and [`FIRST_KEEPS`], each after it
    /// drawn a little toward what the ice was until then ([`PULL`]) and the
    /// whole never further from that than [`BAND`]; and where it goes
    /// ([`broken`]).
    fn broken_as_thrown(fan: &Fan, whole: Outline, dice: &mut Dice) -> Vec<Outline> {
        let all = twice(&whole.rim);
        let gentlest = gentlest();
        let mut ices = vec![whole];
        // What the ice's size was in each turn until 2026-12-06, multiplied
        // out a turn at a time as `size_in` does.
        let mut even = 1.0f32;
        for turn in FIRST_TURN..LAST_TURN {
            let before = &ices[ices.len() - 1];
            // How much bigger the ice is than it was in this turn until
            // then, as a share of that (smaller: less than nothing).
            let off = before.across / even - 1.0;
            even *= KEEPS;
            // How much this break takes beyond the gentlest, of the most it
            // may: a little most often, all of it seldom.
            let harsh = dice.roll() * dice.roll();
            let first = turn == FIRST_TURN;
            let (keep, most) = if as_before() {
                let thrown = 0.95 - (0.95 - HARSHEST) * harsh;
                (if first { thrown.max(FIRST_KEEPS) } else { thrown * (1.0 - 0.25 * off) }, 0.97)
            } else if first {
                (gentlest - (gentlest - FIRST_KEEPS) * harsh, gentlest)
            } else {
                (gentlest - (gentlest - HARSHEST) * (harsh * (1.0 + PULL * off).max(0.0)).min(1.0), gentlest)
            };
            let across = (before.across * keep).clamp(BAND.0 * even, BAND.1 * even).min(before.across * most);
            let rim = broken(fan, &before.rim, dice, across / before.across, first);
            let across = (twice(&rim) / all).sqrt();
            ices.push(Outline::new(rim, across));
        }
        ices
    }

    /// The ice of `turn`, counted from 1 (before the first, the first's:
    /// the whole island); none once it is gone, after [`LAST_TURN`].
    fn ice(&self, turn: u16) -> Option<&Outline> {
        self.ices.get(usize::from(turn.max(FIRST_TURN) - FIRST_TURN))
    }

    /// Its outline whole, as it is in the first turn and before the game:
    /// [`RIM`] points, anticlockwise as x turns toward z.
    pub fn rim(&self) -> &[Vec2] {
        &self.ices[0].rim
    }

    /// Its outline in `turn`: as many points, each on the way from the
    /// middle its point of the whole outline is on, no further out than in
    /// the turn before. None once the ice is gone.
    pub fn rim_in(&self, turn: u16) -> &[Vec2] {
        self.ice(turn).map_or(&[], |ice| &ice.rim)
    }

    /// How far from the middle its outline reaches at the furthest, whole,
    /// in metres; and in `turn`.
    pub fn furthest(&self) -> f32 {
        self.ices[0].furthest
    }

    pub fn furthest_in(&self, turn: u16) -> f32 {
        self.ice(turn).map_or(0.0, |ice| ice.furthest)
    }

    /// How big the ice is in `turn`, as a share of the whole island: how
    /// far across (the root of its share of the island's ice), 1 in the
    /// first turn, and nothing once it is gone. What [`size_in`] was while
    /// every island broke evenly.
    pub fn across(&self, turn: u16) -> f32 {
        self.ice(turn).map_or(0.0, |ice| ice.across)
    }

    /// The middle of the ice in `turn`, as anyone on it would take it: its
    /// deepest spot, the furthest in from every edge (where the ice it was
    /// thrown round is, the island may reach no more than a few metres
    /// out from on one side). Once the ice is gone, where the last of it
    /// was.
    pub fn middle(&self, turn: u16) -> Vec2 {
        self.ice(turn.min(LAST_TURN)).map_or(Vec2::ZERO, |ice| ice.heart(&self.fan).0)
    }

    /// How far in from every edge the deepest spot of the ice is in `turn`,
    /// in metres.
    pub fn deepest(&self, turn: u16) -> f32 {
        self.ice(turn).map_or(0.0, |ice| ice.heart(&self.fan).1)
    }

    /// Whether `at` (across the ground: x, z) stands on the ice of `turn`:
    /// its middle no further past the edge than [`ON_THE_LINE`]. Nothing
    /// stands on ice that is gone. By `+ - * /` alone, and the very asking
    /// the slide makes at every step ([`super::Slide`]), so that every
    /// machine says the same of the same numbers.
    pub fn holds(&self, at: Vec2, turn: u16) -> bool {
        self.ice(turn).is_some_and(|ice| ice.holds(&self.fan, at.x, at.y, ON_THE_LINE))
    }

    /// How far in from the edge of the ice of `turn` `at` is, in metres:
    /// less than nothing past it; on ice that is gone, as far as it is from
    /// the middle, less than nothing.
    pub fn depth(&self, at: Vec2, turn: u16) -> f32 {
        match self.ice(turn) {
            Some(ice) => ice.depth(&self.fan, at),
            None => -at.length(),
        }
    }

    /// The nearest spot to `at` on the ice of `turn` at least `margin` in
    /// from its edge (no further in than the ice is deep, though): `at`
    /// itself if it is; or in from the nearest point of the edge, square to
    /// it; or, where the edge turns or narrows too much for that, as near
    /// as there is on the way from there to the deepest spot of the ice.
    /// Nowhere, on ice that is gone: the middle.
    pub fn nearest_inside(&self, at: Vec2, turn: u16, margin: f32) -> Vec2 {
        match self.ice(turn) {
            Some(ice) if at.is_finite() => ice.nearest_inside(&self.fan, at, margin),
            _ => Vec2::ZERO,
        }
    }

    /// The nearest spot to `near` on the ice of `turn` at least `margin` in
    /// from its edge and at least `clear` from every one of `others`: the
    /// nearest on the ice ([`Floe::nearest_inside`]), if that is clear;
    /// otherwise the first clear one looking round it, ring after ring
    /// further out; or, nowhere being clear, that nearest on the ice.
    pub fn free_spot(&self, near: Vec2, others: &[Vec2], turn: u16, margin: f32, clear: f32) -> Vec2 {
        match self.ice(turn) {
            Some(ice) if near.is_finite() => ice.free_spot(&self.fan, near, others, margin, clear),
            _ => Vec2::ZERO,
        }
    }

    /// How far from the middle the outline is along `way` (of any length),
    /// whole, in metres; and in `turn`.
    pub fn reach_toward(&self, way: Vec2) -> f32 {
        self.ices[0].reach_toward(&self.fan, way)
    }

    pub fn reach_in(&self, turn: u16, way: Vec2) -> f32 {
        self.ice(turn).map_or(0.0, |ice| ice.reach_toward(&self.fan, way))
    }

    /// Where a slide from `at` along `way` (of length one) first takes its
    /// middle off the ice of `turn`, in metres along it, if it goes no
    /// further than `reach`: none if it stays on all the way. (A slide that
    /// would cross a bay of the sea and come back onto the ice goes in where
    /// it first leaves it.)
    pub fn leaves(&self, at: Vec2, way: Vec2, reach: f32, turn: u16) -> Option<f32> {
        match self.ice(turn) {
            Some(ice) => ice.leaves(&self.fan, at, way, reach),
            None => Some(0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every bit of an outline, as one number: two outlines that give the
    /// same are the same to the bit.
    fn bits_of(rim: &[Vec2]) -> u64 {
        rim.iter().flat_map(|at| [at.x.to_bits(), at.y.to_bits()]).fold(0xcbf2_9ce4_8422_2325, |hash, bits| {
            (hash ^ u64::from(bits)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    }

    /// Every bit of an island whole, as it is in the first turn.
    fn bits(floe: &Floe) -> u64 {
        bits_of(floe.rim())
    }

    /// Every bit of an island's ice in every turn after the first, one after
    /// another, as one number.
    fn bits_of_the_breaks(floe: &Floe) -> u64 {
        let all: Vec<Vec2> = (FIRST_TURN + 1..=LAST_TURN).flat_map(|turn| floe.rim_in(turn).to_vec()).collect();
        bits_of(&all)
    }

    /// Whether `at` is inside `rim` (a closed outline), by counting how often
    /// a line from it toward +x crosses it: an asking of its own, to check
    /// [`Floe::holds`] by.
    fn inside(rim: &[Vec2], at: Vec2) -> bool {
        let mut inside = false;
        for i in 0..rim.len() {
            let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
            if (a.y > at.y) != (b.y > at.y) && at.x < a.x + (b.x - a.x) * (at.y - a.y) / (b.y - a.y) {
                inside = !inside;
            }
        }
        inside
    }

    fn area(rim: &[Vec2]) -> f32 {
        0.5 * (0..rim.len()).map(|i| rim[i].perp_dot(rim[(i + 1) % rim.len()])).sum::<f32>()
    }

    /// Where the ice of an outline balances: the middle of its weight, to
    /// say which side of an island a break took by.
    fn balance(rim: &[Vec2]) -> Vec2 {
        let mut sum = Vec2::ZERO;
        let mut weight = 0.0;
        for i in 0..rim.len() {
            let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
            let turning = a.perp_dot(b);
            sum += (a + b) * turning;
            weight += turning;
        }
        sum / (3.0 * weight)
    }

    #[test]
    fn every_island_is_as_big_as_the_disc_and_seen_whole_from_its_middle() {
        for seed in 0..400 {
            let floe = Floe::thrown(seed);
            assert_eq!(floe.rim().len(), RIM);
            let wanted = PI * AREA_RADIUS * AREA_RADIUS;
            assert!((area(floe.rim()) - wanted).abs() < 1e-3 * wanted, "seed {seed}: {} m²", area(floe.rim()));
            for i in 0..RIM {
                let (a, b) = (floe.rim()[i], floe.rim()[(i + 1) % RIM]);
                assert!(a.perp_dot(b) > 0.0, "seed {seed}: the outline turns back at {i}");
            }
            // As far out as blobmaker's reach from their middles, for their
            // size: never a disc, never further than twice its radius.
            assert!(floe.furthest() > 1.05 * AREA_RADIUS && floe.furthest() < 2.6 * AREA_RADIUS, "seed {seed}: {}", floe.furthest());
            // The deepest spot is on the ice, and as deep as it says.
            let heart = floe.middle(1);
            assert!(floe.holds(heart, 1) && (floe.depth(heart, 1) - floe.deepest(1)).abs() < 1e-4);
            assert!(floe.deepest(1) > 1.5, "seed {seed}: the deepest is only {} in", floe.deepest(1));
            // Before the game, the whole island; and the first turn is played
            // on the whole of it.
            assert_eq!(floe.rim_in(0), floe.rim());
            assert_eq!(floe.rim_in(1), floe.rim());
            assert_eq!(floe.across(1), 1.0);
        }
    }

    #[test]
    fn no_two_tables_play_on_the_same_island_and_one_seed_is_one_island() {
        let mut seen = std::collections::HashSet::new();
        let mut broken = std::collections::HashSet::new();
        for seed in 0..300 {
            let floe = Floe::thrown(seed);
            assert!(seen.insert(bits(&floe)), "seed {seed} threw an island thrown before");
            assert!(broken.insert(bits_of_the_breaks(&floe)), "seed {seed} breaks as an island before it did");
        }
        assert_eq!(Floe::thrown(77), Floe::thrown(77));
        assert_eq!(bits_of_the_breaks(&Floe::thrown(77)), bits_of_the_breaks(&Floe::thrown(77)));
        // Shapes of every kind: some all but round, some with arms reaching
        // twice as far as their bays go in.
        let spreads: Vec<f32> = (0..300)
            .map(|seed| {
                let floe = Floe::thrown(seed);
                let near = (0..360).map(|k| floe.reach_toward(Vec2::from_angle(k as f32 * TAU / 360.0))).fold(f32::MAX, f32::min);
                floe.furthest() / near
            })
            .collect();
        assert!(spreads.iter().any(|&spread| spread < 2.0), "{spreads:?}");
        assert!(spreads.iter().filter(|&&spread| spread > 4.0).count() > 60, "{spreads:?}");
    }

    #[test]
    fn an_island_is_made_alike_to_the_bit_on_every_machine() {
        // What the island thrown from these seeds came to on the machine the
        // game was made on, as one number of all its bits: every machine
        // has to come to the same, the server and the phones alike. An
        // island that comes out otherwise has been changed: an app from
        // before would play every slide on another island than the server,
        // and `PROTOCOL_VERSION` goes up with it.
        let made: Vec<u64> = [1, 2, 0xDEAD_BEEF].map(|seed| bits(&Floe::thrown(seed))).to_vec();
        assert_eq!(made, GOLDEN_ISLANDS.to_vec(), "{made:#x?}");
        assert_eq!(bits(&Floe::round(12.0)), GOLDEN_ROUND, "{:#x}", bits(&Floe::round(12.0)));
        // And how each of them breaks, turn after turn, all twelve outlines
        // after the first as one number (since 2026-12-06, the breaks being
        // thrown): the same on every machine too, or two of them would play
        // a slide on different ice.
        let broke: Vec<u64> = [1, 2, 0xDEAD_BEEF].map(|seed| bits_of_the_breaks(&Floe::thrown(seed))).to_vec();
        assert_eq!(broke, GOLDEN_BREAKS.to_vec(), "{broke:#x?}");
        assert_eq!(bits_of_the_breaks(&Floe::round(12.0)), GOLDEN_ROUND_BREAKS, "{:#x}", bits_of_the_breaks(&Floe::round(12.0)));
    }

    /// The islands of [`an_island_is_made_alike_to_the_bit_on_every_machine`],
    /// as they came out on 2026-11-27.
    const GOLDEN_ISLANDS: [u64; 3] = [0x217c_f3ec_62f2_5722, 0xb3f7_c649_d43f_8d60, 0x8b2d_0151_fd09_b680];
    const GOLDEN_ROUND: u64 = 0xfab4_a63d_2e97_a3cd;

    /// How those islands break, as it came out on 2026-12-12, every break
    /// taking a fifth of the ice or more ([`LEAST_TAKEN`]). On 2026-12-06 it
    /// was `[0x4ee0_838b_c1b0_6240, 0xcc4a_65be_aa9c_33cb,
    /// 0x70fe_783f_0d33_e086]`, which a test run with `RT_KO_BREAKS=before`
    /// still comes to.
    const GOLDEN_BREAKS: [u64; 3] = [0x40ac_1caa_95ac_f7cc, 0x213c_3ba2_0a4c_d2be, 0x3cd5_e810_abe6_b22c];
    const GOLDEN_ROUND_BREAKS: u64 = 0x653d_cdd5_1bb6_4cb1;

    #[test]
    fn whether_a_spot_is_on_the_ice_is_what_the_outline_says_in_every_turn() {
        let mut dice = Dice::new(5);
        for seed in 0..60 {
            let floe = Floe::thrown(seed * 31 + 7);
            for turn in FIRST_TURN..=LAST_TURN {
                let rim = floe.rim_in(turn);
                let far = floe.furthest_in(turn) * 1.2;
                for _ in 0..160 {
                    let at = Vec2::new(dice.between(-far, far), dice.between(-far, far));
                    let deep = floe.depth(at, turn);
                    // Within a hair of the line either answer will do.
                    if deep.abs() < 2.0 * ON_THE_LINE {
                        continue;
                    }
                    assert_eq!(floe.holds(at, turn), inside(rim, at), "seed {seed} turn {turn} at {at}, {deep} in");
                    assert_eq!(floe.holds(at, turn), deep > 0.0);
                }
            }
            // No ice at all holds nobody; the middle is held to the last.
            assert!(!floe.holds(Vec2::ZERO, LAST_TURN + 1) && floe.rim_in(LAST_TURN + 1).is_empty());
            assert!(floe.holds(Vec2::ZERO, LAST_TURN));
            assert!(!floe.holds(Vec2::new(f32::NAN, 0.0), 1) && !floe.holds(Vec2::new(f32::INFINITY, 1.0), 1));
        }
    }

    #[test]
    fn the_ice_that_is_left_lies_within_what_was_in_one_piece_round_its_own_middle() {
        // Every island of a few thousand, in every turn (Hajun, 2026-12-05,
        // wanted the breaks thrown; what must hold of them whatever is
        // thrown).
        let mut hearts = 0;
        for seed in 0..3000u64 {
            let floe = Floe::thrown(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ seed);
            let whole = area(floe.rim());
            for turn in FIRST_TURN + 1..=LAST_TURN {
                let (was, is) = (floe.rim_in(turn - 1), floe.rim_in(turn));
                assert_eq!(is.len(), RIM);
                for i in 0..RIM {
                    // Each point on its own way from the middle it was thrown
                    // round, no further out than it was, and never at it.
                    let (old, new) = (was[i], is[i]);
                    assert!(new.length() <= old.length() * (1.0 + 1e-6) && new.length() > 1e-4, "seed {seed} turn {turn}: {old} to {new}");
                    assert!(old.perp_dot(new).abs() <= 1e-4 * old.length() * new.length().max(1e-3) && old.dot(new) > 0.0, "seed {seed} turn {turn}: off its way at {i}");
                    // One piece, seen whole from that middle: each point
                    // further round than the one before, all the way round.
                    assert!(new.perp_dot(is[(i + 1) % RIM]) > 0.0, "seed {seed} turn {turn}: the outline turns back at {i}");
                    // And a hair in from each point of it, on the ice that
                    // was.
                    assert!(floe.holds(new * 0.999, turn - 1), "seed {seed} turn {turn}: {new} not on the ice before");
                }
                // Less ice than there was, and as much as it says.
                let (before, left) = (area(was), area(is));
                assert!(left < before && left > 0.0, "seed {seed} turn {turn}: {before} to {left}");
                assert!((floe.across(turn) - (left / whole).sqrt()).abs() < 1e-3, "seed {seed} turn {turn}");
                // Never far from what it was while every break was alike.
                let even = size_in(turn);
                let across = floe.across(turn);
                assert!(across >= BAND.0 * even * 0.999 && across <= BAND.1 * even * 1.001, "seed {seed} turn {turn}: {across} for {even}");
            }
            // Its own middle is on it, in from every edge, in every turn (a
            // few hundred islands' worth: finding each is a sum of its own).
            if seed % 10 == 0 {
                for turn in FIRST_TURN..=LAST_TURN {
                    let heart = floe.middle(turn);
                    assert!(floe.holds(heart, turn) && floe.deepest(turn) > 0.0, "seed {seed} turn {turn}: {heart}");
                    assert!((floe.depth(heart, turn) - floe.deepest(turn)).abs() < 1e-4);
                    // Room for a body to stand to the last.
                    assert!(floe.deepest(turn) > 0.2 * AREA_RADIUS * floe.across(turn), "seed {seed} turn {turn}: only {} in", floe.deepest(turn));
                    hearts += 1;
                }
            }
            // And after the last turn there is none.
            assert_eq!(floe.across(LAST_TURN + 1), 0.0);
            assert!(!floe.holds(floe.middle(LAST_TURN), LAST_TURN + 1));
        }
        assert_eq!(hearts, 300 * usize::from(LAST_TURN));
    }

    #[test]
    fn every_game_s_ice_breaks_its_own_way_and_every_turn_s() {
        // How much goes at each break, and from which side, over many
        // islands (Hajun, 2026-12-05: "sometimes it shrinks a bunch,
        // sometimes it shrinks normal ... sometimes just the top region
        // shrinks, somtime right, sometime center/all equally, etc, rly
        // randomly").
        let mut keeps: Vec<f32> = Vec::new();
        // How far the break moved where the ice balances, as a share of how
        // far across the ice was, and toward which quarter.
        let mut shifts: Vec<f32> = Vec::new();
        let mut quarters = [0u32; 4];
        let mut sizes_at_six: Vec<f32> = Vec::new();
        for seed in 0..600u64 {
            let floe = Floe::thrown(seed + 9000);
            for turn in FIRST_TURN + 1..=LAST_TURN {
                let (was, is) = (floe.rim_in(turn - 1), floe.rim_in(turn));
                let keep = floe.across(turn) / floe.across(turn - 1);
                keeps.push(keep);
                // What an even break would have left, and where that
                // balances: the break's own lean is how far from there the
                // ice that is left balances.
                let even: Vec<Vec2> = was.iter().map(|&at| at * keep).collect();
                let lean = balance(is) - balance(&even);
                let across = AREA_RADIUS * floe.across(turn - 1);
                shifts.push(lean.length() / across);
                if lean.length() > 0.03 * across {
                    quarters[usize::from(lean.x >= 0.0) + 2 * usize::from(lean.y >= 0.0)] += 1;
                }
            }
            sizes_at_six.push(floe.across(6));
        }
        let count = keeps.len() as f32;
        let share = |test: &dyn Fn(f32) -> bool, of: &[f32]| of.iter().filter(|&&one| test(one)).count() as f32 / of.len() as f32;
        // A bunch, and normal: each often enough to be met in a few games,
        // neither the rule; and since 2026-12-12 never little (Hajun: "it
        // should still be above a minimum total threshold for the amount of
        // shrink"), no break keeping more than the gentlest does.
        let (normal, bunch) = (share(&|keep| keep >= 0.8, &keeps), share(&|keep| keep < 0.75, &keeps));
        assert!(normal > 0.5 && normal < 0.9, "{normal} of the breaks take normal");
        assert!(bunch > 0.06 && bunch < 0.3, "{bunch} of the breaks take a bunch");
        let most = keeps.iter().copied().fold(0.0f32, f32::max);
        assert!(keeps.iter().all(|&keep| keep > 0.45) && most <= gentlest() * 1.000_01, "{most}");
        // About what every break kept until now, one with another: the game
        // is about as long.
        let mean = keeps.iter().map(|keep| keep.ln()).sum::<f32>() / count;
        assert!((mean.exp() - KEEPS).abs() < 0.02, "{} a break, one with another", mean.exp());
        // All round evenly, and from one side: both common.
        let (evenly, one_side) = (share(&|shift| shift < 0.01, &shifts), share(&|shift| shift > 0.04, &shifts));
        assert!(evenly > 0.1 && evenly < 0.5, "{evenly} of the breaks are even all round");
        assert!(one_side > 0.2, "{one_side} of the breaks take a side");
        // From every side as often as any other, give or take.
        let leaning: u32 = quarters.iter().sum();
        for &quarter in &quarters {
            assert!(quarter as f32 > 0.17 * leaning as f32 && (quarter as f32) < 0.33 * leaning as f32, "{quarters:?}");
        }
        // And one game's sixth turn is nothing like another's.
        let (least, most) = sizes_at_six.iter().fold((f32::MAX, 0.0f32), |(least, most), &size| (least.min(size), most.max(size)));
        assert!(most > 1.5 * least, "{least} to {most}");
    }

    #[test]
    fn every_break_takes_at_least_a_fifth_of_the_ice() {
        // Hajun, 2026-12-12: "sometime the total shrink amount after a round
        // is soo little. i think even tho its random like which side or shape
        // it shrinks from like it is now, it should still be above a minimum
        // total threshold for the amount of shrink": every break of every
        // island, the first too, whatever its shape and side, takes a fifth
        // of the ice there was, or more.
        let mut taken = Vec::new();
        for seed in 0..2000u64 {
            let floe = Floe::thrown(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5EED);
            for turn in FIRST_TURN + 1..=LAST_TURN {
                let (was, is) = (area(floe.rim_in(turn - 1)), area(floe.rim_in(turn)));
                let took = 1.0 - is / was;
                assert!(took >= LEAST_TAKEN - 1e-4, "seed {seed} turn {turn}: {took} of the ice taken");
                taken.push(took);
            }
        }
        // A round island too, which breaks as every island did until
        // 2026-12-06.
        assert!(1.0 - KEEPS * KEEPS >= LEAST_TAKEN);
        // And how much more than the least is still thrown: no heap of breaks
        // held at the least, all alike, the middling break about what every
        // break took until then, and a bunch now and then.
        taken.sort_by(f32::total_cmp);
        let at = |share: f32| taken[((taken.len() - 1) as f32 * share) as usize];
        let just = taken.iter().filter(|&&took| took < LEAST_TAKEN + 1e-4).count() as f32 / taken.len() as f32;
        assert!(just < 0.01, "{just} of the breaks take the least to a hair");
        assert!(at(0.5) > 0.24 && at(0.5) < 0.32, "the middling break takes {}", at(0.5));
        assert!(at(0.95) > 0.4, "the harshest twentieth take {} or more", at(0.95));
    }

    #[test]
    fn the_first_break_is_mild() {
        // Everyone begins where they stood, with no move made yet: the first
        // break leaves most of the island, and never takes a bite to its
        // middle.
        let mut deep = Vec::new();
        for seed in 0..1500u64 {
            let floe = Floe::thrown(seed + 40_000);
            assert!(floe.across(2) >= FIRST_KEEPS * 0.999, "seed {seed}: {}", floe.across(2));
            let (was, is) = (floe.rim_in(1), floe.rim_in(2));
            // No point of the edge brought in further than the deepest a first
            // bite goes and the least a first break keeps, together.
            let least = (1.0 - FIRST_DEEP).min(FIRST_CUT_LEAVES) * FIRST_KEEPS;
            for i in 0..RIM {
                let kept = is[i].length() / was[i].length();
                assert!(kept >= least * 0.98, "seed {seed}: point {i} kept {kept} of its way out");
            }
            if seed % 5 == 0 {
                deep.push(floe.deepest(2) / floe.deepest(1));
            }
        }
        // The deepest spot of what is left is most of as deep as the whole
        // island's was: nobody finds the heart of the island gone.
        deep.sort_by(f32::total_cmp);
        assert!(deep[0] > 0.5 && deep[deep.len() / 2] > 0.8, "least {} and middling {}", deep[0], deep[deep.len() / 2]);
    }

    /// Run by hand to look at islands and their breaks: every turn's
    /// outline of so many islands (`RT_GAMES`, from the seed `RT_FROM`),
    /// written out a line each for a script to draw
    /// (`cargo test -p roundtown_net the_breaks_written_out -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn the_breaks_written_out() {
        let count: u64 = std::env::var("RT_GAMES").ok().and_then(|count| count.parse().ok()).unwrap_or(12);
        let from: u64 = std::env::var("RT_FROM").ok().and_then(|from| from.parse().ok()).unwrap_or(0);
        for seed in from..from + count {
            let floe = Floe::thrown(seed);
            for turn in FIRST_TURN..=LAST_TURN {
                let points: Vec<String> = floe.rim_in(turn).iter().map(|at| format!("{:.3},{:.3}", at.x, at.y)).collect();
                let heart = floe.middle(turn);
                println!("RIM {seed} {turn} {:.4} {:.3},{:.3} {}", floe.across(turn), heart.x, heart.y, points.join(" "));
            }
        }
    }

    /// Run by hand to see how the breaks come out over many islands:
    /// `cargo test -p roundtown_net how_the_ice_breaks -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn how_the_ice_breaks() {
        let games = 2000u64;
        let mut across = vec![Vec::new(); usize::from(LAST_TURN) + 1];
        let mut deepest = vec![Vec::new(); usize::from(LAST_TURN) + 1];
        let mut keeps = Vec::new();
        let mut first_kept = Vec::new();
        let mut first_deep = Vec::new();
        // Of the four spots everyone arrives on, how many are on ice that
        // goes at the end of the first turn: as the breaks are thrown, and
        // as they were while every break was even.
        let (mut going, mut going_even, mut spots) = (0u32, 0u32, 0u32);
        for seed in 0..games {
            let floe = Floe::thrown(seed + 70_000);
            for turn in FIRST_TURN..=LAST_TURN {
                across[usize::from(turn)].push(floe.across(turn) / size_in(turn));
                if seed % 8 == 0 {
                    deepest[usize::from(turn)].push(floe.deepest(turn) / (AREA_RADIUS * floe.across(turn)));
                }
                if turn > FIRST_TURN {
                    keeps.push(floe.across(turn) / floe.across(turn - 1));
                }
            }
            first_kept.push(floe.across(FIRST_TURN + 1));
            if seed % 8 == 0 {
                first_deep.push(floe.deepest(2) / floe.deepest(1));
                for seat in 0..4 {
                    let at = super::super::waiting_spot(seat, &floe).0;
                    let at = Vec2::new(at.x, at.z);
                    spots += 1;
                    going += u32::from(!floe.holds(at, 2));
                    let inv = 1.0 / KEEPS;
                    going_even += u32::from(!floe.holds(at * inv, 1));
                }
            }
        }
        let at = |sorted: &[f32], share: f32| sorted[((sorted.len() - 1) as f32 * share) as usize];
        keeps.sort_by(f32::total_cmp);
        println!(
            "keeps a break: least {:.3}, 3% {:.3}, 10% {:.3}, half {:.3}, 90% {:.3}, most {:.3}; one with another {:.4}",
            keeps[0],
            at(&keeps, 0.03),
            at(&keeps, 0.1),
            at(&keeps, 0.5),
            at(&keeps, 0.9),
            keeps[keeps.len() - 1],
            (keeps.iter().map(|keep| keep.ln()).sum::<f32>() / keeps.len() as f32).exp()
        );
        // And how much of the ice it takes (since 2026-12-12, never less than
        // `LEAST_TAKEN`), all breaks and the first alone.
        let taken = |keeps: &mut dyn Iterator<Item = f32>| {
            let mut taken: Vec<f32> = keeps.map(|keep| 1.0 - keep * keep).collect();
            taken.sort_by(f32::total_cmp);
            taken
        };
        let all = taken(&mut keeps.iter().copied());
        let bunch = all.iter().filter(|&&took| took > 1.0 - 0.75 * 0.75).count() as f32 / all.len() as f32;
        println!(
            "takes of the ice: least {:.3}, 10% {:.3}, half {:.3}, 90% {:.3}, most {:.3}; a bunch (over {:.2}) {:.1}% of the breaks",
            all[0],
            at(&all, 0.1),
            at(&all, 0.5),
            at(&all, 0.9),
            all[all.len() - 1],
            1.0 - 0.75 * 0.75,
            100.0 * bunch
        );
        let first = taken(&mut first_kept.iter().copied());
        println!("the first break takes: least {:.3}, half {:.3}, most {:.3}", first[0], at(&first, 0.5), first[first.len() - 1]);
        println!("turn  even  across/even: least 10% half 90% most | deepest as a share of the disc's as big: least half");
        for turn in FIRST_TURN..=LAST_TURN {
            let sizes = &mut across[usize::from(turn)];
            sizes.sort_by(f32::total_cmp);
            let deeps = &mut deepest[usize::from(turn)];
            deeps.sort_by(f32::total_cmp);
            println!(
                "{turn:>4} {:>5.3}  {:.2} {:.2} {:.2} {:.2} {:.2} | {:.2} {:.2}",
                size_in(turn),
                sizes[0],
                at(sizes, 0.1),
                at(sizes, 0.5),
                at(sizes, 0.9),
                sizes[sizes.len() - 1],
                deeps[0],
                at(deeps, 0.5)
            );
        }
        first_deep.sort_by(f32::total_cmp);
        println!(
            "the deepest spot after the first break, of what it was: least {:.2}, 10% {:.2}, half {:.2}",
            first_deep[0],
            at(&first_deep, 0.1),
            at(&first_deep, 0.5)
        );
        println!(
            "arrival spots on ice that goes in the first turn: {:.1}% (while every break was even: {:.1}%), of {spots}",
            100.0 * going as f32 / spots as f32,
            100.0 * going_even as f32 / spots as f32
        );
    }

    #[test]
    fn someone_off_the_ice_is_stood_back_on_it_nearest_where_they_went_in() {
        for seed in 0..60 {
            let floe = Floe::thrown(seed);
            for turn in [1, 2, 5] {
                for k in 0..24 {
                    let way = Vec2::from_angle(k as f32 * TAU / 24.0);
                    // Just past the edge, and well out in the sea.
                    for past in [0.3, 4.0] {
                        let off = way * (floe.reach_in(turn, way) + past);
                        let back = floe.nearest_inside(off, turn, STOOD_BACK);
                        let deep = floe.depth(back, turn);
                        let wanted = STOOD_BACK.min(0.9 * floe.deepest(turn));
                        assert!(deep >= wanted * 0.97, "seed {seed} turn {turn}: {back} is {deep} in");
                        // Near where they went in: no further than half the
                        // island, and as near as the edge is, give or take a
                        // turn of it.
                        let edge = -floe.depth(off, turn);
                        assert!(back.distance(off) <= edge + 3.0 * STOOD_BACK + 0.5 * floe.furthest_in(turn), "seed {seed} turn {turn}: {off} to {back}");
                    }
                }
                // Someone on the ice stays where they are.
                let on = floe.middle(turn);
                assert_eq!(floe.nearest_inside(on, turn, 0.0), on);
            }
            assert_eq!(floe.reach_in(1, Vec2::X), floe.reach_toward(Vec2::X));
        }
    }

    #[test]
    fn a_free_spot_is_on_the_ice_and_clear_of_everyone() {
        for seed in 0..40 {
            let floe = Floe::thrown(seed);
            let heart = floe.middle(1);
            let others = [heart, heart + Vec2::X * 0.7, heart - Vec2::Y * 0.9];
            let spot = floe.free_spot(heart, &others, 1, STOOD_BACK, 2.0 * BODY);
            assert!(floe.depth(spot, 1) >= STOOD_BACK * 0.97, "seed {seed}");
            assert!(others.iter().all(|other| other.distance(spot) >= 2.0 * BODY - 1e-4), "seed {seed}: {spot}");
            assert!(spot.distance(heart) < 3.0, "seed {seed}: {spot} is far from {heart}");
        }
    }

    #[test]
    fn a_slide_leaves_the_ice_where_its_middle_first_crosses_the_edge() {
        let round = Floe::round(12.0);
        let at = Vec2::new(7.0, 0.0);
        assert_eq!(round.leaves(at, Vec2::X, 4.0, 1), None);
        assert!((round.leaves(at, Vec2::X, 8.0, 1).unwrap() - 5.0).abs() < 0.05);
        assert!((round.leaves(at, -Vec2::X, 22.0, 1).unwrap() - 19.0).abs() < 0.05);
        // Less ice, less far: in the fifth turn of a round island, about half
        // of it.
        let out = 12.0 * size_in(5);
        assert!((round.leaves(Vec2::ZERO, Vec2::Y, 22.0, 5).unwrap() - out).abs() < 0.05);
        // And none: off it at once.
        assert_eq!(round.leaves(Vec2::ZERO, Vec2::Y, 22.0, LAST_TURN + 1), Some(0.0));
        // On any island, in any turn, where it leaves is where the slide's
        // own steps would find its middle off.
        for seed in 0..30 {
            let floe = Floe::thrown(seed);
            for turn in [1, 3, 8] {
                let from = floe.middle(turn);
                for k in 0..16 {
                    let way = Vec2::from_angle(k as f32 * TAU / 16.0 + 0.1);
                    if let Some(left) = floe.leaves(from, way, 40.0, turn) {
                        assert!(floe.holds(from + way * (left - 0.02), turn), "seed {seed} turn {turn}");
                        assert!(!floe.holds(from + way * (left + 0.02), turn), "seed {seed} turn {turn}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_round_island_is_the_disc_and_breaks_evenly() {
        let round = Floe::round(12.0);
        for k in 0..360 {
            let way = Vec2::from_angle(k as f32 * TAU / 360.0);
            let reach = round.reach_toward(way);
            assert!((reach - 12.0).abs() < 0.02, "{way}: {reach}");
            assert!(round.holds(way * 11.97, 1) && !round.holds(way * 12.03, 1), "{way}");
        }
        assert!(round.middle(1).length() < 0.05 && (round.deepest(1) - 12.0).abs() < 0.05);
        // As every island broke until 2026-12-06: the whole outline made
        // smaller toward the middle, `KEEPS` of its size a turn.
        for turn in FIRST_TURN..=LAST_TURN {
            let size = size_in(turn);
            assert_eq!(round.across(turn), size);
            let scaled: Vec<Vec2> = round.rim().iter().map(|&at| at * size).collect();
            assert_eq!(round.rim_in(turn), &scaled[..]);
            assert!(round.middle(turn).length() < 0.05 && (round.deepest(turn) - 12.0 * size).abs() < 0.05);
            let way = Vec2::from_angle(0.3 + f32::from(turn));
            assert!(round.holds(way * (12.0 * size - 0.03), turn) && !round.holds(way * (12.0 * size + 0.03), turn));
        }
        assert_eq!(round.across(LAST_TURN + 1), 0.0);
    }
}
