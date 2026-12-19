//! Bridge Wars' map as the computer's players know it (since 2026-11-12;
//! Hajun: "the other bots dont do anything other than stay in their base. i
//! need the bots to be intelligent enough ... maybe treat islands as graph
//! nodes and every bridge as an edge and bots pathfind over the graph and
//! when no path exist, they buy meters for the straight line distance and
//! bridge it").
//!
//! The server has no map, and until now kept each of its bots to the disc
//! of its island. This is the map it was missing, and the same one for a
//! game played offline:
//!
//! * [`Grid`]: where a body can stand and walk on Hajun's `pvptownmap.glb`,
//!   half a metre to a square, baked out of the map by the game's own
//!   collision (`nav_bake`, a test in the game, which writes `arena.nav`
//!   and fails when the map has changed since) and built into both
//!   binaries. Each square has its floor's height, whether a body fits
//!   there and can walk to it ([`Grid::clear`]), and which piece of land it
//!   is ([`Region`]): one of the four teams' islands, one of the four
//!   sapphire islands, or the middle of the map. The map is a star: every
//!   island reaches every other through the middle, and through nothing
//!   else until someone builds it.
//! * [`Nav`]: that, with every bridge laid over it as its rungs come
//!   ([`Nav::hear`]): the squares along a plank's middle are walkable, so
//!   one search finds a way over land and planks alike ([`Nav::path`]), and
//!   which pieces of land have been joined is known ([`Nav::joined`]).
//! * [`Span`]: the straight line of rungs across one of the star's eight
//!   gaps ([`Grid::span`]), which is what a bot lays when there is no way.
//!
//! Since later on 2026-12-11 Bridge Wars has two maps ([`ArenaMap`]), and
//! each its own grid, baked out of its own model (`arena.nav`, the town's;
//! `mars.nav`, Hajun's `pvptownmap2.glb`), which keeps which map it is:
//! Mars's lands are a team's island, a sapphire island, its middle under
//! the dome, and its four landings, each with an amethyst pad, which are
//! lands of their own ([`Region::Landing`]); and since Hajun's export of
//! 2026-12-12 four landings more, each with a rock on it, between the
//! middle and each smaller island ([`Region::Stone`]).
//!
//! Since later on 2026-12-14 there is a third, the volcano (`volcano.nav`,
//! Hajun's `pvptownmap3.glb`), of thirty-four lands: a team's island, the
//! smaller island beside it, the island half way from it to the ring
//! round the crater ([`Region::Landing`]), the ring itself
//! ([`Region::Middle`]), the island in the lava ([`Region::Core`]), eight
//! pillars round that ([`Region::Step`]) and three small islands in a row
//! from each smaller island in to the ring ([`Region::Chain`]). The lava
//! is no ground: it is the void there, and nearer.
//!
//! Since 2026-12-17 there is a fourth, the atoll (`atoll.nav`, Hajun's
//! `pvptownmap4.glb`), of twenty-five lands: a team's island, a smaller
//! island on each diagonal between two teams, two sandbars between each
//! team's island and those beside it ([`Region::Bar`]), an island with an
//! amethyst pad in from each smaller island ([`Region::Stone`], as Mars's
//! landings with a rock on each lie between its smaller islands and its
//! middle), the island in the middle ([`Region::Middle`], as Mars's is)
//! and a stepping stone off it toward each team, a jump across
//! ([`Region::Landing`], as the volcano's islands half way are). Its
//! islets are each a piece of the land beside it, a jump off.
//!
//! Since 2026-12-18 there is a fifth, the city (`city.nav`, Hajun's
//! `pvptownmap5.glb`), of the atoll's twenty-five lands, each a roof: a
//! team's tower, a roof with a sapphire pad on each axis between two
//! teams, a bare roof between each team's tower and those beside it
//! ([`Region::Bar`], as the atoll's sandbars), a roof with an amethyst pad
//! toward each team on the diagonal ([`Region::Landing`], as Mars's
//! landings), a bare red roof between the middle and each roof with a
//! sapphire pad ([`Region::Stone`], as Mars's landings with a rock on
//! each) and the roof in the middle ([`Region::Middle`]). A roof's floor
//! is flat to its edge (since Hajun's export of 2026-12-19; until then it
//! and the rim round it, half a metre higher, were one land, the
//! computer's players stepping up onto the rim where everyone else
//! jumped).

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::sync::{Arc, LazyLock};

use bevy::math::Vec2;

use crate::bridge_wars::{CASCADE_JOIN, cascade_after};
use crate::{ArenaMap, Layout};

/// How far across a square of the grid is, in metres.
pub const CELL: f32 = 0.5;
/// Half of how wide a plank is, in metres: a tenth as wide again as
/// Hajun's `bridge` object's measure (2.726 m across), so 3.00 m across,
/// which the game's `bridge` builds by. A quarter as wide again, 3.41 m,
/// for a few hours of 2026-11-14 (Hajun: "The bridge could also be a
/// little wider, maybe 1.25 times its current width"), and a tenth since
/// that night ("i think some time ago i increased the bridge width to
/// 1.25x of that current width. i change my mind. instead of 1.25x i want
/// 1.1x").
pub const PLANK_HALF_WIDTH: f32 = 1.363 * PLANK_WIDER;
/// How many times as wide a plank is as Hajun's `bridge` object was.
const PLANK_WIDER: f32 = 1.1;
/// How far apart a bridge's rungs are fixed, in metres: half a plank's
/// width, the boards of a dock. A plank is as much longer as it is wider,
/// so that a bridge is the shape it was, a tenth bigger: how sharply it
/// may turn from one plank to the next, and how far a slant cuts into a
/// plank, go by the one against the other (the game's `bridge`).
pub const PLANK_SPACING: f32 = PLANK_HALF_WIDTH;
/// How high a plank's top is, in metres: a hair under the islands' tops.
pub const PLANK_TOP: f32 = 0.24;
/// How far out from its middle a body reaches, across the ground, in
/// metres: the game's `PLAYER_RADIUS`.
pub const BODY: f32 = 0.45;
/// How far either side of a plank's middle line a body's middle may walk:
/// the plank's half width less the body's.
const DECK_HALF: f32 = PLANK_HALF_WIDTH - BODY;
/// The longest a plank can be, in metres, to be taken for one: a fork's
/// first plank at its widest slant is under three. A rung further than
/// this from the one before it is somebody's device gone wrong, and no
/// bot walks out along it.
const MOST_PLANK: f32 = 6.0;
/// The most rungs a chain is kept to, and the most chains: the game's own
/// limits, and room.
const MOST_RUNGS: usize = 600;
const MOST_CHAINS: usize = 400;
/// How far from where it was asked for a square to walk on is looked for,
/// in metres: someone standing at the very edge of an island, on a pad's
/// corner or against a stand is beside one.
pub const BESIDE: f32 = 2.5;
/// How far inside each shore a span's first and last rungs are, in
/// metres: over the land, where the game's `bridge` leaves a root's
/// corners as they are, hidden under it, and takes an end for landed.
const SPAN_INSET: f32 = 0.5;

/// A piece of the map's land, apart from every other until a bridge joins
/// them: a team's island, by team; one of the four smaller islands on the
/// diagonals, by its pad's number ([`Layout::sapphire_pads`]); the middle of the
/// map, a ring round the void since Hajun's map of 2026-12-11; the island
/// in that void, with the fifth amethyst pad, since then ([`Region::Core`]);
/// and standing room nobody can walk into or out of (the pond in the
/// middle of the map was, its rim being higher than a step, until that
/// map; none is left on it).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Region {
    Team(u8),
    Sapphire(u8),
    Middle,
    Pocket,
    /// The island in the very middle of the map, in the void where the
    /// pond was (Hajun, 2026-12-11: "another island in the middle that
    /// will be the 5th amysyst gen, so u need to bridge to it"): 12 m
    /// across, its amethyst pad in its middle behind four curved walls.
    /// Its middle is the middle of the map, as the ring's is: a span
    /// between the two is drawn from a side of it ([`Grid::span_on`]).
    /// 14.4 m across since Hajun's export of 23:59 on 2026-12-13, a
    /// jump from each of the four stone steps round it on the diagonals
    /// ([`Region::Step`]), which are a bridge from the path round the
    /// void, as well as a bridge of its own.
    Core,
    /// One of Mars's four landings (since later on 2026-12-11): the
    /// island with an amethyst pad 28.3 m out toward a team's island, by
    /// that team ([`Layout::amethyst_pads`]), between it and the island
    /// under the dome in the middle of the map, 7 m of void from the one
    /// and 34 from the other. The town's map has none: its four pads are
    /// on the middle of the map itself. (Since Hajun's export of
    /// 2026-12-12, 48 m of void from the team's island, and 5.3 to 6.0 m
    /// from the island under the dome, a tenth bigger.)
    Landing(u8),
    /// One of the four landings that lie between Mars's middle and each
    /// of its smaller islands, by the smaller island's number
    /// ([`Layout::stones`], [`Layout::sapphire_pads`]): each about 20 m
    /// across with a rock 4 m high on its middle, 2.5 to 3.4 m of void
    /// from the island under the dome, 4.3 to 4.9 from the landings
    /// either side of it, and 25 from its smaller island (Hajun's export
    /// of 2026-12-12). A body can jump to it from the middle; the
    /// computer's players lay a few planks, as they do between any two
    /// lands.
    Stone(u8),
    /// One of the four stone steps round the island in the void on the
    /// town's map (Hajun's export of 23:59 on 2026-12-13, raised to the
    /// island's and the path's height, 0.25 m, in his export of 00:19:
    /// `Circle.020`), one on each diagonal, by the number of
    /// the smaller island out along it ([`Layout::steps`]): 34.7 m2 each,
    /// 9.3 to 14.25 m out, 2.05 m of void from the island in the void (a
    /// jump: [`Nav::hops`]), 7.5 from the step beside it, and some 13.7
    /// from the nearest corner of the path round the void (a bridge).
    /// Its middle is kept where a grid keeps a stone's ([`Region::slot`]):
    /// no map has both. Mine, the name.
    ///
    /// And the volcano's eight pillars in its lava (since later on
    /// 2026-12-14, [`Layout::steps`]): the first four, in line with the
    /// smaller islands, a jump from the ring round the crater and a jump
    /// from the island in the lava ([`Nav::hops`]), so that the island
    /// is reached with nothing built; the next four, numbered from four,
    /// a short jump from the ring and further from the island than the
    /// computer's players jump.
    Step(u8),
    /// One of the volcano's twelve small islands, three in a row from
    /// each smaller island in to the ring round the crater (since later
    /// on 2026-12-14, [`Layout::chains`]): numbered three to a smaller
    /// island, by its number, and from it inward. Each some 10 m of void
    /// from the next: a bridge of a few metres, four of them from the
    /// smaller island to the ring. Mine, the name.
    Chain(u8),
    /// One of the atoll's eight sandbars (since 2026-12-17,
    /// [`Layout::bars`]), between a team's island and a smaller island
    /// beside it, by the team and then the side ([`Layout::bar_between`]):
    /// 30 m long, 10.4 to 11.8 m of void from the one and 9.8 to 11.5 from
    /// the other. The islets about it, each a jump off, are pieces of it.
    /// Its middle is kept where a grid keeps a small island of the
    /// volcano's rows ([`Region::slot`]): no map has both. Mine, the name.
    Bar(u8),
}

impl Region {
    /// Every piece of land a body can walk about on, on the town's map:
    /// since Hajun's last export of 2026-12-13, its four stone steps round
    /// the island in the void besides.
    pub const LANDS: [Region; 14] = [
        Region::Team(0),
        Region::Team(1),
        Region::Team(2),
        Region::Team(3),
        Region::Sapphire(0),
        Region::Sapphire(1),
        Region::Sapphire(2),
        Region::Sapphire(3),
        Region::Middle,
        Region::Core,
        Region::Step(0),
        Region::Step(1),
        Region::Step(2),
        Region::Step(3),
    ];

    /// Every piece of land a body can walk about on, on Mars: the island
    /// in its middle is [`Region::Middle`], under the dome as it is, and
    /// it has no [`Region::Core`].
    pub const MARS_LANDS: [Region; 17] = [
        Region::Team(0),
        Region::Team(1),
        Region::Team(2),
        Region::Team(3),
        Region::Sapphire(0),
        Region::Sapphire(1),
        Region::Sapphire(2),
        Region::Sapphire(3),
        Region::Middle,
        Region::Landing(0),
        Region::Landing(1),
        Region::Landing(2),
        Region::Landing(3),
        Region::Stone(0),
        Region::Stone(1),
        Region::Stone(2),
        Region::Stone(3),
    ];

    /// Every piece of land a body can walk about on, on the volcano: its
    /// ring round the crater is [`Region::Middle`], the island in its lava
    /// [`Region::Core`], the island half way out to each team's a
    /// [`Region::Landing`].
    pub const VOLCANO_LANDS: [Region; 34] = [
        Region::Team(0),
        Region::Team(1),
        Region::Team(2),
        Region::Team(3),
        Region::Sapphire(0),
        Region::Sapphire(1),
        Region::Sapphire(2),
        Region::Sapphire(3),
        Region::Middle,
        Region::Core,
        Region::Landing(0),
        Region::Landing(1),
        Region::Landing(2),
        Region::Landing(3),
        Region::Step(0),
        Region::Step(1),
        Region::Step(2),
        Region::Step(3),
        Region::Step(4),
        Region::Step(5),
        Region::Step(6),
        Region::Step(7),
        Region::Chain(0),
        Region::Chain(1),
        Region::Chain(2),
        Region::Chain(3),
        Region::Chain(4),
        Region::Chain(5),
        Region::Chain(6),
        Region::Chain(7),
        Region::Chain(8),
        Region::Chain(9),
        Region::Chain(10),
        Region::Chain(11),
    ];

    /// Every piece of land a body can walk about on, on the atoll: its
    /// island in the middle is [`Region::Middle`], as Mars's is, with no
    /// [`Region::Core`]; the stepping stone off it toward each team a
    /// [`Region::Landing`], as the volcano's islands half way are; the
    /// island with an amethyst pad in from each smaller island a
    /// [`Region::Stone`], as Mars's landings with a rock on each are; and
    /// its sandbars [`Region::Bar`]s.
    pub const ATOLL_LANDS: [Region; 25] = [
        Region::Team(0),
        Region::Team(1),
        Region::Team(2),
        Region::Team(3),
        Region::Sapphire(0),
        Region::Sapphire(1),
        Region::Sapphire(2),
        Region::Sapphire(3),
        Region::Middle,
        Region::Landing(0),
        Region::Landing(1),
        Region::Landing(2),
        Region::Landing(3),
        Region::Stone(0),
        Region::Stone(1),
        Region::Stone(2),
        Region::Stone(3),
        Region::Bar(0),
        Region::Bar(1),
        Region::Bar(2),
        Region::Bar(3),
        Region::Bar(4),
        Region::Bar(5),
        Region::Bar(6),
        Region::Bar(7),
    ];

    /// Every piece of land on `map`. (The city's, since 2026-12-18, are
    /// the atoll's: a roof with an amethyst pad toward each team is a
    /// [`Region::Landing`], as Mars's landings are, a bare red roof in
    /// from each roof with a sapphire pad a [`Region::Stone`], and a bare
    /// roof between a team's tower and a roof with a sapphire pad a
    /// [`Region::Bar`].)
    pub fn lands(map: ArenaMap) -> &'static [Region] {
        match map {
            ArenaMap::Town => &Self::LANDS,
            ArenaMap::Mars => &Self::MARS_LANDS,
            ArenaMap::Volcano => &Self::VOLCANO_LANDS,
            ArenaMap::Atoll | ArenaMap::City => &Self::ATOLL_LANDS,
        }
    }

    /// The number a square of the grid keeps it as: under 16 in the upper
    /// half of its flags, and [`Region::Stone`]'s from 16 on, which spill
    /// into the two bits of the lower half that nothing else uses
    /// ([`Grid::set`], [`region_of`]; since 2026-12-12, every number under
    /// 16 being taken); and [`Region::Step`]'s from 20 (since 2026-12-13),
    /// eight of them since later on 2026-12-14, [`Region::Chain`]'s
    /// from 28, and since 2026-12-17 [`Region::Bar`]'s from 40.
    pub fn code(self) -> u8 {
        match self {
            Region::Team(team) => 1 + team % 4,
            Region::Sapphire(island) => 5 + island % 4,
            Region::Middle => 9,
            Region::Core => 10,
            Region::Landing(island) => 11 + island % 4,
            Region::Pocket => 15,
            Region::Stone(island) => 16 + island % 4,
            Region::Step(island) => 20 + island % 8,
            Region::Chain(island) => 28 + island % 12,
            Region::Bar(bar) => 40 + bar % 8,
        }
    }

    /// Which of the lands a grid keeps the middle of it is, if it is one
    /// ([`LANDS`]): the town's steps ([`Region::Step`]) where Mars's
    /// stones are, no map having both (since 2026-12-14; so that no grid
    /// needs room for more, and Mars's is as it was baked); the
    /// volcano's four further steps and its twelve small islands after
    /// them (since later on 2026-12-14); and the atoll's sandbars where
    /// the volcano's small islands are (since 2026-12-17), no map having
    /// both.
    fn slot(self) -> Option<usize> {
        match self {
            Region::Team(team) => Some(usize::from(team) % 4),
            Region::Sapphire(island) => Some(4 + usize::from(island) % 4),
            Region::Middle => Some(8),
            Region::Core => Some(9),
            Region::Landing(island) => Some(10 + usize::from(island) % 4),
            Region::Step(island) if island % 8 >= 4 => Some(14 + usize::from(island) % 8),
            Region::Stone(island) | Region::Step(island) => Some(14 + usize::from(island) % 4),
            Region::Chain(island) => Some(22 + usize::from(island) % 12),
            Region::Bar(bar) => Some(22 + usize::from(bar) % 8),
            Region::Pocket => None,
        }
    }

    fn of(code: u8) -> Option<Region> {
        match code {
            1..=4 => Some(Region::Team(code - 1)),
            5..=8 => Some(Region::Sapphire(code - 5)),
            9 => Some(Region::Middle),
            10 => Some(Region::Core),
            11..=14 => Some(Region::Landing(code - 11)),
            15 => Some(Region::Pocket),
            16..=19 => Some(Region::Stone(code - 16)),
            20..=27 => Some(Region::Step(code - 20)),
            28..=39 => Some(Region::Chain(code - 28)),
            40..=47 => Some(Region::Bar(code - 40)),
            _ => None,
        }
    }

    /// Its middle, across the ground, on the map `layout` is.
    pub fn centre(self, layout: &Layout) -> Vec2 {
        match self {
            Region::Team(team) => layout.islands[usize::from(team) % 4],
            Region::Sapphire(island) => layout.sapphire_pads[usize::from(island) % 4],
            Region::Landing(island) => {
                let island = usize::from(island) % 4;
                layout.landing(island).unwrap_or(layout.amethyst_pads[island])
            }
            Region::Stone(island) => layout.stones.get(usize::from(island) % 4).copied().unwrap_or(Vec2::ZERO),
            Region::Step(island) => layout.steps.get(usize::from(island) % 8).copied().unwrap_or(Vec2::ZERO),
            Region::Chain(island) => layout.chains.get(usize::from(island) % 12).copied().unwrap_or(Vec2::ZERO),
            Region::Bar(bar) => layout.bars.get(usize::from(bar) % 8).copied().unwrap_or(Vec2::ZERO),
            Region::Middle | Region::Pocket | Region::Core => Vec2::ZERO,
        }
    }
}

/// Which land a square whose flags are `flags` is part of, if any: its
/// region's number in the upper half ([`Region::code`]), and from 16 on
/// in bits 2 and 3 as well, which a grid baked before 2026-12-12 has
/// nothing in.
fn region_of(flags: u8) -> Option<Region> {
    Region::of((flags >> 4) | (((flags >> 2) & 0b11) << 4))
}

/// How many lands a grid keeps the middles of: the town's ten, Mars's
/// four landings besides (since later on 2026-12-11), and its four with a
/// rock on each (since 2026-12-12), whichever a map has
/// ([`Region::lands`]); fourteen until then, ten until later on
/// 2026-12-11, and nine until Hajun's map of 2026-12-11, which is how
/// many the grids baked before keep ([`Grid::decode`]).
pub const LANDS: usize = 34;
/// How many a grid baked from 2026-12-12, with Mars's stones, keeps: so
/// until later on 2026-12-14, when the volcano's thirty-four came.
const LANDS_EIGHTEEN: usize = 18;
/// How many a grid baked later on 2026-12-11, with Mars, keeps.
const LANDS_FOURTEEN: usize = 14;
/// How many lands a grid baked before 2026-12-11 keeps the middles of.
const LANDS_BEFORE: usize = 9;
/// How many a grid baked on 2026-12-11 before Mars keeps.
const LANDS_TEN: usize = 10;

/// No floor: a square over the void.
const NO_FLOOR: u8 = 255;
/// A floor's height is kept in whole centimetres over this: no floor
/// lower is kept at all (`nav_bake`, since 2026-12-19; until then one was
/// kept at this height, which none was but the city's for a day: the top
/// of its middle building, two metres under its roof where its corners
/// are cut, kept as a floor three quarters of a metre under the roof, onto
/// which the computer's players stepped out to lay a bridge, and went
/// over).
pub const FLOOR_BASE: f32 = -0.5;
/// A body fits on the square and can walk to it.
const CLEAR: u8 = 1;
/// The square has a floor: it holds a body knocked onto it.
const GROUND: u8 = 2;
/// What a baked grid begins with: one with which map it is and the
/// middles of all thirty-four lands ([`LANDS`]), as every grid is baked
/// since later on 2026-12-14; one with eighteen, as they were from
/// 2026-12-12 ([`MAGIC_EIGHTEEN`]); one with fourteen, as they were baked from later on
/// 2026-12-11 ([`MAGIC_FOURTEEN`]); one baked earlier that day, with the
/// town's ten;
/// and one baked before that, with nine, which Bridge Race's and the
/// town's still are, and are read as they are, the lands they do not keep
/// the town's map's own ([`Region::centre`]), as a grid baked now has it
/// unless it is told otherwise. The two older are the town's map's.
const MAGIC: &[u8; 8] = b"RTNAV5\0\0";
const MAGIC_EIGHTEEN: &[u8; 8] = b"RTNAV4\0\0";
const MAGIC_FOURTEEN: &[u8; 8] = b"RTNAV3\0\0";
const MAGIC_TEN: &[u8; 8] = b"RTNAV2\0\0";
const MAGIC_BEFORE: &[u8; 8] = b"RTNAV1\0\0";

/// Where a body can stand and walk on the map, in squares [`CELL`] across:
/// the map as it is with nothing built on it.
#[derive(Clone, PartialEq, Debug)]
pub struct Grid {
    width: usize,
    height: usize,
    /// The corner of the grid with the lowest x and z.
    corner: Vec2,
    /// Each square's floor, in centimetres over [`FLOOR_BASE`].
    floor: Vec<u8>,
    /// Each square's [`CLEAR`] and [`GROUND`], and in its upper half its
    /// region's code.
    flags: Vec<u8>,
    /// Where the middle of each land is ([`LANDS`], by [`Region::slot`]):
    /// what a span between two of them is drawn through.
    lands: [Vec2; LANDS],
    /// Which map of Bridge Wars it is the grid of (since later on
    /// 2026-12-11): the town's, for any other.
    map: ArenaMap,
}

static ARENA: LazyLock<Arc<Grid>> = LazyLock::new(|| {
    Arc::new(Grid::decode(include_bytes!("arena.nav")).expect("arena.nav is a baked grid: bake it again (RT_BAKE_NAV=1)"))
});
static MARS: LazyLock<Arc<Grid>> = LazyLock::new(|| {
    Arc::new(Grid::decode(include_bytes!("mars.nav")).expect("mars.nav is a baked grid: bake it again (RT_BAKE_NAV=1)"))
});
static VOLCANO: LazyLock<Arc<Grid>> = LazyLock::new(|| {
    Arc::new(Grid::decode(include_bytes!("volcano.nav")).expect("volcano.nav is a baked grid: bake it again (RT_BAKE_NAV=1)"))
});
static ATOLL: LazyLock<Arc<Grid>> = LazyLock::new(|| {
    Arc::new(Grid::decode(include_bytes!("atoll.nav")).expect("atoll.nav is a baked grid: bake it again (RT_BAKE_NAV=1)"))
});
static CITY: LazyLock<Arc<Grid>> = LazyLock::new(|| {
    Arc::new(Grid::decode(include_bytes!("city.nav")).expect("city.nav is a baked grid: bake it again (RT_BAKE_NAV=1)"))
});

impl Grid {
    /// The grid of `map`, as last baked: Hajun's `pvptownmap.glb`,
    /// `pvptownmap2.glb`, `pvptownmap3.glb`, `pvptownmap4.glb` or
    /// `pvptownmap5.glb`.
    pub fn arena(map: ArenaMap) -> Arc<Grid> {
        match map {
            ArenaMap::Town => ARENA.clone(),
            ArenaMap::Mars => MARS.clone(),
            ArenaMap::Volcano => VOLCANO.clone(),
            ArenaMap::Atoll => ATOLL.clone(),
            ArenaMap::City => CITY.clone(),
        }
    }

    /// A grid of `width` by `height` squares from `corner`, all void, its
    /// lands where the town's map has them.
    pub fn blank(width: usize, height: usize, corner: Vec2) -> Self {
        Self::blank_on(ArenaMap::Town, width, height, corner)
    }

    /// A grid of `map` of `width` by `height` squares from `corner`, all
    /// void, its lands where `map` has them: the other maps' first, so
    /// that where a land of each is kept in one place (the town's steps,
    /// Mars's stones: [`Region::slot`]) it is `map`'s.
    pub fn blank_on(map: ArenaMap, width: usize, height: usize, corner: Vec2) -> Self {
        let layout = map.layout();
        let mut lands = [Vec2::ZERO; LANDS];
        let others = ArenaMap::ALL.into_iter().filter(|&other| other != map).flat_map(|other| Region::lands(other).iter());
        for &region in others.chain(Region::lands(map)) {
            if let Some(slot) = region.slot() {
                lands[slot] = region.centre(layout);
            }
        }
        Self {
            width,
            height,
            corner,
            floor: vec![NO_FLOOR; width * height],
            flags: vec![0; width * height],
            lands,
            map,
        }
    }

    /// Which map it is the grid of.
    pub fn map(&self) -> ArenaMap {
        self.map
    }

    /// Where everything on its map is.
    pub fn layout(&self) -> &'static Layout {
        self.map.layout()
    }

    /// Says where the middle of the land `region` is, on a map that is
    /// not Hajun's.
    pub fn place_land(&mut self, region: Region, middle: Vec2) {
        if let Some(slot) = region.slot() {
            self.lands[slot] = middle;
        }
    }

    /// Where the middle of the land `region` is.
    pub fn land(&self, region: Region) -> Vec2 {
        region.slot().map_or(Vec2::ZERO, |slot| self.lands[slot])
    }

    /// Says what the square at `column`, `row` is: its floor's height, if
    /// it has one; whether a body can stand on it and walk there; and
    /// which piece of land it is part of.
    pub fn set(&mut self, column: usize, row: usize, floor: Option<f32>, clear: bool, region: Option<Region>) {
        let index = row * self.width + column;
        let Some(floor) = floor else {
            self.floor[index] = NO_FLOOR;
            self.flags[index] = 0;
            return;
        };
        self.floor[index] = (((floor - FLOOR_BASE) * 100.0).round().clamp(0.0, 254.0)) as u8;
        let code = region.map_or(0, Region::code);
        self.flags[index] = GROUND | if clear { CLEAR } else { 0 } | ((code & 0b1111) << 4) | ((code >> 4) << 2);
    }

    /// The grid as bytes, for `arena.nav`: its size, its corner, and its
    /// squares row by row in runs of the same.
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend((self.width as u16).to_le_bytes());
        bytes.extend((self.height as u16).to_le_bytes());
        bytes.extend(self.corner.x.to_le_bytes());
        bytes.extend(self.corner.y.to_le_bytes());
        bytes.push(match self.map {
            ArenaMap::Town => 0,
            ArenaMap::Mars => 1,
            ArenaMap::Volcano => 2,
            ArenaMap::Atoll => 3,
            ArenaMap::City => 4,
        });
        for land in self.lands {
            bytes.extend(land.x.to_le_bytes());
            bytes.extend(land.y.to_le_bytes());
        }
        let mut index = 0;
        while index < self.floor.len() {
            let same = (self.floor[index], self.flags[index]);
            let mut run = 1;
            while run < usize::from(u16::MAX) && index + run < self.floor.len() && (self.floor[index + run], self.flags[index + run]) == same {
                run += 1;
            }
            bytes.extend((run as u16).to_le_bytes());
            bytes.push(same.0);
            bytes.push(same.1);
            index += run;
        }
        bytes
    }

    /// The grid `bytes` are ([`Grid::encode`]), if they are one: baked
    /// now, later on 2026-12-11 ([`MAGIC_FOURTEEN`]), earlier that day
    /// ([`MAGIC_TEN`]), or before the tenth land ([`MAGIC_BEFORE`]).
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let (rest, kept, keeps_map) = if let Some(rest) = bytes.strip_prefix(MAGIC.as_slice()) {
            (rest, LANDS, true)
        } else if let Some(rest) = bytes.strip_prefix(MAGIC_EIGHTEEN.as_slice()) {
            (rest, LANDS_EIGHTEEN, true)
        } else if let Some(rest) = bytes.strip_prefix(MAGIC_FOURTEEN.as_slice()) {
            (rest, LANDS_FOURTEEN, true)
        } else if let Some(rest) = bytes.strip_prefix(MAGIC_TEN.as_slice()) {
            (rest, LANDS_TEN, false)
        } else {
            (bytes.strip_prefix(MAGIC_BEFORE.as_slice())?, LANDS_BEFORE, false)
        };
        let (head, rest) = rest.split_at_checked(12)?;
        let (map, rest) = if keeps_map {
            let (map, rest) = rest.split_first()?;
            let map = match map {
                0 => ArenaMap::Town,
                1 => ArenaMap::Mars,
                2 => ArenaMap::Volcano,
                3 => ArenaMap::Atoll,
                4 => ArenaMap::City,
                _ => return None,
            };
            (map, rest)
        } else {
            (ArenaMap::Town, rest)
        };
        let (lands, mut runs) = rest.split_at_checked(kept * 8)?;
        let number = |bytes: &[u8]| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let width = usize::from(u16::from_le_bytes([head[0], head[1]]));
        let height = usize::from(u16::from_le_bytes([head[2], head[3]]));
        let corner = Vec2::new(
            f32::from_le_bytes([head[4], head[5], head[6], head[7]]),
            f32::from_le_bytes([head[8], head[9], head[10], head[11]]),
        );
        let mut grid = Self::blank_on(map, width, height, corner);
        for (slot, land) in grid.lands.iter_mut().enumerate().take(kept) {
            *land = Vec2::new(number(&lands[slot * 8..]), number(&lands[slot * 8 + 4..]));
        }
        let mut index = 0;
        while let Some((run, rest)) = runs.split_at_checked(4) {
            let count = usize::from(u16::from_le_bytes([run[0], run[1]]));
            if count == 0 || index + count > grid.floor.len() {
                return None;
            }
            grid.floor[index..index + count].fill(run[2]);
            grid.flags[index..index + count].fill(run[3]);
            index += count;
            runs = rest;
        }
        (index == grid.floor.len() && runs.is_empty()).then_some(grid)
    }

    /// How many squares across and down it is.
    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// How many squares it has.
    pub fn squares(&self) -> usize {
        self.floor.len()
    }

    /// The square `at` is in, if it is on the grid.
    pub fn index(&self, at: Vec2) -> Option<usize> {
        let square = ((at - self.corner) / CELL).floor();
        (square.x >= 0.0 && square.y >= 0.0 && (square.x as usize) < self.width && (square.y as usize) < self.height)
            .then(|| square.y as usize * self.width + square.x as usize)
    }

    /// The middle of the square numbered `index`.
    pub fn centre(&self, index: usize) -> Vec2 {
        self.corner + Vec2::new((index % self.width) as f32 + 0.5, (index / self.width) as f32 + 0.5) * CELL
    }

    /// The middle of the square at `column`, `row`.
    pub fn centre_of(&self, column: usize, row: usize) -> Vec2 {
        self.corner + Vec2::new(column as f32 + 0.5, row as f32 + 0.5) * CELL
    }

    fn clear_index(&self, index: usize) -> bool {
        self.flags[index] & CLEAR != 0
    }

    /// Whether a body can stand `at` and walk there: its floor is there,
    /// nothing reaches into a body on it, and it can be walked to.
    pub fn clear(&self, at: Vec2) -> bool {
        self.index(at).is_some_and(|index| self.clear_index(index))
    }

    /// How high the floor `at` is, if there is one: land that holds a
    /// body, whether or not it can walk there.
    pub fn height(&self, at: Vec2) -> Option<f32> {
        let index = self.index(at)?;
        (self.flags[index] & GROUND != 0).then(|| f32::from(self.floor[index]) / 100.0 + FLOOR_BASE)
    }

    /// Which piece of land the floor `at` is part of, if there is one.
    pub fn region(&self, at: Vec2) -> Option<Region> {
        region_of(self.flags[self.index(at)?])
    }

    /// The square nearest `at`, no further than `within` from it, that
    /// `wanted` says yes to, by its number.
    fn nearest(&self, at: Vec2, within: f32, wanted: impl Fn(usize) -> bool) -> Option<usize> {
        if let Some(index) = self.index(at)
            && wanted(index)
        {
            return Some(index);
        }
        let square = ((at - self.corner) / CELL).floor();
        let (column, row) = (square.x as i32, square.y as i32);
        let reach = (within / CELL).ceil() as i32;
        let mut best: Option<(f32, usize)> = None;
        for ring in 1..=reach {
            // A ring further out than the best so far cannot hold a nearer
            // one.
            if best.is_some_and(|(away, _)| away < (ring - 1) as f32 * CELL) {
                break;
            }
            for dr in -ring..=ring {
                for dc in -ring..=ring {
                    if dr.abs() != ring && dc.abs() != ring {
                        continue;
                    }
                    let (c, r) = (column + dc, row + dr);
                    if c < 0 || r < 0 || c as usize >= self.width || r as usize >= self.height {
                        continue;
                    }
                    let index = r as usize * self.width + c as usize;
                    if !wanted(index) {
                        continue;
                    }
                    let away = self.centre(index).distance(at);
                    if away <= within && best.is_none_or(|(least, _)| away < least) {
                        best = Some((away, index));
                    }
                }
            }
        }
        best.map(|(_, index)| index)
    }

    /// The nearest place to `at`, no further than `within`, that a body
    /// can stand and walk ([`Grid::clear`]): the middle of its square.
    pub fn nearest_clear(&self, at: Vec2, within: f32) -> Option<Vec2> {
        self.nearest(at, within, |index| self.clear_index(index)).map(|index| self.centre(index))
    }

    /// How far `at` is from the land `region`, in metres, if no further
    /// than `within`: nothing on it, and otherwise to the middle of the
    /// nearest square of it (since 2026-12-15: how far onto a bridge off
    /// its island a Knight that guards it goes,
    /// `bridge_wars::black::walkers::Post`).
    pub fn off_region(&self, at: Vec2, region: Region, within: f32) -> Option<f32> {
        if self.region(at) == Some(region) {
            return Some(0.0);
        }
        self.nearest(at, within, |index| region_of(self.flags[index]) == Some(region)).map(|index| self.centre(index).distance(at))
    }

    /// The straight bridge from the land `from` to the land `to`, on the
    /// line between their middles moved `aside` to its right: from just
    /// inside the one's shore to just inside the other's ([`SPAN_INSET`]).
    /// `None` if the line does not leave the one and come to the other,
    /// and between two lands with one middle, the ring round the void and
    /// the island in it ([`Region::Core`]), which have no line between
    /// them: [`Grid::span_on`] for those.
    pub fn span(&self, from: Region, to: Region, aside: f32) -> Option<Span> {
        self.span_on(from, to, self.land(from), self.land(to), aside)
    }

    /// The straight bridge from the land `from` to the land `to`, on the
    /// line from `a` toward `b`, moved `aside` to its right: where the line
    /// last leaves `from` before it first comes to `to`, from just inside
    /// the one's shore to just inside the other's ([`SPAN_INSET`]). From
    /// the ring round the void to the island in it, along the line from a
    /// team's island to the middle of the map: in off the ring on that
    /// side ([`Grid::span`] goes between the lands' own middles).
    pub fn span_on(&self, from: Region, to: Region, a: Vec2, b: Vec2, aside: f32) -> Option<Span> {
        let whole = a.distance(b);
        if whole < 1e-3 {
            return None;
        }
        let along = (b - a) / whole;
        let start = a + Vec2::new(-along.y, along.x) * aside;
        let step = 0.1;
        let steps = (whole / step).ceil() as usize;
        let region = |far: f32| self.region(start + along * far);
        // The last of the land it leaves, and then the first of the land
        // it is for.
        let mut left = None;
        let mut landed = None;
        for k in 0..=steps {
            let far = k as f32 * step;
            match region(far) {
                Some(on) if on == from && landed.is_none() => left = Some(far),
                Some(on) if on == to && left.is_some() => {
                    landed = Some(far);
                    break;
                }
                _ => {}
            }
        }
        let (left, landed) = (left?, landed?);
        let span = Span::straight(start + along * (left - SPAN_INSET), start + along * (landed + SPAN_INSET));
        (self.height(span.from).is_some() && self.height(span.to).is_some()).then_some(span)
    }
}

/// A bridge to be laid: from its first rung to its last, each over land,
/// and how it bends on the way. Straight between the two until
/// 2026-11-12, when Hajun found a straight bridge "look too ai": nobody
/// walks 40 m over the void in a dead straight line.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Span {
    pub from: Vec2,
    pub to: Vec2,
    /// How far it swings to the right of the straight line between the
    /// two, in metres: in one sweep, in two and in three along its length
    /// (so much of the sine of one, two and three half turns), each
    /// nothing at both ends, where it meets the land as it would straight.
    /// All nothing for a straight one.
    pub bend: [f32; 3],
}

impl Span {
    /// The straight bridge from `from` to `to`.
    pub fn straight(from: Vec2, to: Vec2) -> Self {
        Self {
            from,
            to,
            bend: [0.0; 3],
        }
    }

    /// This one, bending by `bend` on the way ([`Span::bend`]).
    pub fn bent(self, bend: [f32; 3]) -> Self {
        Self { bend, ..self }
    }

    /// How far it is straight from its one end to its other, in metres.
    pub fn chord(&self) -> f32 {
        self.from.distance(self.to)
    }

    /// How long it is, in metres, bends and all: what it costs to lay.
    pub fn length(&self) -> f32 {
        if self.bend == [0.0; 3] {
            return self.chord();
        }
        const PIECES: usize = 48;
        (0..PIECES)
            .map(|piece| {
                self.point(piece as f32 / PIECES as f32)
                    .distance(self.point((piece + 1) as f32 / PIECES as f32))
            })
            .sum()
    }

    /// How many planks it is: as few as are, on average, no longer than a
    /// plank is ([`PLANK_SPACING`]).
    pub fn planks(&self) -> usize {
        ((self.length() / PLANK_SPACING).ceil() as usize).max(1)
    }

    /// Where it is `share` of the way from its one end to its other.
    pub fn point(&self, share: f32) -> Vec2 {
        let share = share.clamp(0.0, 1.0);
        let along = self.way();
        let aside: f32 = self
            .bend
            .iter()
            .enumerate()
            .map(|(swing, far)| far * ((swing + 1) as f32 * std::f32::consts::PI * share).sin())
            .sum();
        self.from.lerp(self.to, share) + Vec2::new(-along.y, along.x) * aside
    }

    /// Which way it runs there.
    pub fn tangent(&self, share: f32) -> Vec2 {
        let share = share.clamp(0.0, 1.0);
        let along = self.way();
        let turn: f32 = self
            .bend
            .iter()
            .enumerate()
            .map(|(swing, far)| {
                let turns = (swing + 1) as f32 * std::f32::consts::PI;
                far * turns * (turns * share).cos()
            })
            .sum();
        (along * self.chord() + Vec2::new(-along.y, along.x) * turn).normalize_or(along)
    }

    /// How far along it `at` is, by the straight line between its ends:
    /// from 0 at the one to 1 at the other.
    pub fn share_of(&self, at: Vec2) -> f32 {
        ((at - self.from).dot(self.way()) / self.chord().max(1e-3)).clamp(0.0, 1.0)
    }

    /// Where its rung numbered `index` is: the first at its start, the
    /// last, numbered [`Span::planks`], at its end.
    pub fn rung(&self, index: usize) -> Vec2 {
        self.point(index as f32 / self.planks() as f32)
    }

    /// Which way it runs from its one end to its other, across the
    /// ground.
    pub fn way(&self) -> Vec2 {
        (self.to - self.from).normalize_or_zero()
    }

    /// Which way it runs from end to end as a plank heads, in radians: a
    /// turn of this about the upright points -Z along it.
    pub fn heading(&self) -> f32 {
        let way = self.way();
        (-way.x).atan2(-way.y)
    }

    /// Which way it runs at its rung numbered `index`, as a plank heads.
    pub fn heading_at(&self, index: usize) -> f32 {
        let way = self.tangent(index as f32 / self.planks() as f32);
        (-way.x).atan2(-way.y)
    }
}

/// One bridge: whose it is, by seat, its number among theirs, and its
/// rungs in order; those that have come ahead of the ones before them;
/// and which of its planks a blast has taken, by the plank's number, the
/// one between its rung of that number and the next ([`Nav::blast`]).
#[derive(Clone, Debug)]
struct Chain {
    seat: u8,
    id: u16,
    rungs: Vec<Vec2>,
    waiting: Vec<(u16, Vec2)>,
    gone: Vec<bool>,
}

impl Chain {
    /// Whether its plank numbered `plank` is there to be stood on: laid,
    /// and not blown up since.
    fn stands(&self, plank: usize) -> bool {
        plank + 1 < self.rungs.len() && !self.gone.get(plank).copied().unwrap_or(false)
    }
}

/// A hole a blast has left in a bridge: a run of planks gone, one after
/// another, of one bridge. `a` and `b` are the rungs either side of it,
/// on the very ends of what still stands (or was never there: a bridge
/// blown at its root has the land it left on that side); `a_in` and
/// `b_in` are a body's standing room either side, a step back from each
/// end along the bridge. What a bot jumps, if it is short enough
/// ([`Nav::crossing`]), and what it lays planks across to mend.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gap {
    pub a: Vec2,
    pub b: Vec2,
    pub a_in: Vec2,
    pub b_in: Vec2,
}

impl Gap {
    /// How far it is across, from the one end of what stands to the other.
    pub fn length(&self) -> f32 {
        self.a.distance(self.b)
    }

    /// The same hole, seen from its other side.
    pub fn turned(self) -> Self {
        Self {
            a: self.b,
            b: self.a,
            a_in: self.b_in,
            b_in: self.a_in,
        }
    }
}

/// How far back from the end of what stands, either side of a hole, a
/// body stands to jump it or to begin mending it, in metres ([`Gap`]).
const GAP_STEP_BACK: f32 = 0.9;
/// How many gaps a way may go over, one after another
/// ([`Nav::crossing_far`]): on the volcano, half way round its middle is
/// four channels of lava, and in to the island in its lava two jumps
/// more.
const GAPS_ON_A_WAY: usize = 7;

/// The most void there is between two lands for the map to have a jump
/// between them ([`Nav::hops`]), in metres: the town's steps are 2.05 m
/// from the island in the void at the least, and a body at a run clears
/// six. Mine.
const HOP_MOST: f32 = 3.5;
/// How many squares a piece of a land is at the least to be one of its
/// pieces ([`Nav::walked_between`]): 10 m2, and not the corner a body
/// can stand in behind a stall.
const PIECE_LEAST: usize = 40;
/// How far apart along a shore two of a map's own jumps between the same
/// two pieces of land are at the least, in metres ([`Nav::leaps_between`]):
/// so many places to cross one of the volcano's channels of lava, 12 m
/// long, as three. Mine.
const LEAPS_APART: f32 = 4.5;

/// Whether the plank between the rungs `a` and `b` goes with a blast at
/// `at` that reaches `radius` across the ground: its middle is within the
/// blast. One rule for whoever says which planks a blast takes, the
/// server's map online and the game's own bridges offline.
pub fn plank_in_blast(a: Vec2, b: Vec2, at: Vec2, radius: f32) -> bool {
    ((a + b) * 0.5).distance(at) <= radius
}

/// How near the edge of one plank has to come to another for the two to
/// be touching there, in metres ([`touching`]): the two are cut flush
/// against each other by the game's `bridge`, which this knows only as
/// rungs, and a plank's corners at a bend are mitred.
const TOUCH: f32 = 0.12;
/// How far apart along a plank's edges it is looked at for where it
/// touches another, in metres.
const TOUCH_STEP: f32 = 0.15;

/// How much of the edge of the plank from `a0` to `a1` lies on or over the
/// plank from `b0` to `b1`, in metres: every stretch of its two sides and
/// its two ends that is within [`TOUCH`] of the other's own rectangle.
fn touching(a0: Vec2, a1: Vec2, b0: Vec2, b1: Vec2) -> f32 {
    let (along, across) = (b1 - b0, PLANK_HALF_WIDTH + TOUCH);
    let length = along.length();
    let own = a1 - a0;
    let own_length = own.length();
    if length < 1e-4 || own_length < 1e-4 {
        return 0.0;
    }
    let (way, own_way) = (along / length, own / own_length);
    let side = own_way.perp() * PLANK_HALF_WIDTH;
    let inside = |at: Vec2| {
        let off = at - b0;
        (-TOUCH..=length + TOUCH).contains(&off.dot(way)) && off.perp_dot(way).abs() <= across
    };
    // The four edges, each walked in steps from its one end to its other.
    let edges = [(a0 + side, a1 + side), (a0 - side, a1 - side), (a0 - side, a0 + side), (a1 - side, a1 + side)];
    let mut touched = 0.0;
    for (from, to) in edges {
        let reach = from.distance(to);
        let steps = (reach / TOUCH_STEP).ceil().max(1.0) as usize;
        let each = reach / steps as f32;
        touched += (0..steps).filter(|&step| inside(from.lerp(to, (step as f32 + 0.5) / steps as f32))).count() as f32 * each;
    }
    touched
}

/// Whether the plank from `a0` to `a1` and the one from `b0` to `b1`, of
/// two bridges, or of one that has come round onto itself, are one bridge
/// for a blast that takes it down ([`Nav::cascade`]): they touch along, or
/// lie over each other by, [`CASCADE_JOIN`] of a plank's width or more. A
/// fork off the side of a bridge is, and a bridge landed on another, two
/// laid side by side with their edges together, and two that cross; two
/// that meet at a corner are not, nor two with a gap between them.
pub fn planks_joined(a0: Vec2, a1: Vec2, b0: Vec2, b1: Vec2) -> bool {
    let reach = (a0.distance(a1) + b0.distance(b1)) * 0.5 + 2.0 * (PLANK_HALF_WIDTH + TOUCH);
    if ((a0 + a1) * 0.5).distance((b0 + b1) * 0.5) > reach {
        return false;
    }
    let enough = CASCADE_JOIN * 2.0 * PLANK_HALF_WIDTH;
    touching(a0, a1, b0, b1) >= enough || touching(b0, b1, a0, a1) >= enough
}

/// A plank a blast has doomed: which, as [`Nav::blast`] names one; how
/// long it has left before it falls, in seconds; and whose stick it was,
/// by seat ([`Nav::doom`]).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Doomed {
    plank: (u8, u16, u16),
    left: f32,
    by: u8,
}

/// A plank that has fallen, its time come ([`Nav::crumble`]): which, the
/// two rungs it lay between, and whose stick took its bridge down, by
/// seat.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fallen {
    pub plank: (u8, u16, u16),
    pub a: Vec2,
    pub b: Vec2,
    pub by: u8,
}

impl Fallen {
    /// Whether whoever has their feet at `at`, across the ground, stood on
    /// it.
    pub fn under(&self, at: Vec2) -> bool {
        on_the_plank(at, self.a, self.b, PLANK_HALF_WIDTH, (false, false), false)
    }
}

/// The map with every bridge laid on it so far: what the computer's
/// players walk by.
#[derive(Clone, Debug)]
pub struct Nav {
    grid: Arc<Grid>,
    chains: Vec<Chain>,
    /// Which squares a body may walk for being on a plank: those whose
    /// middle is within [`DECK_HALF`] of a plank's middle line.
    deck: Vec<bool>,
    /// Which piece of everything that can be walked each square was part
    /// of as it became walkable, land and planks together; 0 for a square
    /// that cannot be walked.
    label: Vec<u16>,
    /// Which pieces a plank has joined since: each piece's number, and
    /// through this the number of the piece it is part of now
    /// ([`Nav::piece`]). Two squares whose pieces come to the same one can
    /// be walked between. A plank only ever adds squares to walk, so
    /// laying one joins pieces and never parts them, and nothing of the
    /// map has to be gone over again for it (until 2026-11-12 all of it
    /// was, at every plank: 3 ms a plank on a laptop, a frame gone on a
    /// phone, where a game played offline lays a dozen a second as it
    /// begins).
    joined_to: Vec<u16>,
    /// Counts up each time a plank is laid, or taken.
    pub version: u32,
    /// Counts up each time planks are taken by a blast ([`Nav::blast`]):
    /// a way found before then may lead over a hole now, where a plank
    /// laid only ever adds to the ways there are.
    pub cuts: u32,
    /// Every hole a blast has left in a bridge, as they stand
    /// ([`Nav::gaps`]).
    gaps: Vec<Gap>,
    /// The map's own gaps that a body jumps, with nothing built: from
    /// each of the town's stone steps to the island in the void
    /// ([`Nav::hops`]).
    hops: Vec<Gap>,
    /// Every plank a blast has doomed that has yet to fall
    /// ([`Nav::doom`], [`Nav::crumble`]).
    doomed: Vec<Doomed>,
    /// Which squares are walked only for being on doomed planks, with no
    /// plank that is staying over them, while any plank is doomed (empty
    /// otherwise); when each stops being ground, by [`Nav::clock`], as
    /// the last of the doomed planks over it falls; and how long planks
    /// have been falling, in seconds ([`Nav::settle_doom`]). Such a square
    /// is walked until its time and is part of no piece: from the moment
    /// a bridge is doomed nothing is joined by it, and no way is found
    /// over it ([`Nav::path`]) but the way off it ([`Nav::escape`]). So
    /// what can be walked between is worked out once as a bridge is
    /// doomed, and not again at every plank of it that falls: every
    /// square of the map gone over is some milliseconds, a frame and more
    /// on a phone, and a bridge falls four planks a second.
    doom_only: Vec<bool>,
    doom_at: HashMap<u32, f32>,
    clock: f32,
    /// A plank has been laid over one of those squares since they were
    /// last worked out ([`Nav::lay_deck`]): they are to be worked out
    /// again, that one being the new plank's now, and staying.
    doom_touched: bool,
    /// Somewhere to stand on each land ([`LANDS`]): the square a body can
    /// walk that is nearest its middle.
    hearts: [Option<usize>; LANDS],
    /// Somewhere to stand on each piece of each land, as the map stands
    /// with nothing built ([`Nav::walked_between`]): one square for a
    /// land that is all walked between, and one for each piece of one
    /// that is not (the volcano's middle, eight pieces with lava
    /// between, since later on 2026-12-14), of [`PIECE_LEAST`] squares
    /// and more.
    parts: [Vec<usize>; LANDS],
}

impl Nav {
    /// The map `grid` with nothing built on it.
    pub fn new(grid: Arc<Grid>) -> Self {
        let squares = grid.squares();
        let mut nav = Self {
            grid,
            chains: Vec::new(),
            deck: vec![false; squares],
            label: vec![0; squares],
            joined_to: vec![0],
            version: 0,
            cuts: 0,
            gaps: Vec::new(),
            doomed: Vec::new(),
            doom_only: Vec::new(),
            doom_at: HashMap::new(),
            clock: 0.0,
            doom_touched: false,
            hearts: [None; LANDS],
            parts: std::array::from_fn(|_| Vec::new()),
            hops: Vec::new(),
        };
        for index in 0..squares {
            if !nav.grid.clear_index(index) {
                continue;
            }
            let Some(slot) = region_of(nav.grid.flags[index]).and_then(Region::slot) else {
                continue;
            };
            let middle = nav.grid.lands[slot];
            let nearer = nav.hearts[slot].is_none_or(|best| {
                nav.grid.centre(index).distance_squared(middle) < nav.grid.centre(best).distance_squared(middle)
            });
            if nearer {
                nav.hearts[slot] = Some(index);
            }
        }
        // (What is walked between first: a map's jumps between any two
        // pieces of its land go by it, [`Nav::leaps_between`].)
        nav.relabel();
        nav.hops = nav.find_hops();
        // The pieces of each land: its heart's first.
        let mut sizes: HashMap<(usize, u16), (usize, usize)> = HashMap::new();
        for index in 0..squares {
            if nav.grid.clear_index(index)
                && let Some(slot) = region_of(nav.grid.flags[index]).and_then(Region::slot)
            {
                sizes.entry((slot, nav.label[index])).or_insert((0, index)).0 += 1;
            }
        }
        let mut pieces: Vec<((usize, u16), (usize, usize))> = sizes.into_iter().collect();
        pieces.sort_unstable();
        for ((slot, label), (size, first)) in pieces {
            let heart = nav.hearts[slot].filter(|&heart| nav.label[heart] == label);
            if let Some(heart) = heart {
                nav.parts[slot].insert(0, heart);
            } else if size >= PIECE_LEAST {
                nav.parts[slot].push(first);
            }
        }
        nav
    }

    /// The map's own gaps a body jumps ([`Nav::hops`]): between any two
    /// pieces of its land no further apart than the map has it
    /// ([`Layout::leaps`](crate::Layout::leaps), [`Nav::leaps_between`]:
    /// the volcano's, since later on 2026-12-14); or, on a map that has
    /// none of those, from each of its stone steps straight in toward the
    /// middle of the map to the island in the void, where the grid has
    /// the step and the island with no more void between them than
    /// [`HOP_MOST`] (the town's); each a little in from both edges, where
    /// a body walks, to run from and to come down on ([`GAP_STEP_BACK`]).
    fn find_hops(&self) -> Vec<Gap> {
        let grid = &self.grid;
        if let Some(most) = grid.layout().leaps {
            return self.leaps_between(most);
        }
        let mut hops = Vec::new();
        for (island, &middle) in grid.layout().steps.iter().enumerate() {
            let step = Region::Step(island as u8);
            if grid.region(middle) != Some(step) || middle.length() < 1.0 {
                continue;
            }
            let way = -middle.normalize();
            let along = |far: f32| middle + way * far;
            let whole = middle.length();
            let ground = |far: f32| grid.height(along(far)).is_some();
            // The last of the step's ground going in, and the first of
            // the island's.
            let Some(off) = (1..).map(|k| k as f32 * 0.05).take_while(|&far| far < whole).find(|&far| !ground(far)) else {
                continue;
            };
            let Some(on) = (1..).map(|k| off + k as f32 * 0.05).take_while(|&far| far < whole).find(|&far| ground(far)) else {
                continue;
            };
            if grid.region(along(on)) != Some(Region::Core) || on - off > HOP_MOST {
                continue;
            }
            let (a, b) = (along(off - 0.05), along(on));
            // Where a body walks, a step back from each edge, and further
            // in while it does not.
            let walked = |from: Vec2, back: Vec2| {
                (0..12).map(|k| from + back * (GAP_STEP_BACK + k as f32 * 0.25)).find(|&at| grid.clear(at))
            };
            if let (Some(a_in), Some(b_in)) = (walked(a, -way), walked(b, way)) {
                hops.push(Gap { a, b, a_in, b_in });
            }
        }
        hops
    }

    /// The jumps of a map that has them between any two pieces of its
    /// land ([`Nav::find_hops`]; since later on 2026-12-14, the volcano,
    /// whose middle is eight pieces of land with channels of lava 2.4 to
    /// 3.9 m wide between them, eight pillars in the lava of its crater
    /// and an island in the middle of that): from the brink of each piece
    /// a body walks, straight over to the nearest brink of every other
    /// that is no more than `most` metres of nothing off, the nearest
    /// such crossing of each two pieces and then any others at least
    /// [`LEAPS_APART`] along from those already taken, so that a long
    /// channel is crossed in several places; each from a little in from
    /// the one edge, where a body walks, to a little in from the other
    /// ([`GAP_STEP_BACK`]). As the map stands, with nothing built: what
    /// is walked between is worked out first ([`Nav::relabel`]).
    fn leaps_between(&self, most: f32) -> Vec<Gap> {
        let grid = &self.grid;
        let (width, height) = grid.size();
        let piece = |index: usize| self.label[index];
        // The squares on the brink of each piece: walked, with something
        // beside them that is not.
        let brink: Vec<usize> = (0..grid.squares())
            .filter(|&index| grid.clear_index(index) && piece(index) != 0)
            .filter(|&index| {
                let (column, row) = ((index % width) as i32, (index / width) as i32);
                (-1..=1).any(|dr| {
                    (-1..=1).any(|dc| {
                        let (c, r) = (column + dc, row + dr);
                        c < 0 || r < 0 || c as usize >= width || r as usize >= height || !grid.clear_index(r as usize * width + c as usize)
                    })
                })
            })
            .collect();
        // By where they are, in squares as wide as a jump is looked for.
        let looks = most + 2.5;
        let bucket = |at: Vec2| ((at.x / looks).floor() as i32, (at.y / looks).floor() as i32);
        let mut by_place: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for &index in &brink {
            by_place.entry(bucket(grid.centre(index))).or_default().push(index);
        }
        // Every crossing there is, from each brink square to the nearest
        // of each other piece: how wide, and its four places.
        let mut found: HashMap<(u16, u16), Vec<(f32, Gap)>> = HashMap::new();
        for &from in &brink {
            let here = grid.centre(from);
            let (column, row) = bucket(here);
            let mut nearest: HashMap<u16, (f32, usize)> = HashMap::new();
            for dr in -1..=1 {
                for dc in -1..=1 {
                    for &to in by_place.get(&(column + dc, row + dr)).map_or(&[][..], Vec::as_slice) {
                        if piece(to) <= piece(from) {
                            continue;
                        }
                        let far = grid.centre(to).distance(here);
                        if far <= looks && nearest.get(&piece(to)).is_none_or(|&(least, _)| far < least) {
                            nearest.insert(piece(to), (far, to));
                        }
                    }
                }
            }
            for (other, (far, to)) in nearest {
                let way = (grid.centre(to) - here) / far;
                let along = |gone: f32| here + way * gone;
                let ground = |gone: f32| grid.height(along(gone)).is_some();
                // The last ground on this side, and the first on that
                // after which there is ground all the way: a notch in a
                // shore on the way is part of what is jumped.
                let steps = (far / 0.05).ceil() as usize;
                let mut bare = (1..steps).map(|k| k as f32 * 0.05).filter(|&gone| !ground(gone));
                let Some(off) = bare.next() else {
                    continue;
                };
                let on = bare.last().unwrap_or(off) + 0.05;
                if on - off > most {
                    continue;
                }
                let (a, b) = (along(off - 0.05), along(on));
                let walked = |from: Vec2, back: Vec2| (0..12).map(|k| from + back * (GAP_STEP_BACK + k as f32 * 0.25)).find(|&at| grid.clear(at));
                let (Some(a_in), Some(b_in)) = (walked(a, -way), walked(b, way)) else {
                    continue;
                };
                // (From this piece and onto that one: no jump that comes
                // down on a third.)
                let on_piece = |at: Vec2| grid.index(at).map(piece);
                if on_piece(a_in) != Some(piece(from)) || on_piece(b_in) != Some(other) {
                    continue;
                }
                found.entry((piece(from), other)).or_default().push((on - off, Gap { a, b, a_in, b_in }));
            }
        }
        // Of each two pieces' crossings, the narrowest, and the next
        // narrowest of those far enough along from every one taken.
        let mut pairs: Vec<(u16, u16)> = found.keys().copied().collect();
        pairs.sort_unstable();
        let mut hops = Vec::new();
        for pair in pairs {
            let mut crossings = found.remove(&pair).unwrap_or_default();
            crossings.sort_by(|one, other| one.0.total_cmp(&other.0).then(one.1.a.x.total_cmp(&other.1.a.x)).then(one.1.a.y.total_cmp(&other.1.a.y)));
            let mut taken: Vec<Gap> = Vec::new();
            for (_, gap) in crossings {
                if taken.iter().all(|other| other.a.distance(gap.a) >= LEAPS_APART && other.b.distance(gap.b) >= LEAPS_APART) {
                    taken.push(gap);
                }
            }
            hops.extend(taken);
        }
        hops
    }

    /// The map's own gaps a body jumps across, with nothing built over
    /// them: since Hajun's last export of 2026-12-13, from each of the
    /// town's stone steps ([`Region::Step`]) to the island in the void,
    /// 2.05 m of void at the least and some 2.3 straight in. A way over
    /// one of them is a way, as a hole in a bridge a jump across is
    /// ([`Nav::crossing`]), and the two lands are joined by it
    /// ([`Nav::joined`]); but there is nothing to mend
    /// ([`Nav::hole`]). None on Mars, whose lands a jump apart the
    /// computer's players bridge, as they always have. On the volcano
    /// (since later on 2026-12-14), over each of the eight channels of
    /// lava between the eight pieces of land round its crater, in two
    /// or three places each, from those pieces to its pillars, between
    /// pillars, and from the nearer pillars on to the island in its
    /// lava: jumps one after another, which a way there goes over as it
    /// does one ([`Nav::crossing`], [`Nav::joined`]).
    pub fn hops(&self) -> &[Gap] {
        &self.hops
    }

    /// Hajun's `map` with nothing built on it.
    pub fn arena(map: ArenaMap) -> Self {
        Self::new(Grid::arena(map))
    }

    /// Where everything on its map is.
    pub fn layout(&self) -> &'static Layout {
        self.grid.layout()
    }

    /// The map itself.
    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    /// Takes in a rung someone has laid: the `index`th of the bridge
    /// numbered `chain` of whoever is in `seat`, `at` across the ground.
    /// As the game's `bridge` takes them: in order, one that comes early
    /// waiting for those before it, one that has come already left out.
    /// Whether a plank was laid by it.
    pub fn hear(&mut self, seat: u8, chain: u16, index: u16, at: Vec2) -> bool {
        if !at.is_finite() {
            return false;
        }
        let Some(found) = self.chain(seat, chain) else {
            return false;
        };
        let kept = &mut self.chains[found];
        if usize::from(index) < kept.rungs.len() || kept.rungs.len() >= MOST_RUNGS || kept.waiting.len() >= MOST_RUNGS {
            return false;
        }
        kept.waiting.push((index, at));
        kept.waiting.sort_by_key(|(index, _)| *index);
        let mut laid = Vec::new();
        let mut holed = false;
        while kept.waiting.first().is_some_and(|(index, _)| usize::from(*index) == kept.rungs.len()) {
            let (_, rung) = kept.waiting.remove(0);
            if let Some(&last) = kept.rungs.last() {
                // A plank a blast took before its rungs had come is never
                // there: a hole from the start.
                let plank = kept.rungs.len() - 1;
                if kept.gone.get(plank).copied().unwrap_or(false) {
                    holed = true;
                } else {
                    // Joined to the plank before it, if that stands.
                    let joined = plank.checked_sub(1).is_some_and(|before| kept.stands(before));
                    laid.push((last, rung, joined));
                }
            }
            kept.rungs.push(rung);
        }
        if holed {
            self.find_gaps();
        }
        let mut any = false;
        for (a, b, joined) in laid {
            any |= self.lay_deck(a, b, joined);
        }
        if any {
            self.version += 1;
            // Laid while a bridge is coming down, over squares that were
            // only that bridge's: they are its own now, and stay. (Only
            // then: a plank laid anywhere else while one falls, as the
            // computer's players lay several a second between them, is
            // nothing to go over the whole map for.)
            if std::mem::take(&mut self.doom_touched) {
                self.settle_doom();
            }
        }
        any
    }

    /// The rungs of the bridge numbered `chain` of whoever is in `seat`,
    /// as far as they have come in order.
    pub fn rungs(&self, seat: u8, chain: u16) -> &[Vec2] {
        self.chains
            .iter()
            .find(|kept| kept.seat == seat && kept.id == chain)
            .map_or(&[], |kept| kept.rungs.as_slice())
    }

    /// Which of the bridges kept is the one numbered `chain` of whoever
    /// is in `seat`: kept from now on, if it was not and there is room.
    fn chain(&mut self, seat: u8, chain: u16) -> Option<usize> {
        if let Some(found) = self.chains.iter().position(|kept| kept.seat == seat && kept.id == chain) {
            return Some(found);
        }
        if self.chains.len() >= MOST_CHAINS {
            return None;
        }
        self.chains.push(Chain {
            seat,
            id: chain,
            rungs: Vec::new(),
            waiting: Vec::new(),
            gone: Vec::new(),
        });
        Some(self.chains.len() - 1)
    }

    /// Every plank that stands, as the two rungs it is between: laid, and
    /// not blown up since.
    pub fn planks(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        self.chains
            .iter()
            .flat_map(|kept| {
                kept.rungs
                    .windows(2)
                    .enumerate()
                    .filter(|(plank, _)| kept.stands(*plank))
                    .map(|(_, pair)| (pair[0], pair[1]))
            })
            .filter(|(a, b)| a.distance(*b) <= MOST_PLANK)
    }

    /// Every bridge kept, as whose it is (by seat), how many metres of it
    /// stand, and where its middle rung is: for the computer's players to
    /// tell what bridges of other teams' are about (since later on
    /// 2026-12-15, `bots::black::situations`: Hajun's "the ai should work
    /// with that 8 item version", the RC Bomb wanted for long bridges).
    pub fn bridges(&self) -> impl Iterator<Item = (u8, f32, Vec2)> + '_ {
        self.chains.iter().map(|kept| {
            let metres: f32 = kept
                .rungs
                .windows(2)
                .enumerate()
                .filter(|(plank, pair)| kept.stands(*plank) && pair[0].distance(pair[1]) <= MOST_PLANK)
                .map(|(_, pair)| pair[0].distance(pair[1]))
                .sum();
            let middle = kept.rungs.get(kept.rungs.len() / 2).copied().unwrap_or(Vec2::ZERO);
            (kept.seat, metres, middle)
        })
    }

    /// Every plank that stands, with whether the bridge goes on from each
    /// of its two rungs: whether the plank before it stands, and the one
    /// after it.
    fn standing(&self) -> impl Iterator<Item = (Vec2, Vec2, (bool, bool))> + '_ {
        self.chains.iter().flat_map(|kept| {
            kept.rungs
                .windows(2)
                .enumerate()
                .filter(|(plank, pair)| kept.stands(*plank) && pair[0].distance(pair[1]) <= MOST_PLANK)
                .map(|(plank, pair)| {
                    let before = plank.checked_sub(1).is_some_and(|before| kept.stands(before));
                    (pair[0], pair[1], (before, kept.stands(plank + 1)))
                })
        })
    }

    /// A blast at `at` reaching `radius` across the ground: every plank
    /// whose middle it reaches is gone ([`plank_in_blast`]), from under
    /// whoever stands on it. Which they were, each as whose bridge it was
    /// part of, by seat, which of theirs, and which plank of that: what
    /// everyone else in the game is told ([`Nav::break_planks`]).
    pub fn blast(&mut self, at: Vec2, radius: f32) -> Vec<(u8, u16, u16)> {
        let taken: Vec<(u8, u16, u16)> = self
            .chains
            .iter()
            .flat_map(|kept| {
                kept.rungs
                    .windows(2)
                    .enumerate()
                    .filter(|(plank, pair)| kept.stands(*plank) && plank_in_blast(pair[0], pair[1], at, radius))
                    .map(|(plank, _)| (kept.seat, kept.id, plank as u16))
            })
            .collect();
        self.break_planks(&taken);
        taken
    }

    /// The planks a blast at `at` reaching `radius` would take, as
    /// [`Nav::blast`] names them, with nothing taken: for whoever means
    /// to throw a stick there to see what would go with it
    /// ([`Nav::cascade`]), before they do.
    pub fn would_blast(&self, at: Vec2, radius: f32) -> Vec<(u8, u16, u16)> {
        self.chains
            .iter()
            .flat_map(|kept| {
                kept.rungs
                    .windows(2)
                    .enumerate()
                    .filter(|(plank, pair)| kept.stands(*plank) && plank_in_blast(pair[0], pair[1], at, radius))
                    .map(|(plank, _)| (kept.seat, kept.id, plank as u16))
            })
            .collect()
    }

    /// These planks are gone, each the plank numbered so of the bridge
    /// numbered so of whoever is in that seat: as [`Nav::blast`] says of
    /// its own, and as a game that works the blast out for itself says of
    /// its bridges. One that is gone already, or has not been laid yet, is
    /// nothing new; one not laid yet is never laid. The squares that only
    /// they made walkable no longer are, and which squares can be walked
    /// between is worked out afresh, all of it: a plank laid only joins
    /// pieces, but one taken may part them. Whether any stood until now.
    pub fn break_planks(&mut self, planks: &[(u8, u16, u16)]) -> bool {
        // Those of them that were doomed were out of what is walked
        // between from the moment they were ([`Nav::settle_doom`]): they
        // are taken with nothing worked out afresh, whoever says they have
        // gone, this map's own count of their time ([`Nav::crumble`]) or
        // the game's bridges, a frame ahead of it, in a game played
        // offline.
        if !self.doomed.is_empty() {
            let (falling, rest): (Vec<(u8, u16, u16)>, Vec<(u8, u16, u16)>) =
                planks.iter().copied().partition(|plank| self.doomed.iter().any(|doomed| doomed.plank == *plank));
            if !falling.is_empty() {
                self.doomed.retain(|doomed| !falling.contains(&doomed.plank));
                let took = self.take_planks(&falling, false);
                if self.doomed.is_empty() {
                    self.settle_doom();
                }
                let more = !rest.is_empty() && self.take_planks(&rest, true);
                return took || more;
            }
        }
        self.take_planks(planks, true)
    }

    /// [`Nav::break_planks`]; without working out afresh which squares
    /// can be walked between, if not `relabel`: for planks that were
    /// doomed, which were out of that from the moment they were
    /// ([`Nav::settle_doom`]).
    fn take_planks(&mut self, planks: &[(u8, u16, u16)], relabel: bool) -> bool {
        let mut fallen: Vec<(Vec2, Vec2)> = Vec::new();
        for &(seat, chain, plank) in planks {
            let Some(found) = self.chain(seat, chain) else {
                continue;
            };
            let kept = &mut self.chains[found];
            let plank = usize::from(plank);
            if plank >= MOST_RUNGS {
                continue;
            }
            let stood = kept.stands(plank);
            if kept.gone.len() <= plank {
                kept.gone.resize(plank + 1, false);
            }
            kept.gone[plank] = true;
            if stood {
                fallen.push((kept.rungs[plank], kept.rungs[plank + 1]));
            }
        }
        if fallen.is_empty() {
            return false;
        }
        // The squares along what fell are walkable now only where a plank
        // that still stands makes them so.
        let grid = self.grid.clone();
        let (width, height) = grid.size();
        let standing: Vec<(Vec2, Vec2, (bool, bool))> = self.standing().collect();
        for (a, b) in fallen {
            if a.distance(b) > MOST_PLANK {
                continue;
            }
            let low = ((a.min(b) - DECK_HALF - grid.corner) / CELL).floor().max(Vec2::ZERO);
            let high = ((a.max(b) + DECK_HALF - grid.corner) / CELL).floor();
            if high.x < 0.0 || high.y < 0.0 {
                continue;
            }
            let (first, last) = (low.as_uvec2(), high.as_uvec2().min(bevy::math::UVec2::new(width as u32 - 1, height as u32 - 1)));
            for row in first.y..=last.y {
                for column in first.x..=last.x {
                    let index = row as usize * width + column as usize;
                    if !self.deck[index] {
                        continue;
                    }
                    let at = grid.centre_of(column as usize, row as usize);
                    let ashore = grid.flags[index] & GROUND != 0;
                    self.deck[index] = standing.iter().any(|&(a, b, joined)| on_the_plank(at, a, b, DECK_HALF, joined, ashore));
                }
            }
        }
        if relabel {
            self.relabel();
        }
        self.find_gaps();
        self.version += 1;
        self.cuts += 1;
        true
    }

    /// Whether the plank numbered `plank` of the bridge numbered `chain`
    /// of whoever is in `seat` has been taken by a blast.
    pub fn broken(&self, seat: u8, chain: u16, plank: u16) -> bool {
        self.chains
            .iter()
            .find(|kept| kept.seat == seat && kept.id == chain)
            .is_some_and(|kept| kept.gone.get(usize::from(plank)).copied().unwrap_or(false))
    }

    /// The rest of the bridge that falls after a blast has taken `taken`
    /// out of it, as [`Nav::blast`] names them (since 2026-11-15; Hajun:
    /// "from that point it will destroy cascadingly the entire bridge
    /// like the truly connected bridge (even adjacent connected part of
    /// the bridge that is connected by atleast a certain percentage in a
    /// way that makes sense). but it shouldnt destroy the whole bridge
    /// instantly but rather cascadingly from that initial blast point so
    /// it gives ppl time to run away to safety if they are already
    /// standing on that destroying bridge"): every plank that stands and
    /// is joined to one of them, through however many others, each with
    /// how long after the blast it falls, in seconds, the soonest first.
    ///
    /// A plank is joined to the next of its own bridge, and to a plank of
    /// another that it touches enough of ([`planks_joined`]): the forks
    /// off a bridge go with it, and a bridge landed on it, and nothing
    /// that only stands on the same island, land being what parts one
    /// bridge from another. The falling begins a beat after the blast
    /// and runs outward from the hole, along the bridge and out along
    /// each of its branches, by how far each plank's middle is from the
    /// one before it: slower than anyone runs as it sets out, and
    /// faster and faster until it is faster than they do
    /// ([`cascade_after`], since the night of 2026-11-15; at one pace,
    /// slower than a run, until then; and quicker since 2026-12-13, 1.6
    /// times a run at its fastest, as Hajun's sheet has it). Nothing is taken here: whoever
    /// asks dooms them ([`Nav::doom`]) and takes each at its time
    /// ([`Nav::crumble`]).
    pub fn cascade(&self, taken: &[(u8, u16, u16)]) -> Vec<((u8, u16, u16), f32)> {
        if taken.is_empty() {
            return Vec::new();
        }
        // Every plank that stands, and the ones the blast took, which the
        // falling sets out from: whose, which, and its two rungs.
        struct Plank {
            chain: usize,
            plank: usize,
            a: Vec2,
            b: Vec2,
            source: bool,
        }
        let mut planks: Vec<Plank> = Vec::new();
        for (chain, kept) in self.chains.iter().enumerate() {
            for (plank, pair) in kept.rungs.windows(2).enumerate() {
                let source = taken.contains(&(kept.seat, kept.id, plank as u16));
                if (kept.stands(plank) || source) && pair[0].distance(pair[1]) <= MOST_PLANK {
                    planks.push(Plank {
                        chain,
                        plank,
                        a: pair[0],
                        b: pair[1],
                        source,
                    });
                }
            }
        }
        let middle = |plank: &Plank| (plank.a + plank.b) * 0.5;
        let joined = |one: &Plank, other: &Plank| {
            (one.chain == other.chain && one.plank.abs_diff(other.plank) == 1) || planks_joined(one.a, one.b, other.a, other.b)
        };
        // Outward from the ones taken, the nearest first: how far along
        // the bridge each plank's middle is from the hole.
        let mut far = vec![f32::INFINITY; planks.len()];
        let mut settled = vec![false; planks.len()];
        let mut open = BinaryHeap::new();
        for (index, plank) in planks.iter().enumerate() {
            if plank.source {
                far[index] = 0.0;
                open.push(Open {
                    total: 0.0,
                    index: index as u32,
                });
            }
        }
        while let Some(Open { total, index }) = open.pop() {
            let index = index as usize;
            if settled[index] || total > far[index] {
                continue;
            }
            settled[index] = true;
            for other in 0..planks.len() {
                if settled[other] || !joined(&planks[index], &planks[other]) {
                    continue;
                }
                let reached = total + middle(&planks[index]).distance(middle(&planks[other]));
                if reached < far[other] {
                    far[other] = reached;
                    open.push(Open {
                        total: reached,
                        index: other as u32,
                    });
                }
            }
        }
        let mut falls: Vec<((u8, u16, u16), f32)> = planks
            .iter()
            .zip(&far)
            .filter(|(plank, far)| !plank.source && far.is_finite())
            .map(|(plank, far)| {
                let kept = &self.chains[plank.chain];
                ((kept.seat, kept.id, plank.plank as u16), cascade_after(*far))
            })
            .collect();
        falls.sort_by(|a, b| a.1.total_cmp(&b.1));
        falls
    }

    /// Dooms these planks, each to fall so many seconds from now, as
    /// [`Nav::cascade`] has them, by the doing of whoever is in the seat
    /// `by`: one doomed already keeps whichever time is the sooner. They
    /// stand, and are walked, until their time ([`Nav::crumble`]).
    pub fn doom(&mut self, falls: &[((u8, u16, u16), f32)], by: u8) {
        for &(plank, left) in falls {
            match self.doomed.iter_mut().find(|doomed| doomed.plank == plank) {
                Some(doomed) => {
                    if left < doomed.left {
                        doomed.left = left;
                        doomed.by = by;
                    }
                }
                None => self.doomed.push(Doomed { plank, left, by }),
            }
        }
        self.settle_doom();
    }

    /// Works out which squares are walked only for being on doomed
    /// planks, and when each stops being ground ([`Nav::doom_only`],
    /// [`Nav::doom_at`]), and which squares can be walked between with
    /// those left out ([`Nav::relabel`]): as planks are doomed, and as a
    /// plank is laid while any are.
    fn settle_doom(&mut self) {
        self.doom_touched = false;
        if self.doomed.is_empty() {
            self.doom_only = Vec::new();
            self.doom_at.clear();
            self.clock = 0.0;
            return;
        }
        let grid = self.grid.clone();
        let (width, height) = grid.size();
        // Every plank that stands: its two rungs, whether the bridge goes
        // on from each, and how long it has left if it is doomed.
        let mut standing: Vec<(Vec2, Vec2, (bool, bool), Option<f32>)> = Vec::new();
        for kept in &self.chains {
            for (plank, pair) in kept.rungs.windows(2).enumerate() {
                if !kept.stands(plank) || pair[0].distance(pair[1]) > MOST_PLANK {
                    continue;
                }
                let before = plank.checked_sub(1).is_some_and(|before| kept.stands(before));
                let name = (kept.seat, kept.id, plank as u16);
                let left = self.doomed.iter().find(|doomed| doomed.plank == name).map(|doomed| doomed.left);
                standing.push((pair[0], pair[1], (before, kept.stands(plank + 1)), left));
            }
        }
        // The squares each is walked along.
        let squares_of = |a: Vec2, b: Vec2, joined: (bool, bool), deck: &[bool]| -> Vec<usize> {
            let low = ((a.min(b) - DECK_HALF - grid.corner) / CELL).floor().max(Vec2::ZERO);
            let high = ((a.max(b) + DECK_HALF - grid.corner) / CELL).floor();
            if high.x < 0.0 || high.y < 0.0 {
                return Vec::new();
            }
            let (first, last) = (low.as_uvec2(), high.as_uvec2().min(bevy::math::UVec2::new(width as u32 - 1, height as u32 - 1)));
            let mut squares = Vec::new();
            for row in first.y..=last.y {
                for column in first.x..=last.x {
                    let index = row as usize * width + column as usize;
                    // (Land a body walks is walked whatever lies on it.)
                    if !deck[index] || grid.clear_index(index) {
                        continue;
                    }
                    let ashore = grid.flags[index] & GROUND != 0;
                    if on_the_plank(grid.centre_of(column as usize, row as usize), a, b, DECK_HALF, joined, ashore) {
                        squares.push(index);
                    }
                }
            }
            squares
        };
        let mut only = vec![false; grid.squares()];
        let mut at: HashMap<u32, f32> = HashMap::new();
        for &(a, b, joined, left) in &standing {
            let Some(left) = left else {
                continue;
            };
            for index in squares_of(a, b, joined, &self.deck) {
                only[index] = true;
                let when = at.entry(index as u32).or_insert(0.0);
                *when = when.max(self.clock + left);
            }
        }
        // One plank over a square that is staying, and the square stays.
        for &(a, b, joined, left) in &standing {
            if left.is_some() {
                continue;
            }
            for index in squares_of(a, b, joined, &self.deck) {
                if only[index] {
                    only[index] = false;
                    at.remove(&(index as u32));
                }
            }
        }
        self.doom_only = only;
        self.doom_at = at;
        self.relabel();
    }

    /// `dt` seconds on: every doomed plank whose time has come is gone,
    /// from under whoever stands on it ([`Nav::break_planks`]). Which
    /// they were, of those that stood until now.
    pub fn crumble(&mut self, dt: f32) -> Vec<Fallen> {
        if self.doomed.is_empty() {
            return Vec::new();
        }
        self.clock += dt;
        let mut due = Vec::new();
        self.doomed.retain_mut(|doomed| {
            doomed.left -= dt;
            if doomed.left <= 0.0 {
                due.push(*doomed);
            }
            doomed.left > 0.0
        });
        if due.is_empty() {
            return Vec::new();
        }
        let fallen: Vec<Fallen> = due
            .iter()
            .filter_map(|doomed| {
                let (seat, chain, plank) = doomed.plank;
                let kept = self.chains.iter().find(|kept| kept.seat == seat && kept.id == chain)?;
                let plank = usize::from(plank);
                kept.stands(plank).then(|| Fallen {
                    plank: doomed.plank,
                    a: kept.rungs[plank],
                    b: kept.rungs[plank + 1],
                    by: doomed.by,
                })
            })
            .collect();
        let planks: Vec<(u8, u16, u16)> = due.iter().map(|doomed| doomed.plank).collect();
        // Nothing that is walked between changes by it: these were out
        // of that from the moment they were doomed.
        self.take_planks(&planks, false);
        if self.doomed.is_empty() {
            self.settle_doom();
        }
        fallen
    }

    /// Whether any plank is doomed and has yet to fall.
    pub fn crumbling(&self) -> bool {
        !self.doomed.is_empty()
    }

    /// Every plank that is doomed and has yet to fall, as [`Nav::blast`]
    /// names one, with how long it has left, in seconds.
    pub fn doomed(&self) -> impl Iterator<Item = ((u8, u16, u16), f32)> + '_ {
        self.doomed.iter().map(|doomed| (doomed.plank, doomed.left))
    }

    /// How long the ground `at` has left, in seconds, if it is a bridge's
    /// that a blast has doomed: until the last of the planks under it
    /// falls. `None` on land, on a plank that is staying, and over the
    /// void.
    pub fn falls_in(&self, at: Vec2) -> Option<f32> {
        if self.doomed.is_empty() || self.grid.height(at).is_some() {
            return None;
        }
        let mut longest: Option<f32> = None;
        for kept in &self.chains {
            for (plank, pair) in kept.rungs.windows(2).enumerate() {
                if !kept.stands(plank) || pair[0].distance(pair[1]) > MOST_PLANK {
                    continue;
                }
                let before = plank.checked_sub(1).is_some_and(|before| kept.stands(before));
                if !on_the_plank(at, pair[0], pair[1], PLANK_HALF_WIDTH, (before, kept.stands(plank + 1)), false) {
                    continue;
                }
                let name = (kept.seat, kept.id, plank as u16);
                // One plank under it that is staying, and it stays.
                let left = self.doomed.iter().find(|doomed| doomed.plank == name)?.left;
                longest = Some(longest.map_or(left, |longest| longest.max(left)));
            }
        }
        longest
    }

    /// Whether the square numbered `index` is walked and is staying: land,
    /// or along a plank that no blast has doomed.
    fn stays(&self, index: usize) -> bool {
        self.walkable(index) && !self.doom_only.get(index).copied().unwrap_or(false)
    }

    /// Whether a body's middle may be `at` and the ground there is
    /// staying: not a bridge's that a blast has doomed.
    pub fn stays_at(&self, at: Vec2) -> bool {
        self.grid.index(at).is_some_and(|index| self.stays(index))
    }

    /// The way off a bridge that is coming down, for whoever stands at
    /// `from` on doomed planks and goes at `speed`, in metres a second:
    /// the shortest way over planks that will still be there as they come
    /// to each, with `spare` seconds in hand, to ground that is staying,
    /// as the places to walk through, the last of them on that ground.
    /// `None` from ground that is staying already, or with no such way:
    /// the falling has got between them and everything that stays, or
    /// will have before they are past it.
    pub fn escape(&self, from: Vec2, speed: f32, spare: f32) -> Option<Vec<Vec2>> {
        if self.doom_only.is_empty() || speed <= 0.0 {
            return None;
        }
        let start = self.foothold(from)?;
        if !self.doom_only[start] {
            return None;
        }
        // Outward from where they stand, the nearest first, over doomed
        // squares that will outlast the walk to them, until one that
        // stays is come to.
        let mut reached: HashMap<usize, (f32, usize)> = HashMap::new();
        let mut open = BinaryHeap::new();
        reached.insert(start, (0.0, start));
        open.push(Open {
            total: 0.0,
            index: start as u32,
        });
        let mut goal = None;
        while let Some(Open { total, index }) = open.pop() {
            let index = index as usize;
            if reached.get(&index).is_some_and(|(cost, _)| total > *cost) {
                continue;
            }
            if !self.doom_only[index] {
                goal = Some(index);
                break;
            }
            for (next, step) in self.steps(index) {
                let cost = total + step;
                if self.doom_only[next] {
                    let left = self.doom_at.get(&(next as u32)).map_or(0.0, |when| when - self.clock);
                    if left < cost / speed + spare {
                        continue;
                    }
                }
                if reached.get(&next).is_none_or(|(known, _)| cost < *known) {
                    reached.insert(next, (cost, index));
                    open.push(Open {
                        total: cost,
                        index: next as u32,
                    });
                }
            }
        }
        let mut cells = vec![goal?];
        while *cells.last()? != start {
            cells.push(reached.get(cells.last()?)?.1);
        }
        cells.reverse();
        let mut points: Vec<Vec2> = cells.into_iter().map(|index| self.grid.centre(index)).collect();
        if self.walkable_at(from) {
            points.insert(0, from);
        }
        Some(self.straighten(points))
    }

    /// Every hole a blast has left in a bridge, as they stand: each run of
    /// planks gone one after another, of one bridge, between rungs that
    /// have come. A hole laid across since, by planks of another bridge,
    /// is still one here: whoever asks sees whether its two sides can be
    /// walked between ([`Nav::crossing`]).
    pub fn gaps(&self) -> &[Gap] {
        &self.gaps
    }

    /// Works out the holes again ([`Nav::gaps`]).
    fn find_gaps(&mut self) {
        let mut gaps = Vec::new();
        for kept in &self.chains {
            let planks = kept.rungs.len().saturating_sub(1);
            let gone = |plank: usize| kept.gone.get(plank).copied().unwrap_or(false);
            let mut plank = 0;
            while plank < planks {
                if !gone(plank) {
                    plank += 1;
                    continue;
                }
                let first = plank;
                while plank < planks && gone(plank) {
                    plank += 1;
                }
                // Planks `first` up to `plank` are gone: between the rung
                // numbered `first` and the one numbered `plank`.
                let (a, b) = (kept.rungs[first], kept.rungs[plank]);
                let across = (b - a).normalize_or_zero();
                // A step back along what stands on each side: toward the
                // rung before, or after; at the bridge's own end, straight
                // back from the hole, onto whatever the bridge left or
                // came to.
                let back = |end: Vec2, beyond: Option<Vec2>, away: Vec2| {
                    let way = beyond.map_or(away, |beyond| (beyond - end).normalize_or(away));
                    end + way * GAP_STEP_BACK
                };
                gaps.push(Gap {
                    a,
                    b,
                    a_in: back(a, first.checked_sub(1).map(|before| kept.rungs[before]), -across),
                    b_in: back(b, kept.rungs.get(plank + 1).copied(), across),
                });
            }
        }
        self.gaps = gaps;
    }

    /// A gap to get over on the way from `here` to `to`, where there is
    /// no walking from the one to the other: a hole in a bridge, or one
    /// of the map's own jumps ([`Nav::hops`], since 2026-12-14), no
    /// further across than `most`, whose one side can be walked to from
    /// `here` and whose other side can be walked from to `to`, turned so
    /// that `a` is the side `here` is on; the shortest way round by it,
    /// if there are several. None if they can be walked between already,
    /// or no one gap lies between them.
    ///
    /// On a map with jumps of its own between any two pieces of its land
    /// (the volcano, since later on 2026-12-14), where no one gap has
    /// `to` walked to from its far side, the first of several, each as
    /// near across, the rest of them the map's own jumps: of the
    /// shortest such way, no more of them than [`GAPS_ON_A_WAY`]
    /// ([`Nav::crossing_far`]). From its middle's pieces to the island in
    /// its lava is two jumps and more, by a pillar.
    pub fn crossing(&self, here: Vec2, to: Vec2, most: f32) -> Option<Gap> {
        self.crossing_over(self.gaps.iter().chain(&self.hops), here, to, most).or_else(|| self.crossing_far(here, to, most))
    }

    /// The first gap of the shortest way from `here` to `to` that goes
    /// over several, one after another ([`Nav::crossing`]): a hole in a
    /// bridge or one of the map's own jumps first, and the map's own
    /// after it. None on a map without jumps between any two pieces of
    /// its land, or where they are walked between.
    fn crossing_far(&self, here: Vec2, to: Vec2, most: f32) -> Option<Gap> {
        self.grid.layout().leaps?;
        let (from, goal) = (self.piece(self.label[self.foothold(here)?]), self.piece(self.label[self.foothold(to)?]));
        if from == goal {
            return None;
        }
        let piece_at = |at: Vec2| self.foothold(at).map(|index| self.piece(self.label[index]));
        // Every gap there is, both ways, with the pieces of land at its
        // two ends: the holes first.
        let holes = self.gaps.len() * 2;
        let gaps: Vec<(Gap, u16, u16)> = self
            .gaps
            .iter()
            .chain(&self.hops)
            .flat_map(|gap| [*gap, gap.turned()])
            .filter_map(|gap| Some((gap, piece_at(gap.a_in)?, piece_at(gap.b_in)?)))
            .collect();
        let fit = |index: usize| {
            let (gap, a, b) = &gaps[index];
            gap.length() <= most && a != b
        };
        // How far it is to `to` from the far side of each, over as few
        // more as lie on the way: none where there is no way on.
        let mut onward: Vec<Option<f32>> = (0..gaps.len()).map(|index| (fit(index) && gaps[index].2 == goal).then(|| gaps[index].0.b_in.distance(to))).collect();
        for _ in 1..GAPS_ON_A_WAY {
            let before = onward.clone();
            for first in (0..gaps.len()).filter(|&first| fit(first)) {
                for next in holes.min(gaps.len())..gaps.len() {
                    let Some(rest) = before[next] else {
                        continue;
                    };
                    if gaps[first].2 != gaps[next].1 || first == next {
                        continue;
                    }
                    let far = gaps[first].0.b_in.distance(gaps[next].0.a_in) + gaps[next].0.length() + rest;
                    if onward[first].is_none_or(|least| far < least) {
                        onward[first] = Some(far);
                    }
                }
            }
            if onward == before {
                break;
            }
        }
        (0..gaps.len())
            .filter(|&index| gaps[index].1 == from)
            .filter_map(|index| Some((here.distance(gaps[index].0.a_in) + gaps[index].0.length() + onward[index]?, index)))
            .min_by(|one, other| one.0.total_cmp(&other.0))
            .map(|(_, index)| gaps[index].0)
    }

    /// A hole a blast has left in a bridge on the way from `here` to `to`,
    /// as [`Nav::crossing`] finds one, but never the map's own jumps: what
    /// there is to mend ([`Nav::hops`]).
    pub fn hole(&self, here: Vec2, to: Vec2, most: f32) -> Option<Gap> {
        self.crossing_over(self.gaps.iter(), here, to, most)
    }

    /// Of `gaps`, the one [`Nav::crossing`] would take.
    fn crossing_over<'a>(&self, gaps: impl Iterator<Item = &'a Gap>, here: Vec2, to: Vec2, most: f32) -> Option<Gap> {
        if (self.gaps.is_empty() && self.hops.is_empty()) || self.connected(here, to) {
            return None;
        }
        gaps.flat_map(|gap| [*gap, gap.turned()])
            .filter(|gap| gap.length() <= most)
            .filter(|gap| !self.connected(gap.a_in, gap.b_in))
            .filter(|gap| self.connected(here, gap.a_in) && self.connected(gap.b_in, to))
            .min_by(|one, other| {
                let far = |gap: &Gap| here.distance(gap.a_in) + gap.length() + gap.b_in.distance(to);
                far(one).total_cmp(&far(other))
            })
    }

    /// A jump straight from `here` toward `there` over a stretch of the
    /// void: where the ground ends on the way, and where to come down
    /// past it, a little in from where the ground begins again. None if
    /// the ground does not end between them, if the void is further
    /// across than `most`, or if there is no ground to come down on with
    /// room to stand. How a bot gets at someone on the bridge beside its
    /// own, or across a hole (Hajun, 2026-11-13: "i jump across to the
    /// other bridge, and instead of the ai also jumping across, it goes
    /// all the way back to the island").
    pub fn leap(&self, here: Vec2, there: Vec2, most: f32) -> Option<(Vec2, Vec2)> {
        const STEP: f32 = 0.2;
        const ROOM: f32 = 0.9;
        let whole = here.distance(there);
        if whole < 1.0 || self.ground(here).is_none() {
            return None;
        }
        let way = (there - here) / whole;
        let steps = (whole / STEP).ceil() as usize;
        let at = |step: usize| here + way * (step as f32 * STEP).min(whole);
        // The last of the ground on this side, and the first of it on the
        // other.
        let off = (1..=steps).find(|&step| self.ground(at(step)).is_none())?;
        let on = (off + 1..=steps).find(|&step| self.ground(at(step)).is_some())?;
        let (edge, shore) = (at(off - 1), at(on));
        if edge.distance(shore) > most {
            return None;
        }
        // Room to come down: ground on past where it begins again, and
        // that far in from its edge wherever `there` is. (Until 2026-11-14
        // no further than `there` itself: with someone standing on the
        // very edge, the place to come down was the edge, with no room at
        // all.)
        let down = shore + way * ROOM;
        let room = (0..=4).all(|step| self.ground(shore.lerp(down, step as f32 / 4.0)).is_some());
        room.then_some((edge, down))
    }

    /// Marks the squares along the plank from `a` to `b` as walkable, and
    /// joins whatever pieces they lie between: whether it was a plank.
    /// `joined`, the plank before it stands, and the bridge bends, if it
    /// bends, about the rung at `a` ([`on_the_plank`]); the rung at `b` is
    /// the bridge's end until the next plank comes.
    fn lay_deck(&mut self, a: Vec2, b: Vec2, joined: bool) -> bool {
        if a.distance(b) > MOST_PLANK {
            return false;
        }
        let grid = self.grid.clone();
        let low = ((a.min(b) - DECK_HALF - grid.corner) / CELL).floor().max(Vec2::ZERO);
        let high = ((a.max(b) + DECK_HALF - grid.corner) / CELL).floor();
        let (width, height) = grid.size();
        let (first, last) = (low.as_uvec2(), high.as_uvec2().min(bevy::math::UVec2::new(width as u32 - 1, height as u32 - 1)));
        if high.x < 0.0 || high.y < 0.0 {
            return true;
        }
        // The squares it makes walkable that were not.
        let mut fresh = Vec::new();
        for row in first.y..=last.y {
            for column in first.x..=last.x {
                let at = grid.centre_of(column as usize, row as usize);
                let index = row as usize * width + column as usize;
                let ashore = grid.flags[index] & GROUND != 0;
                if !self.deck[index] && on_the_plank(at, a, b, DECK_HALF, (joined, false), ashore) {
                    if !grid.clear_index(index) {
                        fresh.push(index);
                    }
                    self.deck[index] = true;
                } else if self.doom_only.get(index).copied().unwrap_or(false)
                    && on_the_plank(at, a, b, DECK_HALF, (joined, false), ashore)
                {
                    self.doom_touched = true;
                }
            }
        }
        // Each is part of whatever is walked beside it, which it joins
        // into one piece; with nothing beside it, a piece of its own. (A
        // step cornerwise needs both squares beside the corner, so the
        // four beside a square are all that joining goes by.)
        for index in fresh {
            let (column, row) = ((index % width) as i32, (index / width) as i32);
            let mut mine = 0u16;
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (c, r) = (column + dc, row + dr);
                if c < 0 || r < 0 || c as usize >= width || r as usize >= height {
                    continue;
                }
                let beside = self.piece(self.label[r as usize * width + c as usize]);
                if beside == 0 || beside == mine {
                    continue;
                }
                if mine == 0 {
                    mine = beside;
                } else {
                    let (kept, gone) = (mine.min(beside), mine.max(beside));
                    self.joined_to[usize::from(gone)] = kept;
                    mine = kept;
                }
            }
            if mine == 0 {
                // Out of numbers, after tens of thousands of planks laid
                // apart from everything: all of it gone over afresh.
                if self.joined_to.len() >= usize::from(u16::MAX) {
                    self.relabel();
                    return true;
                }
                mine = self.joined_to.len() as u16;
                self.joined_to.push(mine);
            }
            self.label[index] = mine;
        }
        true
    }

    /// The piece that the piece numbered `label` is part of now, pieces
    /// having been joined by planks since it was numbered; 0 for none.
    fn piece(&self, label: u16) -> u16 {
        let mut piece = label;
        while let Some(&next) = self.joined_to.get(usize::from(piece)) {
            if next == piece {
                break;
            }
            piece = next;
        }
        piece
    }

    fn walkable(&self, index: usize) -> bool {
        self.deck[index] || self.grid.clear_index(index)
    }

    /// Whether a body's middle may be `at`: on land it can walk, or along
    /// the middle of a plank.
    pub fn walkable_at(&self, at: Vec2) -> bool {
        self.grid.index(at).is_some_and(|index| self.walkable(index))
    }

    /// Whether `at` is over a plank: within its width of one's middle
    /// line, between its rungs, or in the corner of a bend between two
    /// planks ([`on_the_plank`]).
    ///
    /// Asked several times a frame of every body there is ([`Nav::ground`]
    /// asks it), so it is not every plank of every bridge that is looked
    /// at each time, as it was until 2026-11-15, when the computer's
    /// players began to be out on their bridges most of a game and a
    /// frame of one cost six times what it had: nowhere near a bridge's
    /// deck there is no plank to be over ([`Nav::by_a_deck`]), and by one,
    /// only the planks whose first rung is within a plank's length and
    /// width of `at` are worked out.
    pub fn on_plank(&self, at: Vec2) -> bool {
        if !self.by_a_deck(at) {
            return false;
        }
        let near = (MOST_PLANK + PLANK_HALF_WIDTH + 0.1).powi(2);
        self.chains.iter().any(|kept| {
            kept.rungs.windows(2).enumerate().any(|(plank, pair)| {
                pair[0].distance_squared(at) <= near
                    && kept.stands(plank)
                    && pair[0].distance(pair[1]) <= MOST_PLANK
                    && on_the_plank(
                        at,
                        pair[0],
                        pair[1],
                        PLANK_HALF_WIDTH,
                        (plank.checked_sub(1).is_some_and(|before| kept.stands(before)), kept.stands(plank + 1)),
                        false,
                    )
            })
        })
    }

    /// Whether any square within three of the one `at` is in is part of a
    /// bridge's deck ([`Nav::deck`]): if none is, `at` is over no plank. A
    /// plank reaches [`PLANK_HALF_WIDTH`] either side of its middle line
    /// and its deck [`DECK_HALF`], a body's width less, so whatever is
    /// over a plank is within a square or two of a square of its deck.
    fn by_a_deck(&self, at: Vec2) -> bool {
        const ROUND: i64 = 3;
        let (width, height) = self.grid.size();
        let square = ((at - self.grid.corner) / CELL).floor();
        let (column, row) = (square.x as i64, square.y as i64);
        (row - ROUND..=row + ROUND).any(|r| {
            r >= 0
                && (r as usize) < height
                && (column - ROUND..=column + ROUND).any(|c| c >= 0 && (c as usize) < width && self.deck[r as usize * width + c as usize])
        })
    }

    /// How high the ground `at` is, if there is any: a plank's top, or the
    /// land's floor, whichever is higher. `None` over the void.
    ///
    /// And a plank's top where a bridge comes to the land, on whatever of
    /// the bridge's own squares by the shore the plank does not quite
    /// cover ([`Nav::doorstep`]): a plank is square across its end and a
    /// shore is not, so that a bridge meeting the land at a slant leaves
    /// a sliver of nothing between one corner of its last plank and the
    /// land's edge, which the game's `bridge` draws the plank across.
    /// Until 2026-11-14 a body walking that side of the bridge stopped at
    /// the sliver, a hand from the land, with every square before it one
    /// it was told it could walk.
    pub fn ground(&self, at: Vec2) -> Option<f32> {
        let land = self.grid.height(at);
        if self.on_plank(at) {
            return Some(land.map_or(PLANK_TOP, |land| land.max(PLANK_TOP)));
        }
        land.or_else(|| self.doorstep(at).then_some(PLANK_TOP))
    }

    /// Whether `at` is on a bridge's doorstep: in a square of a bridge's
    /// deck with land in one of the squares round it.
    fn doorstep(&self, at: Vec2) -> bool {
        let Some(index) = self.grid.index(at).filter(|&index| self.deck[index]) else {
            return false;
        };
        let (width, height) = self.grid.size();
        let (column, row) = ((index % width) as i64, (index / width) as i64);
        (-1..=1).any(|down| {
            (-1..=1).any(|across| {
                let (c, r) = (column + across, row + down);
                c >= 0
                    && r >= 0
                    && (c as usize) < width
                    && (r as usize) < height
                    && self.grid.flags[r as usize * width + c as usize] & GROUND != 0
            })
        })
    }

    /// The numbers of the squares round the one numbered `index` that a
    /// body walking from it can step to, and how far each is: the four
    /// beside it, and each of the four cornerwise if both squares beside
    /// that corner can be walked too, so that no corner is cut.
    fn steps(&self, index: usize) -> impl Iterator<Item = (usize, f32)> + '_ {
        self.steps_by(index, false)
    }

    /// [`Nav::steps`]; and, `staying`, only to squares that are staying
    /// ([`Nav::stays`]): what a way is found over, and what is walked
    /// between, while a bridge is coming down.
    fn steps_by(&self, index: usize, staying: bool) -> impl Iterator<Item = (usize, f32)> + '_ {
        let walked = move |index: usize| if staying { self.stays(index) } else { self.walkable(index) };
        let (width, height) = self.grid.size();
        let (column, row) = ((index % width) as i32, (index / width) as i32);
        const ROUND: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
        ROUND.into_iter().filter_map(move |(dc, dr)| {
            let (c, r) = (column + dc, row + dr);
            if c < 0 || r < 0 || c as usize >= width || r as usize >= height {
                return None;
            }
            let next = r as usize * width + c as usize;
            if !walked(next) {
                return None;
            }
            if dc != 0 && dr != 0 {
                let beside = (row as usize * width + c as usize, r as usize * width + column as usize);
                if !walked(beside.0) || !walked(beside.1) {
                    return None;
                }
                return Some((next, CELL * std::f32::consts::SQRT_2));
            }
            Some((next, CELL))
        })
    }

    /// Works out afresh which squares can be walked between
    /// ([`Nav::label`]), every square of the map gone over: as the map is
    /// first read. After that each plank joins what it joins as it is laid
    /// ([`Nav::lay_deck`]).
    fn relabel(&mut self) {
        let squares = self.grid.squares();
        let mut label = vec![0u16; squares];
        let mut next = 1u16;
        let mut stack = Vec::new();
        for seed in 0..squares {
            // (A square that is only a doomed bridge's is part of no
            // piece, [`Nav::doom_only`].)
            if label[seed] != 0 || !self.stays(seed) {
                continue;
            }
            label[seed] = next;
            stack.push(seed);
            while let Some(index) = stack.pop() {
                for (beside, _) in self.steps_by(index, true) {
                    if label[beside] == 0 {
                        label[beside] = next;
                        stack.push(beside);
                    }
                }
            }
            next = next.saturating_add(1);
        }
        self.label = label;
        self.joined_to = (0..next).collect();
    }

    /// The square to walk on nearest `at`, no further than [`BESIDE`].
    fn foothold(&self, at: Vec2) -> Option<usize> {
        self.grid.nearest(at, BESIDE, |index| self.walkable(index))
    }

    /// The place to walk on nearest `at`, no further than [`BESIDE`]: the
    /// middle of its square, or `at` itself if it can be walked.
    pub fn nearest_walkable(&self, at: Vec2) -> Option<Vec2> {
        if self.walkable_at(at) {
            return Some(at);
        }
        self.foothold(at).map(|index| self.grid.centre(index))
    }

    /// The place to walk on nearest `at`, no further than `within`: what
    /// someone knocked off an edge steers back for, in the air. **One
    /// with ground under it**: the squares walked along a plank reach
    /// round its end, half a body's width or so past where the plank
    /// itself stops ([`Nav::lay_deck`] goes by how far a square is from
    /// the plank's middle line, its ends included), and one of those, at
    /// the edge of a hole a blast has left, is over the void. Until
    /// 2026-11-14 a bot in the air there steered for the middle of just
    /// such a square, the one it was in, to and fro about it, and fell.
    pub fn nearest_walkable_within(&self, at: Vec2, within: f32) -> Option<Vec2> {
        self.grid
            .nearest(at, within, |index| {
                self.walkable(index) && (self.grid.clear_index(index) || self.ground(self.grid.centre(index)).is_some())
            })
            .map(|index| self.grid.centre(index))
    }

    /// Whether there is a way to walk from `a` to `b`, over land and
    /// planks.
    pub fn connected(&self, a: Vec2, b: Vec2) -> bool {
        match (self.foothold(a), self.foothold(b)) {
            (Some(a), Some(b)) => self.piece(self.label[a]) == self.piece(self.label[b]),
            _ => false,
        }
    }

    /// Whether the lands `a` and `b` have been joined: by one bridge, or
    /// by several through other land; or, since 2026-12-14, so and by one
    /// of the map's own jumps on the way ([`Nav::hops`]: each of the
    /// town's stone steps and the island in the void are joined as they
    /// are, and so is the island to whatever a step is bridged to). On a
    /// map with jumps of its own between any two pieces of its land (the
    /// volcano, since later that day), by as many of them one after
    /// another as it takes: its middle's eight pieces, its pillars and
    /// the island in its lava are all joined as the map stands.
    pub fn joined(&self, a: Region, b: Region) -> bool {
        if a == b {
            return true;
        }
        let (a, b) = (self.heart(a), self.heart(b));
        if self.connected(a, b) {
            return true;
        }
        if self.grid.layout().leaps.is_none() {
            return self.hops.iter().flat_map(|hop| [*hop, hop.turned()]).any(|hop| self.connected(a, hop.a_in) && self.connected(hop.b_in, b));
        }
        let piece_at = |at: Vec2| self.foothold(at).map(|index| self.piece(self.label[index]));
        let (Some(from), Some(goal)) = (piece_at(a), piece_at(b)) else {
            return false;
        };
        let hops: Vec<(u16, u16)> = self.hops.iter().filter_map(|hop| Some((piece_at(hop.a_in)?, piece_at(hop.b_in)?))).collect();
        let mut reached = vec![from];
        let mut next = 0;
        while let Some(&at) = reached.get(next) {
            next += 1;
            for &(one, other) in &hops {
                let over = if one == at {
                    other
                } else if other == at {
                    one
                } else {
                    continue;
                };
                if over == goal {
                    return true;
                }
                if !reached.contains(&over) {
                    reached.push(over);
                }
            }
        }
        false
    }

    /// Whether the lands `a` and `b` are joined by what can be walked,
    /// with none of the map's own jumps on the way ([`Nav::joined`]): a
    /// bridge, or several through other land. Of a land that is in
    /// pieces as the map stands (the volcano's middle), any piece of it.
    pub fn walked_between(&self, a: Region, b: Region) -> bool {
        if a == b {
            return true;
        }
        let pieces = |region: Region| region.slot().map_or(&[][..], |slot| &self.parts[slot][..]).iter().map(|&square| self.piece(self.label[square]));
        pieces(a).any(|one| pieces(b).any(|other| one == other))
    }

    /// How many pieces the land `region` is in as the map stands, none
    /// walked to from another ([`Nav::walked_between`]): one, but the
    /// volcano's middle, eight.
    pub fn pieces_of(&self, region: Region) -> usize {
        region.slot().map_or(0, |slot| self.parts[slot].len())
    }

    /// Somewhere to stand on the land `region`: the place a body can walk
    /// that is nearest its middle (for the middle of the map, whose own
    /// middle is the pond, on the path round that).
    pub fn heart(&self, region: Region) -> Vec2 {
        region
            .slot()
            .and_then(|slot| self.hearts[slot])
            .map_or_else(|| self.grid.land(region), |index| self.grid.centre(index))
    }

    /// Whether a body can walk the straight line from `a` to `b`: every
    /// square it crosses is land it can walk or along a plank, and where
    /// it goes through the very corner between four squares, both of the
    /// two beside its way are, so that no corner is cut. Square by square,
    /// along the line (until 2026-11-14 it was looked at every 0.2 m,
    /// which a corner cut by less than that slipped between: a way
    /// straightened across such a corner was one a body stopped on).
    pub fn line(&self, a: Vec2, b: Vec2) -> bool {
        let (width, height) = self.grid.size();
        let walkable = |column: i64, row: i64| {
            column >= 0
                && row >= 0
                && (column as usize) < width
                && (row as usize) < height
                && self.walkable(row as usize * width + column as usize)
        };
        // In squares, from the grid's corner: a point's square is its
        // floor, as [`Grid::index`] has it.
        let (from, to) = ((a - self.grid.corner) / CELL, (b - self.grid.corner) / CELL);
        let (mut column, mut row) = (from.x.floor() as i64, from.y.floor() as i64);
        let last = (to.x.floor() as i64, to.y.floor() as i64);
        if !walkable(column, row) || !walkable(last.0, last.1) {
            return false;
        }
        let way = to - from;
        let (step_x, step_y) = (if way.x > 0.0 { 1 } else { -1 }, if way.y > 0.0 { 1 } else { -1 });
        // How far along the line, from 0 at `a` to 1 at `b`, it crosses
        // the next side of a square, across and down, and how far it is
        // from one such side to the next.
        let first = |at: f32, way: f32, square: i64| {
            if way > 0.0 {
                ((square + 1) as f32 - at) / way
            } else if way < 0.0 {
                (square as f32 - at) / way
            } else {
                f32::INFINITY
            }
        };
        let (mut cross_x, mut cross_y) = (first(from.x, way.x, column), first(from.y, way.y, row));
        let (apart_x, apart_y) = (1.0 / way.x.abs(), 1.0 / way.y.abs());
        // No more squares than the line can cross, whatever the numbers
        // come to.
        for _ in 0..(last.0 - column).abs() + (last.1 - row).abs() + 4 {
            if cross_x.min(cross_y) > 1.0 {
                break;
            }
            if (cross_x - cross_y).abs() < 1e-5 {
                if !walkable(column + step_x, row) || !walkable(column, row + step_y) {
                    return false;
                }
                column += step_x;
                row += step_y;
                cross_x += apart_x;
                cross_y += apart_y;
            } else if cross_x < cross_y {
                column += step_x;
                cross_x += apart_x;
            } else {
                row += step_y;
                cross_y += apart_y;
            }
            if !walkable(column, row) {
                return false;
            }
        }
        true
    }

    /// A way to walk from `from` to `to`, over land and planks, as the
    /// points to walk to in turn, the last of them `to` itself or as near
    /// it as can be walked; or `None` if there is no way. A short one
    /// over the squares (A*, [`GREED`]), with every point of it that can
    /// be walked straight past left out.
    pub fn path(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        self.path_weighing(from, to, GREED)
    }

    /// [`Nav::path`], weighing what is left of a way `greed` times what
    /// is done of it.
    fn path_weighing(&self, from: Vec2, to: Vec2, greed: f32) -> Option<Vec<Vec2>> {
        let (start, goal) = (self.foothold(from)?, self.foothold(to)?);
        if self.piece(self.label[start]) != self.piece(self.label[goal]) {
            return None;
        }
        let (width, _) = self.grid.size();
        let place = |index: usize| ((index % width) as f32, (index / width) as f32);
        let (gx, gy) = place(goal);
        // As the crow flies over the squares, straight and cornerwise.
        let guess = |index: usize| {
            let (x, y) = place(index);
            let (dx, dy) = ((x - gx).abs(), (y - gy).abs());
            (dx.max(dy) + (std::f32::consts::SQRT_2 - 1.0) * dx.min(dy)) * CELL * greed
        };
        let cells = with_scratch(self.grid.squares(), |scratch| {
            let mut open = BinaryHeap::new();
            scratch.reach(start, 0.0, start as u32);
            open.push(Open {
                total: guess(start),
                index: start as u32,
            });
            while let Some(Open { index, .. }) = open.pop() {
                let index = index as usize;
                if index == goal {
                    break;
                }
                // Gone on from once, a square is done with: an older,
                // dearer way to it left in the heap is passed over.
                if !scratch.close(index) {
                    continue;
                }
                let so_far = scratch.cost[index];
                // (Never over a bridge that is coming down.)
                for (next, step) in self.steps_by(index, true) {
                    let cost = so_far + step;
                    if scratch.reach(next, cost, index as u32) {
                        open.push(Open {
                            total: cost + guess(next),
                            index: next as u32,
                        });
                    }
                }
            }
            if !scratch.seen(goal) {
                return None;
            }
            let mut cells = vec![goal];
            while *cells.last()? != start {
                cells.push(scratch.from[*cells.last()?] as usize);
            }
            cells.reverse();
            Some(cells)
        })?;
        let mut points: Vec<Vec2> = cells.into_iter().map(|index| self.grid.centre(index)).collect();
        // From where it is asked from and to where it is asked for, if
        // those can be walked.
        if self.walkable_at(from) {
            points.insert(0, from);
        }
        if self.walkable_at(to) {
            points.push(to);
        }
        Some(self.straighten(points))
    }

    /// `points` with every one left out that can be walked straight past:
    /// from each kept, the furthest ahead that a straight walk reaches, no
    /// further off than a while's walk.
    fn straighten(&self, points: Vec<Vec2>) -> Vec<Vec2> {
        const AHEAD: f32 = 40.0;
        let mut kept = Vec::new();
        let mut at = 0;
        while at + 1 < points.len() {
            // The furthest first: on open ground that is the one, and the
            // rest are never tried.
            let reach = (at + 2..points.len())
                .take_while(|&further| points[at].distance(points[further]) <= AHEAD)
                .last()
                .unwrap_or(at + 1);
            let next = (at + 2..=reach)
                .rev()
                .find(|&further| self.line(points[at], points[further]))
                .unwrap_or(at + 1);
            kept.push(points[next]);
            at = next;
        }
        if kept.is_empty()
            && let Some(&only) = points.last()
        {
            kept.push(only);
        }
        kept
    }
}

/// How much a search for a way weighs what is left of it over what is done
/// of it ([`Nav::path`]): at 1 it finds the shortest way over the squares,
/// having tried everything nearer; over 1 it goes for the far end sooner,
/// and the way it finds may be that many times the shortest at the most,
/// before it is straightened. At 2, measured on the map on a laptop
/// (2026-11-12, `timing_of_the_arena_s_map`): from a team's island round
/// the pond to the far side of the middle, 0.09 ms where 1 took 2.1, and
/// to the island across the map 0.35 ms where 1 took 4.8, the ways found,
/// once straightened, a metre longer in 274 and 3.6 m shorter in 161. On a
/// phone, where a game played offline finds its bots' ways between two
/// frames 8 ms apart, that is the difference between a frame late and
/// not.
const GREED: f32 = 2.0;

/// Whether `at` is on the plank from `a` to `b`, taken to reach `half`
/// either side of its middle line: between its two rungs; or past one of
/// them, no further than `half` from it, where the bridge goes on from
/// that rung (`joined`, the rung at `a` and the one at `b`: the corner of
/// a bend, which two planks square across their ends would leave open on
/// its outer side, and the game's `bridge` mitres) or where there is land
/// under `at` (`ashore`: a bridge's doorstep, over the land's rim).
/// **Past a rung where the bridge ends over the void there is nothing**:
/// until 2026-11-14 a plank was round at both ends as far as walking it
/// went, and the ends of two bridges within two metres of each other,
/// with nothing between them, were ground that had been joined: a bot
/// mending a hole left its last plank unlaid and then walked at the gap.
fn on_the_plank(at: Vec2, a: Vec2, b: Vec2, half: f32, joined: (bool, bool), ashore: bool) -> bool {
    let along = b - a;
    let length = along.length();
    if length < 1e-4 {
        return false;
    }
    let way = along / length;
    let off = at - a;
    let far = off.dot(way);
    if (-0.05..=length + 0.05).contains(&far) {
        return off.perp_dot(way).abs() <= half;
    }
    let (rung, joined) = if far < 0.0 { (a, joined.0) } else { (b, joined.1) };
    (joined || ashore) && at.distance(rung) <= half
}

/// A square a search has come to and not yet gone on from, and what the
/// whole way through it comes to at the least.
struct Open {
    total: f32,
    index: u32,
}

impl PartialEq for Open {
    fn eq(&self, other: &Self) -> bool {
        self.total == other.total && self.index == other.index
    }
}

impl Eq for Open {}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Open {
    // The least first, out of a heap that gives the greatest.
    fn cmp(&self, other: &Self) -> Ordering {
        other.total.total_cmp(&self.total).then_with(|| other.index.cmp(&self.index))
    }
}

/// What a search keeps of each square, kept from one search to the next so
/// that none of it is made again: which search last came to the square,
/// which last went on from it, what the way to it cost, and which square
/// it came from.
#[derive(Default)]
struct Scratch {
    round: u32,
    stamp: Vec<u32>,
    closed: Vec<u32>,
    cost: Vec<f32>,
    from: Vec<u32>,
}

impl Scratch {
    fn begin(&mut self, squares: usize) {
        if self.stamp.len() != squares {
            self.stamp = vec![0; squares];
            self.closed = vec![0; squares];
            self.cost = vec![0.0; squares];
            self.from = vec![0; squares];
            self.round = 0;
            #[cfg(test)]
            MADE.with(|made| made.set(made.get() + 1));
        }
        self.round += 1;
    }

    fn seen(&self, index: usize) -> bool {
        self.stamp[index] == self.round
    }

    /// The search goes on from the square numbered `index`: whether it
    /// had not already.
    fn close(&mut self, index: usize) -> bool {
        if self.closed[index] == self.round {
            return false;
        }
        self.closed[index] = self.round;
        true
    }

    /// Comes to the square numbered `index` at `cost` from the one
    /// numbered `from`: whether that is the cheapest way to it yet, the
    /// search not having gone on from it already.
    fn reach(&mut self, index: usize, cost: f32, from: u32) -> bool {
        if self.closed[index] == self.round || (self.seen(index) && self.cost[index] <= cost) {
            return false;
        }
        self.stamp[index] = self.round;
        self.cost[index] = cost;
        self.from[index] = from;
        true
    }
}

/// How many sizes of grid a thread keeps a search's scratch for at once
/// ([`with_scratch`]): one to each map a server plays its games on, Bridge
/// Wars' and Bridge Race's and room to spare.
const GRIDS_KEPT: usize = 4;

thread_local! {
    /// What the searches on this thread keep, one to each size of grid they
    /// have been made on, the one used last first. Kept by the grid's size
    /// since 2026-11-18, when Bridge Race came to have a map of its own
    /// (`bridge_race::grid`): with one kept for whatever grid was searched
    /// last, a server playing a game of Bridge Wars and one of Bridge Race
    /// on the one thread made the whole of it again, megabytes, every time
    /// a search went from the one map to the other, several times a frame.
    static SCRATCH: RefCell<Vec<Scratch>> = const { RefCell::new(Vec::new()) };
}

#[cfg(test)]
thread_local! {
    /// How many times a search's scratch has been made afresh on this
    /// thread: for a test that it is not, going from one map to another.
    static MADE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Runs `search` with the scratch kept for a grid of `squares` squares on
/// this thread, begun afresh for it ([`Scratch::begin`]): the one it had,
/// or a new one, which takes the place of the one used longest ago once
/// there are [`GRIDS_KEPT`]. Grids of the same size share one, which a
/// search begun on it does not mind: what it reads of a square it has
/// written in that same search.
fn with_scratch<T>(squares: usize, search: impl FnOnce(&mut Scratch) -> T) -> T {
    SCRATCH.with_borrow_mut(|kept| {
        let mut scratch = match kept.iter().position(|scratch| scratch.stamp.len() == squares) {
            Some(found) => kept.remove(found),
            None => {
                kept.truncate(GRIDS_KEPT - 1);
                Scratch::default()
            }
        };
        scratch.begin(squares);
        let found = search(&mut scratch);
        kept.insert(0, scratch);
        found
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two round islands 6 m across, 20 m apart on the x axis, on a grid
    /// 40 m by 20: region `Team(0)` at the origin and `Middle` at (20, 0),
    /// each clear to half a metre inside its edge.
    fn two_islands() -> Grid {
        let mut grid = Grid::blank(80, 40, Vec2::new(-10.0, -10.0));
        for row in 0..40 {
            for column in 0..80 {
                let at = grid.centre_of(column, row);
                for (centre, region) in [(Vec2::ZERO, Region::Team(0)), (Vec2::new(20.0, 0.0), Region::Middle)] {
                    let away = at.distance(centre);
                    if away <= 3.0 {
                        grid.set(column, row, Some(0.25), away <= 2.5, Some(region));
                    }
                }
            }
        }
        grid.place_land(Region::Team(0), Vec2::ZERO);
        grid.place_land(Region::Middle, Vec2::new(20.0, 0.0));
        grid
    }

    #[test]
    #[ignore]
    fn timing_of_the_arena_s_map() {
        let started = std::time::Instant::now();
        let mut nav = Nav::arena(ArenaMap::Town);
        println!("Nav::arena(ArenaMap::Town): {:?}, {} squares", started.elapsed(), nav.grid().squares());
        let started = std::time::Instant::now();
        for _ in 0..50 {
            nav.relabel();
        }
        println!("relabel: {:?} each", started.elapsed() / 50);
        let span = nav.grid().span(Region::Team(0), Region::Middle, 0.0).unwrap();
        let started = std::time::Instant::now();
        for index in 0..=span.planks() {
            nav.hear(4, 0, index as u16, span.rung(index));
        }
        println!("a span of {} planks heard: {:?}", span.planks(), started.elapsed());
        // Ways long and short, at several weights: how long each takes
        // to find, and how long it is to walk.
        let across = grid_span(&mut nav);
        let walks = [
            ("an island to the middle's heart", nav.heart(Region::Team(0)), nav.heart(Region::Middle)),
            ("an island to the island across", nav.heart(Region::Team(0)), across),
            ("an island to its bridge's end", nav.heart(Region::Team(0)), Vec2::new(0.0, 80.0)),
            ("across its own island", nav.heart(Region::Team(0)), Vec2::new(0.16, 130.92)),
        ];
        for (name, from, to) in walks {
            for greed in [1.0, 1.1, 1.3, 1.6, 2.0, 3.0] {
                let started = std::time::Instant::now();
                let mut way = None;
                for _ in 0..20 {
                    way = nav.path_weighing(from, to, greed);
                }
                let each = started.elapsed() / 20;
                let way = way.expect("a way");
                let mut walked = 0.0;
                let mut at = from;
                for &point in &way {
                    walked += at.distance(point);
                    at = point;
                }
                println!("{name}, greed {greed}: {each:?}, {walked:.1} m in {} stretches", way.len());
            }
        }
        let started = std::time::Instant::now();
        let mut on = 0;
        for k in 0..100_000 {
            on += usize::from(nav.on_plank(Vec2::new(0.0, 80.0 + (k % 40) as f32)));
        }
        println!("on_plank: {:?} each ({on})", started.elapsed() / 100_000);
    }

    /// Lays the span from the middle to the island across from team 0's,
    /// and gives back that island's heart.
    fn grid_span(nav: &mut Nav) -> Vec2 {
        let span = nav.grid().span(Region::Middle, Region::Team(2), 0.0).unwrap();
        for index in 0..=span.planks() {
            nav.hear(6, 0, index as u16, span.rung(index));
        }
        nav.heart(Region::Team(2))
    }

    #[test]
    fn a_search_keeps_its_scratch_for_each_map_it_goes_between() {
        // Bridge Wars' map and a small one, searched by turns on the one
        // thread, as a server playing a game on each searches them: the
        // same ways as each found alone, and nothing made again for going
        // from the one to the other.
        let arena = Nav::arena(ArenaMap::Town);
        let small = Nav::new(Arc::new(two_islands()));
        // Round the pond, from one side of the middle of the map to the
        // other.
        let from = arena.heart(Region::Middle);
        let to = -from;
        let (near, far) = (Vec2::new(-2.0, 0.3), Vec2::new(1.8, -0.6));
        let alone = arena.path(from, to);
        let small_alone = small.path(near, far);
        assert!(alone.is_some() && small_alone.is_some());
        let made = MADE.with(std::cell::Cell::get);
        for _ in 0..10 {
            assert_eq!(arena.path(from, to), alone);
            assert_eq!(small.path(near, far), small_alone);
        }
        assert_eq!(MADE.with(std::cell::Cell::get), made, "a scratch made again going between the two maps");
    }

    #[test]
    fn a_grid_is_the_same_baked_and_read_back() {
        let grid = two_islands();
        let bytes = grid.encode();
        assert!(bytes.len() < 2_000, "{} bytes", bytes.len());
        assert_eq!(Grid::decode(&bytes).as_ref(), Some(&grid));
        assert_eq!(Grid::decode(&bytes[..bytes.len() - 1]), None);
        assert_eq!(Grid::decode(b"nothing"), None);
        // What it says of a place.
        assert!(grid.clear(Vec2::ZERO) && grid.clear(Vec2::new(2.2, 0.0)));
        assert!(!grid.clear(Vec2::new(2.8, 0.0)), "the edge holds a body but is not walked");
        assert_eq!(grid.height(Vec2::new(2.8, 0.0)), Some(0.25));
        assert_eq!(grid.height(Vec2::new(5.0, 0.0)), None);
        assert_eq!(grid.region(Vec2::new(19.0, 1.0)), Some(Region::Middle));
        assert_eq!(grid.region(Vec2::new(10.0, 0.0)), None);
        assert_eq!(grid.index(Vec2::new(-11.0, 0.0)), None);
        let near = grid.nearest_clear(Vec2::new(4.0, 0.0), 3.0).unwrap();
        assert!(near.distance(Vec2::new(2.25, 0.25)) < 0.6, "{near}");
        assert_eq!(grid.nearest_clear(Vec2::new(10.0, 0.0), 3.0), None);
    }

    #[test]
    fn every_land_is_kept_by_a_square_as_it_was_set_and_read_back() {
        // Mars's rocky landings' numbers (from 16, since 2026-12-12) go
        // past the upper half of a square's flags, and nothing else of the
        // square is to change for it.
        let mut grid = two_islands();
        let lands = Region::LANDS.into_iter().chain(Region::MARS_LANDS).chain([Region::Pocket]);
        for (n, region) in lands.enumerate() {
            for clear in [false, true] {
                grid.set(n, 0, Some(0.25), clear, Some(region));
                let at = grid.centre_of(n, 0);
                assert_eq!(grid.region(at), Some(region));
                assert_eq!(grid.clear(at), clear);
                assert_eq!(grid.height(at), Some(0.25));
            }
        }
        let codes: std::collections::HashSet<u8> = Region::LANDS.into_iter().chain(Region::MARS_LANDS).map(Region::code).collect();
        assert_eq!(codes.len(), 10 + 4 + 4 + 4, "each land its own number");
        assert!(Region::MARS_LANDS.into_iter().filter_map(Region::slot).collect::<std::collections::HashSet<_>>().len() == Region::MARS_LANDS.len());
        // (The town's steps are kept where Mars's stones are, since
        // 2026-12-14: each map's own lands each in a place of their own,
        // and each map's grid with its own there.)
        assert!(Region::LANDS.into_iter().filter_map(Region::slot).collect::<std::collections::HashSet<_>>().len() == Region::LANDS.len());
        assert_eq!(Grid::blank_on(ArenaMap::Town, 1, 1, Vec2::ZERO).land(Region::Step(1)), Layout::TOWN.steps[1]);
        assert_eq!(Grid::blank_on(ArenaMap::Mars, 1, 1, Vec2::ZERO).land(Region::Stone(1)), Layout::MARS.stones[1]);
        // And a grid baked with fourteen lands, as Mars's and the town's
        // were later on 2026-12-11, is read as it was: the lands it does
        // not keep its map's own.
        let grid = Grid::blank_on(ArenaMap::Mars, 4, 4, Vec2::ZERO);
        let now = grid.encode();
        let mut fourteen = MAGIC_FOURTEEN.to_vec();
        fourteen.extend(&now[8..8 + 13 + LANDS_FOURTEEN * 8]);
        fourteen.extend(&now[8 + 13 + LANDS * 8..]);
        assert_eq!(Grid::decode(&fourteen).as_ref(), Some(&grid));
        assert_eq!(grid.land(Region::Stone(2)), Layout::MARS.stones[2]);
    }

    #[test]
    fn the_span_between_two_lands_runs_from_inside_the_one_shore_to_inside_the_other() {
        let grid = two_islands();
        let span = grid.span(Region::Team(0), Region::Middle, 0.0).unwrap();
        // The shores are 3 m from each middle, to the grid's half metre.
        assert!((span.from.x - 2.5).abs() <= 0.35 && span.from.y.abs() < 0.01, "{:?}", span.from);
        assert!((span.to.x - 17.5).abs() <= 0.35 && span.to.y.abs() < 0.01, "{:?}", span.to);
        assert!(grid.height(span.from).is_some() && grid.height(span.to).is_some());
        // Planks all of a length, none longer than a plank is.
        let planks = span.planks();
        assert_eq!(planks, (span.length() / PLANK_SPACING).ceil() as usize);
        let each = span.rung(0).distance(span.rung(1));
        assert!(each <= PLANK_SPACING + 1e-4 && each > PLANK_SPACING * 0.8);
        assert_eq!(span.rung(0), span.from);
        assert!(span.rung(planks).distance(span.to) < 1e-4);
        assert_eq!(span.way(), Vec2::X);
        // Heading east, as a plank heads: a quarter turn clockwise from -Z.
        assert!((span.heading() + std::f32::consts::FRAC_PI_2).abs() < 1e-4, "{}", span.heading());
        // The other way, and to one side.
        let back = grid.span(Region::Middle, Region::Team(0), 1.0).unwrap();
        assert!(back.from.x > 17.0 && back.to.x < 3.0 && (back.from.y + 1.0).abs() < 0.01, "{back:?}");
        // No span to land that is not there.
        assert_eq!(grid.span(Region::Team(0), Region::Sapphire(1), 0.0), None);
    }

    #[test]
    fn a_bent_span_ends_where_the_straight_one_does_and_is_longer_and_walked() {
        let grid = Arc::new(two_islands());
        let straight = grid.span(Region::Team(0), Region::Middle, 0.0).unwrap();
        let bent = straight.bent([0.8, -0.3, 0.15]);
        // The same ends, the same way in at them or nearly; out to the
        // side between, to its right for the first sweep.
        assert_eq!((bent.from, bent.to), (straight.from, straight.to));
        assert_eq!(bent.rung(0), straight.from);
        assert!(bent.rung(bent.planks()).distance(straight.to) < 1e-3);
        let middle = bent.point(0.5);
        assert!((middle.y - (0.8 - 0.15)).abs() < 1e-3 && (middle.x - 10.0).abs() < 0.3, "{middle}");
        assert!(bent.length() > straight.length() && bent.length() < straight.length() * 1.1);
        assert!(bent.planks() >= straight.planks());
        // No plank much longer than a plank, none turned far from the
        // last, and each headed as the bridge runs there.
        let planks = bent.planks();
        for index in 1..=planks {
            let (a, b) = (bent.rung(index - 1), bent.rung(index));
            assert!(a.distance(b) <= PLANK_SPACING * 1.08, "plank {index} is {} m", a.distance(b));
            let run = (b - a).normalize();
            let heading = bent.heading_at(index);
            let headed = Vec2::new(-heading.sin(), -heading.cos());
            assert!(run.dot(headed) > 0.96, "rung {index}: {run} against {headed}");
            if index > 1 {
                let before = (a - bent.rung(index - 2)).normalize();
                assert!(run.dot(before) > (0.2f32).cos(), "a turn of {} at rung {index}", run.angle_to(before));
            }
        }
        // How far along someone beside it is.
        assert!((bent.share_of(Vec2::new(10.0, 3.0)) - 0.5).abs() < 0.02);
        // Laid, it joins the two as the straight one would, and is walked
        // along its own middle.
        let mut nav = Nav::new(grid);
        for index in 0..=planks {
            nav.hear(4, 0, index as u16, bent.rung(index));
        }
        assert!(nav.joined(Region::Team(0), Region::Middle));
        assert!(nav.walkable_at(middle) && nav.on_plank(middle));
        assert!(!nav.on_plank(Vec2::new(10.0, -1.2)), "the straight line's middle is off it");
    }

    #[test]
    fn a_bridge_heard_rung_by_rung_joins_what_it_reaches_and_is_walked() {
        let grid = Arc::new(two_islands());
        let mut nav = Nav::new(grid.clone());
        let (here, there) = (Vec2::new(-1.0, 0.5), Vec2::new(21.0, -1.0));
        assert!(!nav.joined(Region::Team(0), Region::Middle));
        assert!(!nav.connected(here, there));
        assert_eq!(nav.path(here, there), None);
        // On an island a walk is straight there.
        assert_eq!(nav.path(here, Vec2::new(1.5, -1.0)), Some(vec![Vec2::new(1.5, -1.0)]));
        // The span is laid rung by rung: the first is no plank, and until
        // the last the far land is not reached.
        let span = grid.span(Region::Team(0), Region::Middle, 0.0).unwrap();
        let planks = span.planks();
        assert!(!nav.hear(4, 0, 0, span.rung(0)));
        for index in 1..planks {
            assert!(nav.hear(4, 0, index as u16, span.rung(index)));
            assert!(!nav.joined(Region::Team(0), Region::Middle), "joined at rung {index} of {planks}");
        }
        let short = span.rung(planks - 1);
        assert!(nav.on_plank(short - Vec2::X * 0.5) && nav.walkable_at(short - Vec2::X * 0.5));
        assert_eq!(nav.ground(short - Vec2::X * 0.5), Some(PLANK_TOP));
        assert!(nav.connected(here, short - Vec2::X * 0.5));
        // Off its side there is nothing.
        assert!(!nav.on_plank(short + Vec2::new(-0.5, PLANK_HALF_WIDTH + 0.1)));
        assert_eq!(nav.ground(short + Vec2::new(-0.5, PLANK_HALF_WIDTH + 0.1)), None);
        // The middle of the plank is walked, its edge only stood on.
        assert!(!nav.walkable_at(short + Vec2::new(-0.5, PLANK_HALF_WIDTH - 0.1)));
        assert!(nav.on_plank(short + Vec2::new(-0.5, PLANK_HALF_WIDTH - 0.1)));
        // The last rung lands it.
        let version = nav.version;
        assert!(nav.hear(4, 0, planks as u16, span.rung(planks)));
        assert!(nav.version > version);
        assert!(nav.joined(Region::Team(0), Region::Middle) && nav.connected(here, there));
        // A rung heard twice is nothing new.
        assert!(!nav.hear(4, 0, 3, span.rung(3)));
        // The way across: along the bridge's middle, every stretch of it
        // walkable, and no longer than the straight line and a little.
        let path = nav.path(here, there).unwrap();
        assert_eq!(path.last(), Some(&there));
        let mut from = here;
        let mut walked = 0.0;
        for &point in &path {
            assert!(nav.line(from, point), "{from} to {point}");
            walked += from.distance(point);
            from = point;
        }
        assert!(walked < here.distance(there) * 1.1, "{walked} m for {} m", here.distance(there));
        assert!(path.len() <= 4, "{path:?}");
        // Land is higher than a plank where both are.
        assert_eq!(nav.ground(span.from), Some(0.25));
    }

    #[test]
    fn rungs_out_of_order_wait_and_a_plank_too_long_is_not_walked() {
        let grid = Arc::new(two_islands());
        let mut nav = Nav::new(grid.clone());
        let span = grid.span(Region::Team(0), Region::Middle, 0.0).unwrap();
        // The third comes before the second: nothing is laid until it has.
        assert!(!nav.hear(1, 7, 0, span.rung(0)));
        assert!(!nav.hear(1, 7, 2, span.rung(2)));
        assert_eq!(nav.rungs(1, 7).len(), 1);
        assert!(nav.hear(1, 7, 1, span.rung(1)));
        assert_eq!(nav.rungs(1, 7).len(), 3);
        assert_eq!(nav.planks().count(), 2);
        // Another's chain of the same number is its own.
        assert!(nav.rungs(2, 7).is_empty());
        // A rung far from the one before it is kept, and is no plank.
        assert!(!nav.hear(1, 7, 3, span.to));
        assert_eq!(nav.rungs(1, 7).len(), 4);
        assert!(!nav.joined(Region::Team(0), Region::Middle));
        assert!(!nav.on_plank(span.rung(8)));
        // Nor is one that is not a place at all.
        assert!(!nav.hear(1, 8, 0, Vec2::new(f32::NAN, 0.0)));
    }

    #[test]
    fn planks_join_pieces_as_they_are_laid_as_going_over_the_whole_map_would() {
        // Bridges laid every which way between and beside two islands,
        // some of them whole, some left short, some crossing: after each
        // plank, which places can be walked between is what going over
        // the whole map afresh makes it.
        let grid = Arc::new(two_islands());
        let mut nav = Nav::new(grid.clone());
        let places: Vec<Vec2> = (0..16)
            .flat_map(|x| [-3.0, 0.0, 1.5, 3.5].map(|y: f32| Vec2::new(-2.0 + x as f32 * 1.6, y)))
            .collect();
        let chains = [
            (Vec2::new(2.5, 0.0), Vec2::new(9.0, 0.5)),
            (Vec2::new(17.5, -0.5), Vec2::new(11.0, -3.0)),
            (Vec2::new(6.0, 3.5), Vec2::new(14.0, 3.5)),
            (Vec2::new(9.0, 0.5), Vec2::new(12.0, 3.5)),
            (Vec2::new(11.0, -3.0), Vec2::new(8.5, 0.4)),
            (Vec2::new(2.0, 1.5), Vec2::new(6.0, 3.5)),
        ];
        let mut joined_at = None;
        for (chain, &(from, to)) in chains.iter().enumerate() {
            let planks = (from.distance(to) / PLANK_SPACING).ceil() as usize;
            for index in 0..=planks {
                nav.hear(2, chain as u16, index as u16, from.lerp(to, index as f32 / planks as f32));
                let mut afresh = nav.clone();
                afresh.relabel();
                for (k, &a) in places.iter().enumerate() {
                    for &b in &places[k + 1..] {
                        assert_eq!(nav.connected(a, b), afresh.connected(a, b), "{a} and {b}, chain {chain} rung {index}");
                        assert_eq!(nav.path(a, b).is_some(), afresh.connected(a, b), "a way from {a} to {b}");
                    }
                }
                if joined_at.is_none() && nav.joined(Region::Team(0), Region::Middle) {
                    joined_at = Some(chain);
                }
            }
        }
        // The two islands were joined by the fifth, which closed the gap
        // between the first two bridges' ends.
        assert_eq!(joined_at, Some(4));
    }

    #[test]
    fn a_way_goes_round_what_stands_in_it() {
        // A wall across the island with a gap at its far end.
        let mut grid = two_islands();
        for row in 0..40 {
            for column in 0..80 {
                let at = grid.centre_of(column, row);
                if at.x.abs() < 0.3 && at.y > -1.6 && at.distance(Vec2::ZERO) <= 3.0 {
                    grid.set(column, row, Some(0.25), false, Some(Region::Team(0)));
                }
            }
        }
        let nav = Nav::new(Arc::new(grid));
        let (from, to) = (Vec2::new(-1.5, 1.0), Vec2::new(1.5, 1.0));
        assert!(!nav.line(from, to));
        let path = nav.path(from, to).unwrap();
        assert!(path.len() >= 2, "{path:?}");
        let mut at = from;
        let mut walked = 0.0;
        for &point in &path {
            assert!(nav.line(at, point), "{at} to {point}");
            walked += at.distance(point);
            at = point;
        }
        assert_eq!(at, to);
        // Down to the gap and back up: about 2.9 m each way.
        assert!(walked > 5.0 && walked < 8.5, "{walked}");
        // Asked for somewhere that cannot be walked, the nearest that can.
        let beside = nav.path(from, Vec2::new(0.0, 0.5)).unwrap();
        assert!(beside.last().unwrap().distance(Vec2::new(0.0, 0.5)) < 1.0);
    }

    /// The two islands with the span between them laid, by seat 4, and
    /// the span.
    fn bridged() -> (Nav, Span) {
        let grid = Arc::new(two_islands());
        let span = grid.span(Region::Team(0), Region::Middle, 0.0).unwrap();
        let mut nav = Nav::new(grid);
        for index in 0..=span.planks() {
            nav.hear(4, 0, index as u16, span.rung(index));
        }
        (nav, span)
    }

    /// Lays the planks of a bridge of seat `seat`, numbered `chain`,
    /// straight from `from` the way `way`, `planks` of them.
    fn lay(nav: &mut Nav, seat: u8, chain: u16, from: Vec2, way: Vec2, planks: usize) {
        for index in 0..=planks {
            nav.hear(seat, chain, index as u16, from + way * (index as f32 * PLANK_SPACING));
        }
    }

    #[test]
    fn the_rest_of_a_bridge_falls_after_a_blast_plank_by_plank_from_the_hole_outward() {
        use crate::bridge_wars::{CASCADE_SPEED, CASCADE_WAIT, RUN_SPEED, cascade_after};
        let (mut nav, span) = bridged();
        let planks = span.planks();
        let each = span.length() / planks as f32;
        // A blast near the island's end of it: the planks its middle
        // reaches go at once, as ever, and every other plank of the
        // bridge is to fall after them.
        let at = span.point(0.2);
        let taken = nav.blast(at, 3.0);
        let falls = nav.cascade(&taken);
        assert_eq!(falls.len() + taken.len(), planks, "every plank of the bridge: {falls:?}");
        assert!(falls.iter().all(|(plank, _)| !taken.contains(plank) && (plank.0, plank.1) == (4, 0)));
        // The soonest first, and that one a plank from the hole, a beat
        // after the blast, the falling setting out at the pace it had.
        assert!(falls.windows(2).all(|pair| pair[0].1 <= pair[1].1));
        assert!((falls[0].1 - (CASCADE_WAIT + each / CASCADE_SPEED)).abs() < 0.02, "{:?}", falls[0]);
        // Outward from the hole both ways, a plank's length further each
        // time: the far end of the bridge goes last, as long after the
        // blast as the falling takes to come to it from the hole.
        let (first, last) = (usize::from(taken[0].2), usize::from(taken[taken.len() - 1].2));
        for &((_, _, plank), secs) in &falls {
            let plank = usize::from(plank);
            let from_hole = if plank < first { first - plank } else { plank - last };
            assert!((secs - cascade_after(from_hole as f32 * each)).abs() < 0.03, "plank {plank}: {secs}");
        }
        let longest = falls[falls.len() - 1].1;
        assert!((longest - cascade_after((planks - 1 - last) as f32 * each)).abs() < 0.03);
        // Slower than anyone runs as it sets out: whoever stands beside
        // the hole and sets off as it blows is off the far end of a
        // bridge this short before it goes, with a quarter of a second in
        // hand since 2026-12-13 (Hajun's sheet: the falling 0.2 s after
        // the blast, 8 m a second and quickening; a third of a second and
        // more until then).
        assert!(CASCADE_SPEED < RUN_SPEED);
        let far_end = (planks - 1 - last) as f32 * each;
        assert!(far_end / RUN_SPEED + 0.2 < longest, "{far_end} m at a run against {longest} s");
        // Nothing has gone yet but what the blast took.
        assert!(nav.on_plank(span.point(0.9)) && !nav.crumbling());
        // Doomed, each stands until its time and is gone at it: and the
        // ground says how long it has.
        nav.doom(&falls, 6);
        assert!(nav.crumbling());
        let end = span.point(0.95);
        let left = nav.falls_in(end).expect("the far end is doomed");
        assert!((left - longest).abs() < each / CASCADE_SPEED + 0.05, "{left} against {longest}");
        assert_eq!(nav.falls_in(Vec2::new(20.0, 0.5)), None, "land stays");
        assert_eq!(nav.falls_in(at), None, "nothing is there");
        let mut gone = Vec::new();
        let mut clock = 0.0;
        while nav.crumbling() {
            let fell = nav.crumble(0.05);
            clock += 0.05;
            for fallen in fell {
                let secs = falls.iter().find(|(plank, _)| *plank == fallen.plank).expect("one of them").1;
                assert!((clock - secs).abs() <= 0.06, "{:?} fell at {clock}, due at {secs}", fallen.plank);
                assert_eq!(fallen.by, 6);
                let middle = (fallen.a + fallen.b) * 0.5;
                assert!(fallen.under(middle) && !nav.on_plank(middle) && nav.ground(middle).is_none());
                gone.push(fallen.plank);
            }
            assert!(clock < 30.0);
        }
        assert_eq!(gone.len(), falls.len());
        assert_eq!(nav.planks().count(), 0, "nothing of it is left");
        assert!(!nav.joined(Region::Team(0), Region::Middle));
        assert_eq!(nav.falls_in(end), None);
    }

    #[test]
    fn a_doomed_bridge_is_no_way_across_from_the_moment_it_is_doomed_and_there_is_a_way_off_it() {
        use crate::bridge_wars::{CASCADE_SPEED, RUN_SPEED, cascade_after};
        let (mut nav, span) = bridged();
        let (here, there) = (Vec2::new(-1.0, 0.5), Vec2::new(21.0, -1.0));
        let each = span.length() / span.planks() as f32;
        // Blown at the island's end: the rest is doomed, and from that
        // moment joins nothing, though every plank of it stands and is
        // walked.
        let taken = nav.blast(span.point(0.15), 2.0);
        let falls = nav.cascade(&taken);
        let last = usize::from(taken[taken.len() - 1].2);
        nav.doom(&falls, 6);
        let far = span.point(0.8);
        assert!(nav.walkable_at(far) && nav.ground(far).is_some() && nav.on_plank(far));
        assert!(!nav.stays_at(far) && nav.stays_at(there) && nav.stays_at(here));
        assert!(!nav.joined(Region::Team(0), Region::Middle) && !nav.connected(far, there));
        assert_eq!(nav.path(far, there), None, "no way is found over it, even to its own far shore");
        assert!(nav.connected(there, Vec2::new(20.0, 1.0)) && nav.path(there, Vec2::new(20.0, 1.0)).is_some(), "the land is as it was");
        // The way off it, for someone standing on it who runs: along it
        // to the far shore, ahead of the falling, and onto the land.
        let off = nav.escape(far, RUN_SPEED, 0.2).expect("a way off");
        let end = *off.last().expect("somewhere");
        assert!(nav.stays_at(end) && nav.grid.region(end) == Some(Region::Middle), "{end}");
        assert!(off.windows(2).all(|pair| pair[1].x >= pair[0].x - 0.6), "back toward the hole: {off:?}");
        // (The places to walk through from where they stand, which may be
        // the one: straight there.)
        let walk: Vec<Vec2> = std::iter::once(far).chain(off.iter().copied()).collect();
        let run: f32 = walk.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        assert!((run - span.to.distance(far)).abs() < 3.0, "{run} m, to a shore {} m off", span.to.distance(far));
        // From right beside the hole it is the same way, the whole length
        // of the bridge, and a runner makes it; someone at a crawl does
        // not, and has no way.
        let beside = span.rung(last + 1) + span.way() * 0.6;
        let whole = nav.escape(beside, RUN_SPEED, 0.2).expect("a run for it");
        assert!(nav.grid.region(*whole.last().unwrap()) == Some(Region::Middle));
        assert_eq!(nav.escape(beside, CASCADE_SPEED * 0.5, 0.2), None);
        // From ground that stays there is nothing to get off.
        assert_eq!(nav.escape(there, RUN_SPEED, 0.2), None);
        // As it falls, what is left of it is still no part of anything,
        // and still the way off for whoever is ahead of it.
        let mut clock = 0.0;
        while clock < cascade_after(3.0 * each) {
            nav.crumble(0.05);
            clock += 0.05;
        }
        assert!(nav.crumbling() && nav.walkable_at(far) && !nav.stays_at(far));
        assert!(nav.escape(far, RUN_SPEED, 0.2).is_some());
        assert_eq!(nav.escape(span.rung(last + 2), RUN_SPEED, 0.2), None, "that plank has gone");
        // Told that the next of them has gone, a moment ahead of its own
        // count, as the game's bridges tell it in a game played offline,
        // it takes it as it would have: nothing is worked out afresh, and
        // it is doomed no longer.
        let (next, _) = nav.doomed().min_by(|a, b| a.1.total_cmp(&b.1)).expect("more to fall");
        let labels = nav.label.clone();
        assert!(nav.break_planks(&[next]));
        assert!(nav.label == labels && nav.doomed().all(|(plank, _)| plank != next) && nav.broken(next.0, next.1, next.2));
        // A plank laid somewhere else while it falls is laid as any is,
        // with nothing of the doomed bridge gone over again.
        let elsewhere = Vec2::new(20.0, 2.4);
        let (labels, at) = (nav.label.clone(), nav.doom_at.clone());
        nav.hear(3, 4, 0, elsewhere);
        nav.hear(3, 4, 1, elsewhere + Vec2::Y * PLANK_SPACING);
        assert!(nav.doom_at == at && nav.joined_to.len() >= labels.iter().copied().max().unwrap_or(0) as usize);
        assert!(nav.connected(elsewhere + Vec2::Y * (PLANK_SPACING * 0.5), there));
        // Someone lays planks of their own over the last of it, out from
        // the far shore, while it falls: those stay, joined to the shore
        // they leave, and are what is left when the rest has gone.
        let from = span.rung(span.planks());
        for index in 0..=3u16 {
            nav.hear(2, 9, index, from - span.way() * (f32::from(index) * PLANK_SPACING));
        }
        let on_theirs = from - span.way() * (1.5 * PLANK_SPACING);
        assert!(nav.stays_at(on_theirs) && nav.connected(on_theirs, there) && nav.falls_in(on_theirs).is_none());
        while nav.crumbling() {
            nav.crumble(0.05);
        }
        assert_eq!(nav.planks().count(), 4);
        assert!(nav.stays_at(on_theirs) && nav.connected(on_theirs, there) && !nav.connected(on_theirs, here));
        assert!(!nav.walkable_at(span.point(0.5)) && nav.path(here, there).is_none());
        // And with nothing doomed left, the map is as going over all of
        // it would have it.
        let mut afresh = nav.clone();
        afresh.relabel();
        for index in 0..nav.grid.squares() {
            assert_eq!(nav.piece(nav.label[index]) == 0, afresh.label[index] == 0, "square {index}");
        }
        assert!(nav.doom_only.is_empty() && nav.doom_at.is_empty());
    }

    #[test]
    fn what_is_joined_to_a_bridge_falls_with_it_and_what_only_stands_near_it_does_not() {
        let (mut nav, span) = bridged();
        let planks = span.planks();
        let way = span.way();
        let side = way.perp();
        let half = PLANK_HALF_WIDTH;
        // A fork off its side, half way along, square to it: its root on
        // the bridge's edge.
        let root = span.point(0.5) + side * half;
        lay(&mut nav, 1, 0, root, side, 3);
        // A bridge laid beside it with their edges together, a little
        // way along; and another beside that with a gap of a hand.
        let beside = span.rung(2) - side * (2.0 * half);
        lay(&mut nav, 2, 0, beside, way, 3);
        let apart = span.rung(2) - side * (4.0 * half + 0.3);
        lay(&mut nav, 2, 1, apart, way, 3);
        // One that crosses the fork, over its far end.
        let across = root + side * (2.5 * PLANK_SPACING) - way * (1.5 * PLANK_SPACING);
        lay(&mut nav, 3, 0, across, way, 3);
        // One that only meets the bridge's far end at a corner.
        let corner = span.rung(planks) + way * 0.05 + side * (2.0 * half - 0.1);
        lay(&mut nav, 3, 1, corner, way, 2);
        // And one far off, on nothing.
        lay(&mut nav, 5, 0, span.point(0.5) + side * 30.0, way, 3);
        assert!(planks_joined(span.rung(2), span.rung(3), beside, beside + way * PLANK_SPACING));
        assert!(!planks_joined(span.rung(2), span.rung(3), apart, apart + way * PLANK_SPACING));
        let taken = nav.blast(span.point(0.1), 2.0);
        assert!(!taken.is_empty());
        let falls = nav.cascade(&taken);
        let of = |seat: u8, chain: u16| falls.iter().filter(|(plank, _)| (plank.0, plank.1) == (seat, chain)).count();
        assert_eq!(of(4, 0), planks - taken.len(), "the bridge itself");
        assert_eq!(of(1, 0), 3, "the fork off its side");
        assert_eq!(of(2, 0), 3, "the one laid against its edge");
        assert_eq!(of(3, 0), 3, "the one across the fork");
        assert_eq!(of(2, 1), 0, "the one a hand away");
        assert_eq!(of(3, 1), 0, "the one at its corner");
        assert_eq!(of(5, 0), 0, "the one far off");
        // The fork goes after the plank of the bridge it leaves, and the
        // bridge across it after the fork: the falling runs out along
        // each branch from where it joins.
        let when = |seat: u8, chain: u16, plank: u16| falls.iter().find(|(name, _)| *name == (seat, chain, plank)).expect("doomed").1;
        let joint = (0..planks as u16)
            .filter(|&plank| !taken.contains(&(4, 0, plank)))
            .min_by(|&a, &b| {
                let middle = |plank: u16| (span.rung(usize::from(plank)) + span.rung(usize::from(plank) + 1)) * 0.5;
                middle(a).distance(root).total_cmp(&middle(b).distance(root))
            })
            .expect("a plank by the fork");
        assert!(when(1, 0, 0) > when(4, 0, joint) && when(1, 0, 2) > when(1, 0, 0));
        assert!((0..3).all(|plank| when(3, 0, plank) > when(1, 0, 0)));
        // A second blast, on the fork, dooms nothing later than it was,
        // and what it reaches sooner goes sooner.
        nav.doom(&falls, 6);
        let before: Vec<((u8, u16, u16), f32)> = nav.doomed().collect();
        let second = nav.blast(root + side * (1.5 * PLANK_SPACING), 1.0);
        assert!(!second.is_empty() && second.iter().all(|plank| plank.0 == 1 || plank.0 == 3), "{second:?}");
        let again = nav.cascade(&second);
        nav.doom(&again, 7);
        for (plank, left) in nav.doomed() {
            let was = before.iter().find(|(name, _)| *name == plank).map_or(f32::INFINITY, |(_, left)| *left);
            let now = again.iter().find(|(name, _)| *name == plank).map_or(f32::INFINITY, |(_, left)| *left);
            assert!((left - was.min(now)).abs() < 1e-4, "{plank:?}: {left}, of {was} and {now}");
        }
    }

    #[test]
    fn a_blast_takes_the_planks_whose_middles_it_reaches_and_parts_what_they_joined() {
        let (mut nav, span) = bridged();
        let (here, there) = (Vec2::new(-1.0, 0.5), Vec2::new(21.0, -1.0));
        assert!(nav.connected(here, there) && nav.gaps().is_empty());
        let planks = span.planks();
        // A blast on the bridge's middle line, 3 m across: four or five
        // planks, one after another, each with its middle within 3 m.
        let at = span.point(0.5);
        let (version, cuts) = (nav.version, nav.cuts);
        let taken = nav.blast(at, 3.0);
        assert!((4..=5).contains(&taken.len()), "{taken:?}");
        assert!(taken.iter().all(|&(seat, chain, _)| (seat, chain) == (4, 0)));
        for pair in taken.windows(2) {
            assert_eq!(pair[1].2, pair[0].2 + 1, "not one after another: {taken:?}");
        }
        for &(_, _, plank) in &taken {
            let (a, b) = (span.rung(usize::from(plank)), span.rung(usize::from(plank) + 1));
            assert!(plank_in_blast(a, b, at, 3.0) && nav.broken(4, 0, plank));
        }
        assert!(nav.version > version && nav.cuts == cuts + 1);
        // Nothing to stand on where they were, nor to walk; what is left
        // either side still stands and is walked.
        assert_eq!(nav.ground(at), None);
        assert!(!nav.on_plank(at) && !nav.walkable_at(at));
        let (first, last) = (usize::from(taken[0].2), usize::from(taken[taken.len() - 1].2));
        let (before, after) = (span.rung(first) - Vec2::X * 0.6, span.rung(last + 1) + Vec2::X * 0.6);
        assert!(nav.on_plank(before) && nav.walkable_at(before), "the plank before the hole");
        assert!(nav.on_plank(after) && nav.walkable_at(after), "the plank after the hole");
        // The two islands are parted again, each with its stump of bridge.
        assert!(!nav.joined(Region::Team(0), Region::Middle) && !nav.connected(here, there));
        assert!(nav.connected(here, before) && nav.connected(there, after) && !nav.connected(before, after));
        assert_eq!(nav.path(here, there), None);
        // The hole: from the end of what stands on the one side to the
        // end of it on the other, with standing room a step back on each.
        assert_eq!(nav.gaps().len(), 1);
        let gap = nav.gaps()[0];
        assert!(gap.a.distance(span.rung(first)) < 1e-4 && gap.b.distance(span.rung(last + 1)) < 1e-4);
        assert!((gap.length() - taken.len() as f32 * span.length() / planks as f32).abs() < 0.05);
        assert!(gap.a_in.x < gap.a.x && gap.b_in.x > gap.b.x, "{gap:?}");
        assert!(nav.walkable_at(gap.a_in) && nav.walkable_at(gap.b_in));
        // It is the way from the one island to the other, from either
        // side, if it is not too far across to be one.
        let over = nav.crossing(here, there, 10.0).expect("a hole to get over");
        assert!(over.a.distance(gap.a) < 1e-4 && over.b.distance(gap.b) < 1e-4);
        let back = nav.crossing(there, here, 10.0).expect("and back");
        assert!(back.a.distance(gap.b) < 1e-4 && back.a_in.distance(gap.b_in) < 1e-4);
        assert_eq!(nav.crossing(here, there, gap.length() - 0.1), None);
        assert_eq!(nav.crossing(here, Vec2::new(1.5, -1.0), 10.0), None, "they can be walked between");
        // A jump straight over it, from the one stump to the other: off
        // the end of the one and down past the end of the other.
        let (edge, down) = nav.leap(gap.a_in, gap.b_in, 8.0).expect("a jump over the hole");
        assert!(edge.distance(gap.a) < 0.25 && down.x > gap.b.x && nav.ground(down).is_some(), "{edge} {down}");
        assert_eq!(nav.leap(gap.a_in, gap.b_in, gap.length() - 0.5), None, "too far");
        assert_eq!(nav.leap(here, Vec2::new(1.5, -1.0), 8.0), None, "no void between");
        assert_eq!(nav.leap(gap.a_in, gap.a_in + Vec2::Y * 6.0, 8.0), None, "nothing to come down on");
        // At someone standing on the very edge of what stands past the
        // hole, it still comes down a step in from that edge: past them,
        // with room, not on the edge itself.
        let (_, down) = nav.leap(gap.a_in, gap.b, 8.0).expect("a jump at someone on the edge");
        assert!(down.x > gap.b.x + 0.6 && nav.ground(down).is_some() && nav.walkable_at(down), "{down}");
        // The squares walked along a plank end where it does: past its
        // end, out over the hole, there is nothing to stand on and
        // nothing to walk. (Until 2026-11-14 they reached round its end,
        // a metre and more out over the hole: two such ends near each
        // other were ground that had been joined.) What someone in the
        // air there steers back for is ground, from anywhere over the
        // hole.
        for out in [0.8, 1.2, 1.6] {
            for end in [gap.b - Vec2::X * out, gap.a + Vec2::X * out] {
                assert!(!nav.walkable_at(end) && nav.ground(end).is_none(), "{end}: past a plank's end, over the hole");
            }
        }
        for step in 0..=20 {
            let over = gap.a.lerp(gap.b, step as f32 / 20.0) + Vec2::Y * 0.3;
            let back = nav.nearest_walkable_within(over, 8.0).expect("ground within reach");
            assert!(nav.ground(back).is_some(), "from {over}: {back} has nothing under it");
        }
        // Blown again, there is nothing new; nor is a plank that was
        // never laid.
        assert!(nav.blast(at, 3.0).is_empty());
        let cuts = nav.cuts;
        assert!(!nav.break_planks(&taken) && !nav.break_planks(&[(4, 0, 500)]) && nav.cuts == cuts);
        // Mended by another bridge laid across the hole, the islands are
        // joined again, and there is nothing to get over.
        let mend = Span::straight(gap.a_in, gap.b_in);
        for index in 0..=mend.planks() {
            nav.hear(0, 3, index as u16, mend.rung(index));
        }
        assert!(nav.joined(Region::Team(0), Region::Middle) && nav.path(here, there).is_some());
        assert_eq!(nav.crossing(here, there, 10.0), None);
    }

    #[test]
    fn a_straight_walk_cuts_no_corner_however_fine() {
        // A floor four squares by four, from the origin, all to walk but
        // the squares named.
        let floor = |shut: &[(usize, usize)]| {
            let mut grid = Grid::blank(4, 4, Vec2::ZERO);
            for row in 0..4 {
                for column in 0..4 {
                    grid.set(column, row, Some(0.25), !shut.contains(&(column, row)), Some(Region::Middle));
                }
            }
            Nav::new(Arc::new(grid))
        };
        let middle = |column: usize, row: usize| Vec2::new(column as f32 + 0.5, row as f32 + 0.5) * CELL;
        // Open floor: any walk across it.
        let open = floor(&[]);
        assert!(open.line(middle(0, 0), middle(3, 3)) && open.line(middle(3, 0), middle(0, 2)));
        assert!(open.line(middle(1, 1), middle(1, 1)));
        // Off the floor is not walked to, nor from.
        assert!(!open.line(middle(1, 1), Vec2::new(-0.3, 0.3)) && !open.line(Vec2::new(5.0, 0.3), middle(1, 1)));
        // Through the very corner between four squares, both of the two
        // beside the way have to be walked: with either shut the corner
        // is cut, and with both, the two squares only touch.
        let (a, b) = (middle(1, 1), middle(2, 2));
        assert!(open.line(a, b) && open.line(b, a));
        for shut in [&[(2, 1)][..], &[(1, 2)], &[(2, 1), (1, 2)]] {
            let nav = floor(shut);
            assert!(!nav.line(a, b) && !nav.line(b, a), "{shut:?}");
            // The other way across the same corner is as shut, through
            // the square itself or past its corner.
            assert!(!nav.line(middle(2, 1), middle(1, 2)), "{shut:?}");
        }
        // A corner cut by a hair is cut: five millimetres of the shut
        // square, between two places it was looked at every 0.2 m until
        // 2026-11-14, and found open.
        let nav = floor(&[(2, 1)]);
        let nearly = b + Vec2::X * 0.005;
        assert!(nav.walkable_at(a) && nav.walkable_at(nearly) && nav.walkable_at(a.lerp(nearly, 0.5)));
        assert!(!nav.line(a, nearly) && !nav.line(nearly, a));
        // And one passed by a hair is not: the same walk a hair to the
        // other side of the corner goes through the square below it,
        // which is open.
        assert!(nav.line(a, b + Vec2::Y * 0.005) && nav.line(b + Vec2::Y * 0.005, a));
        // Along a wall, on the side that is walked, however near it; and
        // from against it, not into it.
        let wall = floor(&[(0, 2), (1, 2), (2, 2), (3, 2)]);
        let beside = Vec2::new(0.1, 2.0 * CELL - 0.001);
        assert!(wall.line(beside, beside + Vec2::X * 1.7));
        assert!(!wall.line(beside, beside + Vec2::new(1.0, 0.01)));
        // A way found is one that can be walked point to point, by this
        // reckoning, round the wall's end.
        let wall = floor(&[(0, 2), (1, 2), (2, 2)]);
        let (from, to) = (middle(0, 1), middle(0, 3));
        assert!(!wall.line(from, to));
        let mut at = from;
        for point in wall.path(from, to).expect("round the end of the wall") {
            assert!(wall.line(at, point), "{at} to {point}");
            at = point;
        }
        assert_eq!(at, to);
    }

    #[test]
    fn a_deck_ends_where_its_planks_do_and_a_bend_has_ground_in_its_corner() {
        // A bridge laid from the one island and not yet at the other: its
        // deck ends with its last plank. Nothing is walked past that
        // end, and nothing is stood on.
        let grid = Arc::new(two_islands());
        let span = grid.span(Region::Team(0), Region::Middle, 0.0).unwrap();
        let mut nav = Nav::new(grid.clone());
        let laid = span.planks() / 2;
        for index in 0..=laid {
            nav.hear(4, 0, index as u16, span.rung(index));
        }
        let (end, way) = (span.rung(laid), span.way());
        assert!(nav.walkable_at(end - way * 0.6) && nav.ground(end - way * 0.6) == Some(PLANK_TOP));
        for out in [0.6, 1.0, 1.4] {
            assert!(!nav.walkable_at(end + way * out) && nav.ground(end + way * out).is_none(), "{out} m past the end");
        }
        // Another bridge from the far side, ending a metre short of the
        // first: the two are not joined, whatever is left between them.
        let other = Span::straight(span.to, end + way * 1.0);
        for index in 0..=other.planks() {
            nav.hear(5, 0, index as u16, other.rung(index));
        }
        assert!(nav.walkable_at(end + way * 1.6) && !nav.walkable_at(end + way * 0.5));
        assert!(!nav.joined(Region::Team(0), Region::Middle), "joined across a metre of nothing");
        assert!(nav.path(Vec2::ZERO, Vec2::new(20.0, 0.0)).is_none());
        // One more plank, from the first bridge's end to inside the
        // other's: joined, and walked.
        nav.hear(4, 0, laid as u16 + 1, end + way * 1.4);
        assert!(nav.joined(Region::Team(0), Region::Middle));
        let mut at = Vec2::ZERO;
        for point in nav.path(Vec2::ZERO, Vec2::new(20.0, 0.0)).expect("a way over both") {
            assert!(nav.line(at, point));
            // Ground all the way, at every step of it.
            let steps = (at.distance(point) / 0.1).ceil() as usize;
            for step in 0..=steps {
                let on = at.lerp(point, step as f32 / steps.max(1) as f32);
                assert!(nav.ground(on).is_some(), "nothing under {on}");
            }
            at = point;
        }
        // A bridge that bends: its planks are square across their ends,
        // and on the outer side of the bend the corner between two of
        // them is ground all the same, and walked, as the game's `bridge`
        // draws it mitred. Past its last rung there is still nothing.
        let mut bent = Nav::new(grid);
        let (a, b) = (Vec2::new(3.0, 0.0), Vec2::new(4.5, 0.0));
        let turn = Vec2::from_angle(0.6);
        let c = b + turn * 1.5;
        for (index, rung) in [a, b, c].into_iter().enumerate() {
            bent.hear(4, 0, index as u16, rung);
        }
        // Out from the middle rung, on the outer side of the bend, half
        // way between the two planks' own ways.
        let outer = -Vec2::from_angle(0.3).perp();
        for (far, half) in [(0.4, DECK_HALF), (0.9, DECK_HALF), (PLANK_HALF_WIDTH - 0.1, PLANK_HALF_WIDTH)] {
            let at = b + outer * far;
            assert!(bent.ground(at) == Some(PLANK_TOP), "{far} m out in the corner of the bend, of {half}");
        }
        assert!(bent.walkable_at(b + outer * 0.6));
        assert!(bent.ground(b + outer * (PLANK_HALF_WIDTH + 0.3)).is_none());
        assert!(bent.ground(c + turn * 0.5).is_none() && !bent.walkable_at(c + turn * 0.8));
    }

    #[test]
    fn a_bridge_meeting_the_shore_at_a_slant_leaves_no_sliver_to_stop_at() {
        // Land with a straight shore along z = 0, and the void beyond it.
        let mut grid = Grid::blank(40, 40, Vec2::new(-10.0, -10.0));
        for row in 0..20 {
            for column in 0..40 {
                // Its rim, a square deep, holds a body and is not walked.
                grid.set(column, row, Some(0.25), row < 19, Some(Region::Middle));
            }
        }
        let mut nav = Nav::new(Arc::new(grid));
        // A bridge off it at a slant, its first rung a hand inside the
        // shore: one corner of its first plank's end is over the land,
        // and the other stops short of the shore.
        let root = Vec2::new(0.0, -0.1);
        let way = Vec2::new(0.35, 1.0).normalize();
        for index in 0..4 {
            nav.hear(2, 0, index, root + way * (index as f32 * PLANK_SPACING));
        }
        // Somewhere in that sliver: off the land, behind the plank's end,
        // in a square of the bridge's deck.
        let sliver = Vec2::new(-0.8, 0.1);
        assert!(nav.grid().height(sliver).is_none() && !nav.on_plank(sliver));
        assert!(nav.walkable_at(sliver), "a square of the deck");
        // It holds a body, as the plank beside it does.
        assert_eq!(nav.ground(sliver), Some(PLANK_TOP));
        // From out on the bridge, on that side of it, to the land: every
        // step of every straight walk the way is made of has ground under
        // it. (A bot walking that side of its own bridge home stopped at
        // the sliver, a hand from the land.)
        let from = root + way * 3.0 + way.perp() * (DECK_HALF - 0.3);
        assert!(nav.walkable_at(from) && nav.on_plank(from));
        let to = Vec2::new(-1.2, -2.0);
        let mut at = from;
        for point in nav.path(from, to).expect("a way ashore") {
            let steps = (at.distance(point) / 0.05).ceil() as usize;
            for step in 0..=steps {
                let on = at.lerp(point, step as f32 / steps.max(1) as f32);
                assert!(nav.walkable_at(on) && nav.ground(on).is_some(), "nothing under {on}");
            }
            at = point;
        }
        assert_eq!(at, to);
        // Out over the void, a bridge's end is still its end: no land by
        // it, no doorstep.
        let end = root + way * (3.0 * PLANK_SPACING);
        assert!(nav.ground(end + way * 0.4).is_none());
    }

    #[test]
    fn planks_taken_part_pieces_as_going_over_the_whole_map_would_and_one_taken_early_is_never_laid() {
        // Two bridges side by side over the same water: a blast that
        // takes planks of the one leaves the other to walk; one that
        // takes planks of both parts the islands.
        let grid = Arc::new(two_islands());
        let mut nav = Nav::new(grid.clone());
        let spans = [0.0, 1.5].map(|aside| grid.span(Region::Team(0), Region::Middle, aside).unwrap());
        for (chain, span) in spans.iter().enumerate() {
            for index in 0..=span.planks() {
                nav.hear(1, chain as u16, index as u16, span.rung(index));
            }
        }
        // Off to one side of the first bridge's fourth plank, reaching its
        // middle and no other's.
        let fourth = (spans[0].rung(3) + spans[0].rung(4)) * 0.5;
        let first = nav.blast(fourth - Vec2::Y * 2.0, 2.2);
        assert_eq!(first, vec![(1, 0, 3)]);
        assert!(nav.joined(Region::Team(0), Region::Middle), "the other bridge still stands");
        // Where the two overlapped, what the one that stands makes
        // walkable still is; and along the far side of the plank that
        // went, clear of the round ends of the planks either side of it,
        // nothing is.
        assert!(nav.walkable_at(fourth + Vec2::Y * 1.5) && !nav.walkable_at(fourth - Vec2::Y * 1.1));
        let both = nav.blast((spans[1].rung(8) + spans[1].rung(9)) * 0.5, 3.0);
        assert!(both.iter().any(|&(_, chain, _)| chain == 0) && both.iter().any(|&(_, chain, _)| chain == 1), "{both:?}");
        assert!(!nav.joined(Region::Team(0), Region::Middle));
        let mut afresh = nav.clone();
        afresh.relabel();
        for x in 0..40 {
            for y in [-1.0, 0.0, 1.5, 2.5] {
                let at = Vec2::new(x as f32 * 0.5, y);
                assert_eq!(nav.connected(Vec2::ZERO, at), afresh.connected(Vec2::ZERO, at), "{at}");
            }
        }
        assert_eq!(nav.gaps().len(), 3, "{:?}", nav.gaps());
        // A plank said to be gone before its rungs have come is never
        // laid: its bridge comes with a hole in it.
        let mut late = Nav::new(grid.clone());
        assert!(!late.break_planks(&[(2, 0, 3), (2, 0, 4)]));
        for index in 0..=spans[0].planks() {
            late.hear(2, 0, index as u16, spans[0].rung(index));
        }
        assert!(!late.joined(Region::Team(0), Region::Middle));
        let hole = (spans[0].rung(3) + spans[0].rung(5)) * 0.5;
        assert!(!late.on_plank(hole) && !late.walkable_at(hole));
        assert!(late.on_plank((spans[0].rung(2) + spans[0].rung(3)) * 0.5));
    }

    #[test]
    fn whether_a_place_is_over_a_plank_is_the_same_told_quickly_as_by_going_over_every_plank() {
        // Hajun's map with a game's worth of bridges on it: straight and
        // bent, side by side, crossing, forking off one another, short
        // planks among them, and holes blown in some.
        let mut nav = Nav::arena(ArenaMap::Town);
        let mut chain = 0u16;
        let mut lay = |nav: &mut Nav, span: Span| {
            for index in 0..=span.planks() {
                nav.hear(3, chain, index as u16, span.rung(index));
            }
            chain += 1;
        };
        let grid = Grid::arena(ArenaMap::Town);
        let across = [
            (Region::Team(0), Region::Middle, 0.0, [0.0; 3]),
            (Region::Team(0), Region::Middle, 2.9, [1.8, -0.9, 0.4]),
            (Region::Team(1), Region::Middle, -1.0, [-2.5, 1.2, 0.0]),
            (Region::Middle, Region::Team(1), 7.0, [0.0, 0.6, -0.3]),
            (Region::Team(2), Region::Middle, 0.5, [3.0, 0.0, 0.5]),
            (Region::Middle, Region::Sapphire(0), 0.0, [0.0; 3]),
            (Region::Middle, Region::Sapphire(1), -2.0, [1.0, 1.0, 1.0]),
            (Region::Sapphire(0), Region::Team(0), 1.0, [-4.0, 2.0, 0.0]),
            (Region::Team(0), Region::Team(1), 0.0, [6.0, -3.0, 1.5]),
        ];
        let mut spans = Vec::new();
        for (from, to, aside, bend) in across {
            let span = grid.span(from, to, aside).expect("a span between them").bent(bend);
            lay(&mut nav, span);
            spans.push(span);
        }
        // A fork off the first bridge's side, and a bridge of two short
        // planks out over the void by itself.
        let off = spans[0].point(0.5);
        lay(&mut nav, Span::straight(off, off + Vec2::new(9.0, 2.0)));
        lay(&mut nav, Span::straight(Vec2::new(40.0, 100.0), Vec2::new(40.6, 100.3)));
        // Holes: one in the middle of a bridge, one at a bridge's root.
        assert!(!nav.blast(spans[1].point(0.5), 3.0).is_empty());
        assert!(!nav.blast(spans[4].from, 3.0).is_empty());
        assert!(!nav.blast(spans[8].point(0.3), 4.5).is_empty());
        // Going over every plank there is, as it was told until
        // 2026-11-15.
        let slow = |at: Vec2| nav.standing().any(|(a, b, joined)| on_the_plank(at, a, b, PLANK_HALF_WIDTH, joined, false));
        let (mut over, mut asked) = (0, 0);
        let mut check = |at: Vec2| {
            assert_eq!(nav.on_plank(at), slow(at), "{at}");
            asked += 1;
            over += usize::from(slow(at));
        };
        // Along every bridge and well to either side of it, past both of
        // its ends; and all over the map besides.
        for span in spans.iter().copied().chain([Span::straight(off, off + Vec2::new(9.0, 2.0)), Span::straight(Vec2::new(40.0, 100.0), Vec2::new(40.6, 100.3))]) {
            let steps = (span.chord() / 0.17) as usize + 40;
            for step in 0..steps {
                let share = (step as f32 - 20.0) * 0.17 / span.chord();
                let on = span.from + (span.to - span.from) * share;
                let across = Vec2::new(-span.way().y, span.way().x);
                for aside in -30..=30 {
                    check(on + across * (aside as f32 * 0.23));
                }
            }
        }
        for column in -75..=75 {
            for row in -75..=75 {
                check(Vec2::new(column as f32 * 2.03 + 0.11, row as f32 * 2.03 - 0.07));
            }
        }
        assert!(over > 20_000 && asked > 4 * over, "{over} of {asked} over a plank");
    }
}
