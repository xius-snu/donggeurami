//! The house of a plot (since 2026-12-06; Hajun, 2026-12-05: "i think for
//! the house shape, remove it from the inventory and shop. instead i will
//! make it so its not an item, but rather like a plot setting. so every plot
//! will always have 1 house shape").
//!
//! A plot's house is one of two shapes, Square and Flat, of one floor to
//! ten (`roundtown_net::bag::Shape`), chosen and changed where it stands and
//! never held in a bag. The bag's rules for it are `roundtown_net::bag`'s
//! (`choose`, `Bag::unlock`); here is what only the device can know, the
//! shapes of Hajun's models.
//!
//! **What stays when the house is changed** ([`plan`]; Hajun: "when u
//! change it to 2 floor, all ur furnitures that are in ur house stay (except
//! the ones colliding with the new staircase), and it goes to 2 floor, but
//! when u change it to 1 floor, the furnitures on floor 2 get removed and
//! put into ur inven again"). The new house stands where the old one stood,
//! turned as it was, so everything is looked at in the house's own space,
//! where every one of the twenty stands on the same square of floor
//! ([`Facts`], and the tests below, which read all 21 models):
//!
//! * a door, a window or a painting stays if the new house has a wall on
//!   the same side with room for it at the very place it is, by the rule it
//!   is dragged by (`Wall::fit`), and is kept under that wall's number in
//!   the new house; where a staircase now runs up the wall, or the storey
//!   is gone, it goes back into the bag;
//! * what stands on a floor of the old house stays if the new house has
//!   that floor under it, no higher than its top floor by Hajun's count
//!   (a Flat House's top floor is its roof terrace), and it is in none of
//!   the new house's own shapes, its staircase above all
//!   (`super::in_anything`);
//! * what hangs from a ceiling stays under the ceiling of its room, hung
//!   as high as the new one is, and goes back with no ceiling over it;
//! * a small thing on something that goes back goes back with it;
//! * what stands out on the plot stays, but where the new house has come
//!   to stand in it.
//!
//! The server knows no shapes: it is told what goes back and what is kept
//! somewhere else (`bag::Ask::House`), and does it whole or not at all
//! (`bag::choose`).

use std::collections::HashSet;

use bevy::prelude::*;
use roundtown_net::{At, bag};

use super::stand::stands_on;
use super::{Bounds, HEADROOM, Height, Mount, ONE_FLOOR, OnWall, PieceDef, Rooms, Span, Wall, hangs, in_anything, middle_of, pane, wall_mesh, wall_order};
use crate::island::{self, Island};

mod change;
mod look;
mod window;

pub(crate) use window::HouseWindow;

/// The house of your plot chosen and changed as the game runs: the shapes
/// of the houses read ([`look`]), a change worked out and done
/// ([`change`]), and its two windows ([`window`]).
pub(crate) fn plugin(app: &mut App) {
    look::plugin(app);
    change::plugin(app);
    window::plugin(app);
}

/// How near two places have to be to be the same place, in metres, as
/// `stand` has it.
const SAME: f32 = 1e-3;
/// How near the foot of a thing has to be to the top of a floor to stand
/// on it, in metres: the floors of two of Hajun's houses are millionths
/// apart, and a thing is put down at the top of the floor's box.
const ON_IT: f32 = 0.02;
/// How far up or down its wall a window or a painting may come to rest in
/// the new house and still be where it was, in metres: a floor's thickness
/// and a hair. The storey of a house with a roof over it ends at the top of
/// its wall, and with a floor over it at that floor's underside, 0.1 m
/// lower: what hung against the top of the one hangs against the top of the
/// other.
const SLAB: f32 = 0.11;

/// A house as its model has it, in its own space: what a change of house
/// goes by ([`plan`]). Read off the house once it has spawned, as
/// `super::piece_ready` reads it, and in the tests straight out of the
/// model's file.
pub(crate) struct Facts {
    /// The box it fills.
    bounds: Bounds,
    /// Its walls, in the order the game numbers them (`super::walls_of`),
    /// each with its storeys and what stands against it, and no holes.
    walls: Vec<Wall>,
    /// The boxes its floors fill (`super::Rooms`).
    floors: Vec<(Vec3, Vec3)>,
    /// Every triangle of it but its walls', which are made again round
    /// their holes.
    shell: Vec<[Vec3; 3]>,
    /// How many of its floors things stand on, from the ground up: all of
    /// them, but by Hajun's count for a Square or a Flat House, whose one
    /// floor has a roof over it that is a floor to the model and to nobody
    /// else.
    usable: usize,
}

impl Facts {
    /// The house of `kind` whose model fills `bounds`, with these `walls`,
    /// `floors` and everything else of it, `shell`.
    pub(crate) fn new(kind: &str, bounds: Bounds, mut walls: Vec<Wall>, floors: Vec<(Vec3, Vec3)>, shell: Vec<[Vec3; 3]>) -> Self {
        walls.sort_by_key(|wall| wall_order(wall.low));
        let mut facts = Self {
            bounds,
            walls,
            floors,
            shell,
            usable: 0,
        };
        let levels = facts.levels().len();
        facts.usable = bag::house_of(kind).map_or(levels, |(_, floors)| usize::from(floors).min(levels));
        facts
    }

    /// How high the top of each of its floors is, lowest first, each once.
    fn levels(&self) -> Vec<f32> {
        let mut tops: Vec<f32> = self.floors.iter().map(|(_, high)| high.y).collect();
        tops.sort_by(f32::total_cmp);
        tops.dedup_by(|a, b| (*a - *b).abs() < ONE_FLOOR);
        tops
    }

    /// How high the top of the highest floor that things stand on is.
    fn highest(&self) -> Option<f32> {
        self.levels().get(self.usable.checked_sub(1)?).copied()
    }

    /// Whether `spot`, across the ground, is over the box of `floor`.
    fn over(floor: &(Vec3, Vec3), spot: Vec2) -> bool {
        let (low, high) = floor;
        spot.x >= low.x && spot.x <= high.x && spot.y >= low.z && spot.y <= high.z
    }

    /// Whether it has a floor under `spot` whose top is `height` up: by the
    /// floors' boxes, as a thing dragged goes by them (`super::floor_under`).
    fn floored(&self, spot: Vec2, height: f32) -> bool {
        self.floors.iter().any(|floor| (floor.1.y - height).abs() <= ON_IT && Self::over(floor, spot))
    }

    /// The top of its highest floor under `spot` that is no higher than
    /// `reach`.
    fn floor_under(&self, spot: Vec2, reach: f32) -> Option<f32> {
        self.floors
            .iter()
            .filter(|floor| floor.1.y <= reach && Self::over(floor, spot))
            .map(|floor| floor.1.y)
            .reduce(f32::max)
    }

    /// Its shape, as `super::reshape_plot` reads a house that is down: all
    /// of it but its walls in one, with the glass of the windows in it
    /// (`panes`: each one's wall, where on it, and what it takes up), and
    /// each wall by itself, cut round `holes`, a list to each wall.
    fn shape(&self, holes: Vec<Vec<[f32; 4]>>, panes: &[(usize, OnWall, Span)]) -> Island {
        let mut shell = self.shell.clone();
        for &(wall, on, span) in panes {
            if let Some(wall) = self.walls.get(wall) {
                island::add_mesh(&mut shell, &pane(span, wall), &GlobalTransform::from(wall.place(true, on)));
            }
        }
        let mut parts = vec![shell];
        for (wall, mut holes) in self.walls.iter().zip(holes) {
            holes.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let cut = Wall { holes, ..bare(wall) };
            let mut part = Vec::new();
            island::add_mesh(&mut part, &wall_mesh(&cut), &GlobalTransform::IDENTITY);
            parts.push(part);
        }
        let parts: Vec<&[[Vec3; 3]]> = parts.iter().map(Vec::as_slice).collect();
        Island::of_parts(&parts)
    }
}

/// A wall as its model has it, with no holes in it and nothing drawing it:
/// its box, its storeys and what stands against it.
fn bare(wall: &Wall) -> Wall {
    Wall {
        low: wall.low,
        high: wall.high,
        inside: wall.inside,
        mesh: Handle::default(),
        holes: Vec::new(),
        storeys: wall.storeys.clone(),
        joins: wall.joins.clone(),
    }
}

/// One of the things that stand on a plot, as a change of its house looks
/// at it ([`plan`]): its number in the bag, what it is, where the bag has
/// it (on the ground in the plot's own space, or in a wall of the house),
/// the box its model fills, and for what goes in or on a wall, how much of
/// the wall it takes up.
pub(crate) struct Thing {
    pub(crate) id: u32,
    pub(crate) def: &'static PieceDef,
    pub(crate) at: At,
    pub(crate) bounds: Bounds,
    pub(crate) span: Option<Span>,
}

/// What a change of house does to what stands on its plot, as the server
/// is asked for it (`bag::Ask::House`): what goes back into the bag, by
/// number, lowest first, and what stays but is kept somewhere else: in a
/// wall under its number in the new house, or hung as high as the new
/// ceiling is. Everything else stays as the bag has it.
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Plan {
    pub(crate) back: Vec<u32>,
    pub(crate) moved: Vec<(u32, At)>,
}

/// What a change of house does to what is in and on its walls
/// ([`rehang`]).
struct Rehung {
    /// For each wall of the new house, the holes of the doors and windows
    /// that stay in it, as `super::carve` takes them.
    holes: Vec<Vec<[f32; 4]>>,
    /// The windows that stay: each one's wall in the new house, where on
    /// it, and what it takes up.
    panes: Vec<(usize, OnWall, Span)>,
    moved: Vec<(u32, At)>,
    back: Vec<u32>,
}

/// Where each door, window and painting among `things` goes as the house
/// they are in, `old`, is changed for `new`. **Walls are matched by where
/// they stand in the house's own space, never by their numbers**: one stays
/// if a wall of the new house on the same side (running the same way, its
/// middle within a millimetre of where the old wall's was) has room for it
/// where it is, by the rule it is dragged by (`Wall::fit`: in a storey that
/// wall has, clear of its ends, of the walls and the staircase that stand
/// against it, and of whatever stays in it already), no further up or down
/// than [`SLAB`]; and is kept under that wall's number. Anything else goes
/// back into the bag.
fn rehang(old: &Facts, new: &Facts, things: &[Thing]) -> Rehung {
    let mut hung = Rehung {
        holes: vec![Vec::new(); new.walls.len()],
        panes: Vec::new(),
        moved: Vec::new(),
        back: Vec::new(),
    };
    // What stays in or on each wall of the new house so far.
    let mut kept: Vec<Vec<(OnWall, Span, bool)>> = vec![Vec::new(); new.walls.len()];
    for thing in things.iter().filter(|thing| thing.def.on_wall()) {
        let found = match (thing.at, thing.span) {
            (At::Wall { wall, along, up, face }, Some(span)) => old.walls.get(usize::from(wall)).and_then(|was| {
                new.walls
                    .iter()
                    .enumerate()
                    .filter(|(_, now)| now.along_x() == was.along_x() && (now.thin().0 - was.thin().0).abs() < SAME)
                    .filter_map(|(index, now)| {
                        let (to, rest) = now.fit(thing.def.mount, span, Height::At(up), along, f32::from(face), &kept[index])?;
                        ((to - along).abs() < SAME && (rest - up).abs() <= SLAB).then_some((index, rest))
                    })
                    .min_by(|a, b| (a.1 - up).abs().total_cmp(&(b.1 - up).abs()))
                    .and_then(|(index, rest)| Some((index, u8::try_from(index).ok()?, along, if (rest - up).abs() < SAME { up } else { rest }, face, span)))
            }),
            // Kept as what it is not, or in a wall the old house never had.
            _ => None,
        };
        let Some((index, number, along, up, face, span)) = found else {
            hung.back.push(thing.id);
            continue;
        };
        let on = OnWall {
            wall: Entity::PLACEHOLDER,
            along,
            up,
            face: f32::from(face),
        };
        let holed = thing.def.holed();
        kept[index].push((on, span, holed));
        if holed {
            hung.holes[index].push([along - span.half, up - span.below, along + span.half, up + span.above]);
        }
        if thing.def.mount == Mount::Window {
            hung.panes.push((index, on, span));
        }
        let at = At::Wall {
            wall: number,
            along,
            up,
            face,
        };
        if at != thing.at {
            hung.moved.push((thing.id, at));
        }
    }
    hung
}

/// What changing the house of a plot from `old` to `new` does to the
/// `things` that stand there, the house itself not among them
/// (`roundtown_net::bag::Ask::House` is asked with it). The new house
/// stands where the old one does, `home`, in the plot's own space, turned
/// as it is.
///
/// What is in and on the walls first ([`rehang`]); then the new house's
/// shape with the holes and the glass of what stays ([`Facts::shape`]), in
/// the house's own space, and everything else looked at there:
///
/// * **what stands on a floor of the old house** (over one of its floors
///   and under its top, as what rides along with a house picked up is
///   found, `stand::note_edits`) stays if the new house has a floor at its
///   foot, under it, no higher than the highest floor that things stand on
///   there, and it is in nothing of the new house (`super::in_anything`):
///   Hajun's "all ur furnitures that are in ur house stay (except the ones
///   colliding with the new staircase)" and "the furnitures on floor 2 get
///   removed and put into ur inven again";
/// * **a small thing on something else** goes by that: back if what it
///   stands on goes back (`stand::stands_on`), and otherwise held to the
///   new house's shapes alone;
/// * **what hangs from a ceiling of the old house** hangs from the ceiling
///   that is now over the floor it hung over, as high as that is
///   (`super::hangs`), and goes back if that floor is gone or has open sky
///   over it now (mine: a chandelier under a roof that is now an upper
///   floor is still the chandelier of the room it was in);
/// * **what stands out on the plot** stays unless it is in the new house's
///   shapes: under an eave that was not there, or where a wall now stands
///   (mine; only a Wide Roof House changed for one of the two shapes
///   stands anywhere the old house did not).
pub(crate) fn plan(old: &Facts, new: &Facts, home: At, things: &[Thing]) -> Plan {
    let Rehung { holes, panes, mut moved, mut back } = rehang(old, new, things);
    let At::Ground { x, y, z, yaw } = home else {
        back.sort_unstable();
        return Plan { back, moved };
    };
    let home = Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw));
    let into = home.compute_affine().inverse();
    let shape = new.shape(holes, &panes);
    let rooms = Rooms(old.floors.clone());
    // Everything that stands on a floor or hangs from a ceiling, where it
    // is in the house's own space.
    let down: Vec<(&Thing, Transform)> = things
        .iter()
        .filter(|thing| !thing.def.on_wall())
        .filter_map(|thing| {
            let At::Ground { x, y, z, yaw } = thing.at else {
                return None;
            };
            let place = Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw));
            Some((thing, Transform::from_matrix(Mat4::from(into * place.compute_affine()))))
        })
        .collect();
    // What each small thing stands on.
    let hosts: Vec<Vec<usize>> = down
        .iter()
        .enumerate()
        .map(|(index, (thing, place))| {
            if !thing.def.small {
                return Vec::new();
            }
            down.iter()
                .enumerate()
                .filter(|&(other, (host, under))| other != index && host.def.mount == Mount::Floor && stands_on(under, &host.bounds, place.translation))
                .map(|(other, _)| other)
                .collect()
        })
        .collect();
    let highest = new.highest();
    let mut going: HashSet<usize> = HashSet::new();
    // What hangs from a ceiling that is higher or lower now, and by how
    // much.
    let mut risen: Vec<(usize, f32)> = Vec::new();
    for (index, (thing, place)) in down.iter().enumerate() {
        let (at, turn) = (place.translation, place.rotation);
        let of_the_house = rooms.hold(at, old.bounds.high.y);
        let stays = match thing.def.mount {
            Mount::Ceiling if of_the_house => {
                let middle = middle_of(at, thing.bounds, turn);
                let there = old
                    .floor_under(middle, at.y + thing.bounds.low.y + ON_IT)
                    .filter(|&floor| highest.is_some_and(|top| floor <= top + ON_IT) && new.floored(middle, floor))
                    .and_then(|floor| shape.ceiling(middle, floor + HEADROOM))
                    .map(|ceiling| at.with_y(ceiling - thing.bounds.high.y))
                    .filter(|&there| hangs(&shape, there, thing.bounds, turn));
                if let Some(there) = there.filter(|there| (there.y - at.y).abs() >= SAME) {
                    risen.push((index, there.y - at.y));
                }
                there.is_some()
            }
            Mount::Floor => {
                let on_a_floor = !of_the_house || !hosts[index].is_empty() || (highest.is_some_and(|top| at.y <= top + ON_IT) && new.floored(at.xz(), at.y));
                on_a_floor && !in_anything(&shape, at, thing.bounds, turn)
            }
            _ => true,
        };
        if !stays {
            going.insert(index);
        }
    }
    // And whatever stands on something that goes, and on that.
    loop {
        let more: Vec<usize> = (0..down.len())
            .filter(|index| !going.contains(index) && hosts[*index].iter().any(|host| going.contains(host)))
            .collect();
        if more.is_empty() {
            break;
        }
        going.extend(more);
    }
    back.extend(going.iter().map(|&index| down[index].0.id));
    for (index, rise) in risen {
        let thing = down[index].0;
        if let (false, At::Ground { x, y, z, yaw }) = (going.contains(&index), thing.at) {
            moved.push((thing.id, At::Ground { x, y: y + rise, z, yaw }));
        }
    }
    back.sort_unstable();
    moved.sort_by_key(|&(id, _)| id);
    Plan { back, moved }
}

#[cfg(test)]
mod tests {
    use roundtown_net::bag::Shape;

    use super::super::PIECES;
    use super::super::premade_check::{Model, read};
    use super::*;

    /// Every piece there is, as its model has it.
    fn models() -> Vec<Model> {
        PIECES.iter().map(read).collect()
    }

    fn model<'a>(models: &'a [Model], kind: &str) -> &'a Model {
        models.iter().find(|model| model.def.kind == kind).unwrap_or_else(|| panic!("no piece is {kind}"))
    }

    /// A house as [`plan`] takes it, made of its model as
    /// `super::super::piece_ready` makes it of the house once it has
    /// spawned.
    fn facts(model: &Model) -> Facts {
        let against: Vec<(Vec3, Vec3)> = model.walls.iter().chain(&model.fixtures).copied().collect();
        let walls = model.walls.iter().map(|&(low, high)| Wall::new(low, high, &model.floors, &against)).collect();
        Facts::new(model.def.kind, model.bounds, walls, model.floors.clone(), model.shell.clone())
    }

    /// The twenty houses there are to choose, each as Hajun counts it: its
    /// shape and its floors.
    fn chosen() -> Vec<(Shape, u8)> {
        Shape::ALL.into_iter().flat_map(|shape| (1..=bag::MOST_FLOORS).map(move |floors| (shape, floors))).collect()
    }

    fn kind_of(shape: Shape, floors: u8) -> &'static str {
        shape.kind(floors).unwrap_or_else(|| panic!("there is no {shape:?} house of {floors} floors"))
    }

    /// Metres as whole millimetres.
    fn mm(metres: f32) -> i64 {
        (f64::from(metres) * 1000.0).round() as i64
    }

    /// How many storeys of a house of `shape` and `floors` have walls round
    /// them: every floor of a Square House; of a Flat House every floor but
    /// its top one, the roof terrace, and the one floor of the one-floor
    /// Flat House.
    fn enclosed(shape: Shape, floors: u8) -> u8 {
        match shape {
            Shape::Square => floors,
            Shape::Flat => (floors - 1).max(1),
        }
    }

    /// How many storeys of a house of `floors` have a staircase going up
    /// out of them, from the ground: all but the top floor.
    fn stairs(floors: u8) -> u8 {
        floors - 1
    }

    /// The four sides a Square or a Flat House has walls on, in the order
    /// their walls are numbered: which way the wall runs (along x, or along
    /// z) and where the middle of it is across the house, in millimetres.
    /// The first is the house's front.
    const SIDES: [(bool, i64); 4] = [(true, -5750), (false, -5750), (true, 5750), (false, 5750)];
    /// Where a staircase stands against the wall of the second side, along
    /// it, and against that of the third, in metres.
    const STAIRS_ON_THE_SECOND: (f32, f32) = (-4.25, 5.5);
    const STAIRS_ON_THE_THIRD: (f32, f32) = (-5.5, -3.5);

    fn side_of(wall: &Wall) -> (bool, i64) {
        (wall.along_x(), mm(wall.thin().0))
    }

    /// Which storey of a house the height `up` is in, from 1: every storey
    /// of Hajun's houses is five metres, the first beginning at the top of
    /// the ground floor, 0.1 m up.
    fn storey_at(up: f32) -> u8 {
        ((up - 0.1) / 5.0 + 1e-3).floor() as u8 + 1
    }

    #[test]
    fn the_twenty_houses_stand_on_one_square_with_their_walls_and_stairs_in_the_same_places() {
        let models = models();
        let houses: Vec<&Model> = models.iter().filter(|model| model.def.mount == Mount::House).collect();
        assert_eq!(houses.len(), 21, "Hajun has modelled 21 houses");
        assert_eq!(houses.iter().filter(|model| bag::house_of(model.def.kind).is_none()).map(|model| model.def.kind).collect::<Vec<_>>(), [bag::WIDE_ROOF]);
        for (shape, floors) in chosen() {
            let kind = kind_of(shape, floors);
            let house = facts(model(&models, kind));
            let said = |what: &str| format!("{kind}: {what}");
            // The ground floor, the same square in every one of them, and a
            // floor every five metres up.
            let ground = house.floors.iter().find(|floor| mm(floor.1.y) == 100).unwrap_or_else(|| panic!("{}", said("no ground floor")));
            assert_eq!((mm(ground.0.x), mm(ground.0.z), mm(ground.1.x), mm(ground.1.z)), (-6000, -6000, 6000, 6000), "{}", said("its ground floor"));
            let levels: Vec<i64> = house.levels().into_iter().map(mm).collect();
            // The one-floor Flat House's roof is a floor to its model.
            let modelled = if (shape, floors) == (Shape::Flat, 1) { 2 } else { i64::from(floors) };
            assert_eq!(levels, (0..modelled).map(|level| 100 + 5000 * level).collect::<Vec<_>>(), "{}", said("its floors"));
            assert_eq!(house.usable, usize::from(floors), "{}", said("the floors things stand on"));
            assert_eq!(house.highest().map(mm), Some(100 + 5000 * (i64::from(floors) - 1)), "{}", said("its top floor"));
            // Walls on four sides, each from end to end where every other
            // house has it.
            let mut sides: Vec<(bool, i64)> = house.walls.iter().map(side_of).collect();
            sides.dedup();
            assert_eq!(sides, SIDES, "{}", said("the sides its walls stand on, in the order they are numbered"));
            for wall in &house.walls {
                let (start, end) = wall.span();
                let ends = if wall.along_x() { (-6000, 6000) } else { (-5500, 5500) };
                assert_eq!((mm(start), mm(end)), ends, "{}", said("where a wall begins and ends"));
                assert_eq!(mm(wall.thin().1), 250, "{}", said("how thick a wall is"));
            }
            // On each side, a storey to every floor that has walls, one
            // over another, numbered from the bottom.
            for (number, side) in SIDES.into_iter().enumerate() {
                let on_it: Vec<&Wall> = house.walls.iter().filter(|wall| side_of(wall) == side).collect();
                assert!(on_it.windows(2).all(|pair| pair[0].low.y < pair[1].low.y), "{}", said("a side's walls are numbered from the bottom"));
                let storeys: Vec<(i64, i64)> = on_it
                    .iter()
                    .flat_map(|wall| wall.storeys.iter())
                    .filter(|(bottom, top)| top - bottom >= crate::PLAYER_HEIGHT)
                    .map(|&(bottom, top)| (mm(bottom), mm(top)))
                    .collect();
                let walled = i64::from(enclosed(shape, floors));
                let wanted: Vec<(i64, i64)> = (1..=walled)
                    .map(|storey| {
                        // Under a roof a storey runs to the top of its wall;
                        // under a floor, to that floor's underside.
                        let roofed = shape == Shape::Square && storey == walled;
                        (100 + 5000 * (storey - 1), 5000 * storey + if roofed { 100 } else { 0 })
                    })
                    .collect();
                assert_eq!(storeys, wanted, "{}", said("the storeys of a side"));
                // The staircases: against the second side's wall and the
                // third's, on every storey but the top floor's.
                let against = match number {
                    1 => Some(STAIRS_ON_THE_SECOND),
                    2 => Some(STAIRS_ON_THE_THIRD),
                    _ => None,
                };
                for storey in 1..=enclosed(shape, floors) {
                    let bottom = 0.1 + 5.0 * f32::from(storey - 1);
                    let found: Vec<(i64, i64)> = on_it
                        .iter()
                        .flat_map(|wall| wall.joins.iter())
                        .filter(|join| join[1] < bottom + 2.0 && join[3] > bottom + 2.0)
                        // Not the corners of the house, where its other
                        // walls meet this one.
                        .filter(|join| join[2] - join[0] > 0.6)
                        .map(|join| (mm(join[0]), mm(join[2])))
                        .collect();
                    let wanted: Vec<(i64, i64)> = against.filter(|_| storey <= stairs(floors)).map(|(from, to)| (mm(from), mm(to))).into_iter().collect();
                    assert_eq!(found, wanted, "{}", said(&format!("the staircase against side {number} on storey {storey}")));
                }
            }
            println!(
                "{kind}: {} floors to stand on, walls round {} of them ({} walls, {} a side), staircases on the first {}",
                floors,
                enclosed(shape, floors),
                house.walls.len(),
                house.walls.len() / 4,
                stairs(floors),
            );
        }
        // And the Wide Roof House, which is neither: no wall of it is where
        // a wall of the others is.
        let wide = facts(model(&models, bag::WIDE_ROOF));
        assert!(wide.walls.iter().all(|wall| !SIDES.contains(&side_of(wall))), "a wall of the Wide Roof House is where the other houses have one");
        assert_eq!(wide.levels().into_iter().map(mm).collect::<Vec<_>>(), [100]);
        assert_eq!(wide.usable, 1);
    }

    /// A door, a window or a painting of `kind`, numbered `id`, at `at`.
    fn thing(models: &[Model], id: u32, kind: &str, at: At) -> Thing {
        let model = model(models, kind);
        Thing {
            id,
            def: model.def,
            at,
            bounds: model.bounds,
            span: model.span,
        }
    }

    /// Where on the walls of `house` something of `kind` is tried from
    /// house to house: on every wall, in each storey of it that has room,
    /// at five places along it, each where the wall itself would have it
    /// (`Wall::fit`), as the game puts it there. A window at its sill, a
    /// painting at eye height on the face `face`, a door on its floor.
    fn places(models: &[Model], house: &Facts, kind: &str, face: i8) -> Vec<At> {
        let probe = model(models, kind);
        let span = probe.span.unwrap_or_else(|| panic!("{kind} goes in no wall"));
        let mut places = Vec::new();
        for (number, wall) in house.walls.iter().enumerate() {
            let (start, end) = wall.span();
            for &(bottom, top) in &wall.storeys {
                let height = match probe.def.mount {
                    Mount::Window => Height::Share {
                        share: super::super::WINDOW_SILL,
                        near: (bottom + top) * 0.5,
                    },
                    Mount::Hanging => Height::At(bottom + 1.6),
                    _ => Height::At(bottom),
                };
                for step in 0..5 {
                    let want = start + (end - start) * (0.1 + 0.2 * step as f32);
                    let Some((along, up)) = wall.fit(probe.def.mount, span, height, want, f32::from(face), &[]) else {
                        continue;
                    };
                    // Only where it went in the storey asked for: a storey
                    // with no room sends it to the nearest that has some.
                    if up < bottom - SAME || up > top + SAME {
                        continue;
                    }
                    let at = At::Wall {
                        wall: number as u8,
                        along,
                        up,
                        face,
                    };
                    if !places.contains(&at) {
                        places.push(at);
                    }
                }
            }
        }
        places
    }

    /// Whether something taking up `half` either way along a wall of the
    /// side numbered `side`, at `along` on the storey `storey`, has the
    /// staircase of a house of `floors` in its way: surely (`Some(true)`),
    /// surely not, or too near the staircase's end to say by arithmetic.
    fn at_the_stairs(side: usize, storey: u8, floors: u8, along: f32, half: f32) -> Option<bool> {
        let (from, to) = match side {
            1 => STAIRS_ON_THE_SECOND,
            2 => STAIRS_ON_THE_THIRD,
            _ => return Some(false),
        };
        if storey > stairs(floors) {
            return Some(false);
        }
        let clear = half + super::super::EDGE;
        // How far inside the stretch it may not be in, from the nearer end.
        let inside = (along - (from - clear)).min((to + clear) - along);
        match inside {
            inside if inside > 1e-3 => Some(true),
            inside if inside <= 2e-5 => Some(false),
            _ => None,
        }
    }

    #[test]
    fn a_door_a_window_and_a_painting_stay_in_their_wall_wherever_the_new_house_has_that_wall() {
        let models = models();
        let all: Vec<(&'static str, Facts)> = models
            .iter()
            .filter(|model| model.def.mount == Mount::House)
            .map(|model| (model.def.kind, facts(model)))
            .collect();
        let of = |kind: &str| &all.iter().find(|(of, _)| *of == kind).unwrap().1;
        let (mut tried, mut stayed, mut renumbered) = (0, 0, 0);
        for (from_kind, old) in &all {
            for (shape, floors) in chosen() {
                let to_kind = kind_of(shape, floors);
                let new = of(to_kind);
                // Every pair with a door; the pairs the panel's arrows make,
                // a floor up or down, and the other shape of as many
                // floors, with a window and a painting on each face too.
                let near = bag::house_of(from_kind).is_some_and(|(was, had)| (was == shape && had.abs_diff(floors) == 1) || (was != shape && had == floors));
                let probes: &[(&str, i8)] = if near {
                    &[("classic_door", 1), ("square_window", 1), ("painting", 1), ("painting", -1)]
                } else {
                    &[("classic_door", 1)]
                };
                for &(kind, face) in probes {
                    let half = model(&models, kind).span.unwrap().half;
                    for at in places(&models, old, kind, face) {
                        let At::Wall { wall, along, up, .. } = at else {
                            unreachable!();
                        };
                        let was = &old.walls[usize::from(wall)];
                        let hung = rehang(old, new, &[thing(&models, 7, kind, at)]);
                        let stays = hung.back.is_empty();
                        assert_eq!(hung.back, if stays { vec![] } else { vec![7] });
                        tried += 1;
                        // By arithmetic: the same side, a storey the new
                        // house has walls round, and no staircase there.
                        let side = SIDES.iter().position(|&side| side == side_of(was));
                        let storey = storey_at(up);
                        let wanted = match side {
                            // The Wide Roof House's walls are nobody else's.
                            None => Some(false),
                            Some(_) if storey > enclosed(shape, floors) => Some(false),
                            Some(side) => at_the_stairs(side, storey, floors, along, half).map(|stairs| !stairs),
                        };
                        if let Some(wanted) = wanted {
                            assert_eq!(stays, wanted, "{kind} at {at:?} in {from_kind}, changed for {to_kind}");
                        }
                        if !stays {
                            assert!(hung.moved.is_empty());
                            continue;
                        }
                        stayed += 1;
                        // Where it is kept now: the wall of the new house on
                        // that side that runs up past it.
                        let now = match hung.moved.as_slice() {
                            [] => at,
                            [(7, now)] => *now,
                            other => panic!("{other:?}"),
                        };
                        let At::Wall { wall: number, along: along_now, up: up_now, face: face_now } = now else {
                            panic!("{now:?}");
                        };
                        let in_it = &new.walls[usize::from(number)];
                        assert_eq!(side_of(in_it), side_of(was), "{kind} at {at:?} in {from_kind} is in another side of {to_kind}");
                        assert!(in_it.low.y - SAME <= up_now && up_now <= in_it.high.y + SAME, "{kind} at {at:?} in {from_kind} is in a wall of {to_kind} that does not run up past it");
                        assert_eq!((along_now, face_now), (along, face));
                        assert!((up_now - up).abs() <= SLAB);
                        // Put there by hand, it would stay there.
                        let span = model(&models, kind).span.unwrap();
                        let fits = in_it.fit(model(&models, kind).def.mount, span, Height::At(up_now), along_now, f32::from(face_now), &[]);
                        assert!(fits.is_some_and(|(along, up)| (along - along_now).abs() < SAME && (up - up_now).abs() < SAME), "{kind} at {now:?} does not fit {to_kind}");
                        if number != wall {
                            renumbered += 1;
                        }
                    }
                }
            }
        }
        println!("{tried} places tried from house to house: {stayed} stay, {renumbered} of them under another wall's number");
        assert!(tried > 20_000 && stayed > 5_000 && renumbered > 1_000, "{tried} tried, {stayed} stayed, {renumbered} renumbered");
    }

    /// Where a thing standing at this place and turn in a house's own space
    /// stands on the plot, the house standing at `home` there.
    fn on_the_plot(home: At, x: f32, y: f32, z: f32, yaw: f32) -> At {
        let At::Ground { x: hx, y: hy, z: hz, yaw: hyaw } = home else {
            panic!("a house stands on the ground");
        };
        let home = Transform::from_xyz(hx, hy, hz).with_rotation(Quat::from_rotation_y(hyaw));
        let place = home * Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw));
        At::Ground {
            x: place.translation.x,
            y: place.translation.y,
            z: place.translation.z,
            yaw: place.rotation.to_euler(EulerRot::YXZ).0,
        }
    }

    /// How high something of `kind` hangs over the spot (`x`, `z`) of
    /// `house`, in its own space, from the ceiling over the floor that is
    /// `floor` up there, as the game hangs it (`super::super::hang_at`):
    /// `None` where the game would not have it hang (`hangs`), under open
    /// sky or under the slope of a roof.
    fn hung_from(models: &[Model], house: &Facts, kind: &str, x: f32, z: f32, floor: f32) -> Option<f32> {
        let shape = house.shape(vec![Vec::new(); house.walls.len()], &[]);
        let bounds = model(models, kind).bounds;
        let middle = middle_of(Vec3::new(x, 0.0, z), bounds, Quat::IDENTITY);
        let y = shape.ceiling(middle, floor + HEADROOM)? - bounds.high.y;
        hangs(&shape, Vec3::new(x, y, z), bounds, Quat::IDENTITY).then_some(y)
    }

    /// Two spots on the floor that is `floor` up in `house`, in its own
    /// space, where the staircase going up from that floor stands in the
    /// way of whatever is put there: found by its shape, a staircase being
    /// open under its upper end.
    fn under_the_stairs(house: &Facts, floor: f32) -> [(f32, f32); 2] {
        let shape = house.shape(vec![Vec::new(); house.walls.len()], &[]);
        let spots: Vec<(f32, f32)> = (0..=36)
            .map(|step| (-4.5, -4.0 + 0.25 * step as f32))
            .filter(|&(x, z)| shape.blocked(Vec2::new(x, z), floor + 0.1, floor + 0.4))
            .collect();
        assert!(spots.len() >= 2, "no staircase stands on the floor {floor} up");
        [spots[0], spots[spots.len() - 1]]
    }

    /// The two places a house is tried at: the middle of its plot, square
    /// to it, and off to one side of it, turned.
    const HOMES: [At; 2] = [
        bag::MIDDLE,
        At::Ground {
            x: 3.5,
            y: 0.0,
            z: -2.25,
            yaw: 2.356_194_5,
        },
    ];

    #[test]
    fn a_floor_added_keeps_everything_but_what_the_new_staircase_stands_in() {
        let models = models();
        let (old, new) = (facts(model(&models, "square_house")), facts(model(&models, "square_house_two_floor")));
        let table_top = model(&models, "table").bounds.high.y;
        let window = model(&models, "square_window").span.unwrap();
        let [(stool_x, stool_z), (table_x, table_z)] = under_the_stairs(&new, 0.1);
        for home in HOMES {
            let here = |x, y, z| on_the_plot(home, x, y, z, 0.0);
            let things = [
                // On the floor, clear of where the stairs will be.
                thing(&models, 1, "doublebed", here(2.5, 0.1, 2.5)),
                // Where the staircase comes, along the house's second side.
                thing(&models, 2, "stool", here(stool_x, 0.1, stool_z)),
                // A table with a mug on it, clear of the stairs; and one
                // with a hamburger on it, where they come.
                thing(&models, 3, "table", here(2.5, 0.1, -3.0)),
                thing(&models, 4, "mug_with_office_tool", here(2.5, 0.1 + table_top, -3.0)),
                thing(&models, 5, "table", here(table_x, 0.1, table_z)),
                thing(&models, 6, "hamburger", here(table_x, 0.1 + table_top, table_z)),
                // A door in the front wall; a window in the second side's
                // wall, where the stairs will run up it; a window in the
                // fourth's; a painting on the inside of the fourth's.
                thing(&models, 7, "classic_door", At::Wall { wall: 0, along: 0.0, up: 0.1, face: 1 }),
                thing(&models, 8, "square_window", At::Wall { wall: 1, along: 0.0, up: 0.1 + window.below + 1.1, face: 1 }),
                thing(&models, 9, "square_window", At::Wall { wall: 3, along: 0.0, up: 0.1 + window.below + 1.1, face: 1 }),
                thing(&models, 10, "painting", At::Wall { wall: 3, along: 3.0, up: 2.0, face: -1 }),
                // A street lamp out on the plot.
                thing(&models, 11, "streetlamp", here(9.0, 0.0, 0.0)),
            ];
            // Nothing is kept anywhere else, the two houses having a wall to
            // a side.
            assert_eq!(plan(&old, &new, home, &things), Plan { back: vec![2, 5, 6, 8], moved: vec![] }, "at {home:?}");
        }
    }

    #[test]
    fn a_floor_taken_away_sends_back_what_stood_on_it_and_keeps_the_rest() {
        let models = models();
        let (old, new) = (facts(model(&models, "square_house_two_floor")), facts(model(&models, "square_house")));
        let table_top = model(&models, "table").bounds.high.y;
        // A chandelier hangs from the flat ceiling of the ground floor of
        // the two-floor house; nothing hangs under the slope of a roof, by
        // the game's own rule (`hangs`), which is all the one-floor house
        // has over its floor.
        let below = hung_from(&models, &old, "chandelier", 2.0, -2.0, 0.1).expect("a chandelier hangs downstairs");
        assert_eq!(hung_from(&models, &old, "chandelier", 2.0, 2.0, 5.1), None, "a chandelier hangs under the roof");
        assert_eq!(hung_from(&models, &new, "chandelier", 2.0, -2.0, 0.1), None, "a chandelier hangs under the roof");
        let window = model(&models, "square_window").span.unwrap();
        for home in HOMES {
            let here = |x, y, z| on_the_plot(home, x, y, z, 0.0);
            let things = [
                thing(&models, 1, "doublebed", here(2.5, 0.1, 2.5)),
                // Beside the staircase that will be gone.
                thing(&models, 2, "stool", here(-3.0, 0.1, 1.0)),
                // Upstairs: a bed, and a table with a mug on it.
                thing(&models, 3, "singlebed", here(2.5, 5.1, 2.5)),
                thing(&models, 4, "table", here(2.5, 5.1, -3.0)),
                thing(&models, 5, "mug_with_office_tool", here(2.5, 5.1 + table_top, -3.0)),
                // A door downstairs and a window over it upstairs, in the
                // front wall, which runs up both floors.
                thing(&models, 6, "classic_door", At::Wall { wall: 0, along: 0.0, up: 0.1, face: 1 }),
                thing(&models, 7, "square_window", At::Wall { wall: 0, along: 0.0, up: 5.1 + window.below + 1.1, face: 1 }),
                // A chandelier downstairs, whose ceiling will be the roof.
                thing(&models, 8, "chandelier", here(2.0, below, -2.0)),
            ];
            assert_eq!(plan(&old, &new, home, &things), Plan { back: vec![3, 4, 5, 7, 8], moved: vec![] }, "at {home:?}");
        }
    }

    #[test]
    fn the_flat_house_s_top_floor_is_its_roof_terrace() {
        let models = models();
        let flat = |floors| facts(model(&models, kind_of(Shape::Flat, floors)));
        let home = HOMES[1];
        let here = |x, y, z| on_the_plot(home, x, y, z, 0.0);
        // Two floors to one: what stood on the terrace comes back, though
        // the one-floor house has a roof at that very height; and what
        // stood by the staircase stays.
        let [(x, z), _] = under_the_stairs(&flat(2), 0.1);
        let things = [thing(&models, 1, "doublebed", here(2.5, 0.1, 2.5)), thing(&models, 2, "singlebed", here(2.5, 5.1, 2.5)), thing(&models, 3, "stool", here(-3.0, 0.1, 1.0))];
        assert_eq!(plan(&flat(2), &flat(1), home, &things), Plan { back: vec![2], moved: vec![] });
        // One to two: what stands where the stairs come goes.
        assert_eq!(plan(&flat(1), &flat(2), home, &things[..1]).back, [] as [u32; 0]);
        assert_eq!(plan(&flat(1), &flat(2), home, &[thing(&models, 3, "stool", here(x, 0.1, z))]).back, [3]);
        // Three to four: the terrace becomes a floor with walls round it,
        // and what stood on it stays, but where its staircase comes.
        let window = model(&models, "square_window").span.unwrap();
        let [(x, z), _] = under_the_stairs(&flat(4), 10.1);
        let sill = 5.1 + window.below + 1.1;
        let things = [
            thing(&models, 1, "doublebed", here(2.5, 10.1, 2.5)),
            thing(&models, 2, "stool", here(x, 10.1, z)),
            thing(&models, 3, "square_window", At::Wall { wall: 7, along: 0.0, up: sill, face: 1 }),
        ];
        let up = plan(&flat(3), &flat(4), home, &things);
        assert_eq!(up.back, [2]);
        // The window, in the second storey of the fourth side, is kept
        // under that wall's number in a house with three walls to a side.
        assert_eq!(up.moved, [(3, At::Wall { wall: 10, along: 0.0, up: sill, face: 1 })]);
        // Four to three: the third storey's walls are gone, and the fourth
        // floor; what stood on the third stands on the terrace.
        let chandelier = hung_from(&models, &flat(4), "chandelier", 2.0, -2.0, 10.1).expect("a chandelier hangs on the third floor");
        let things = [
            thing(&models, 1, "doublebed", here(2.5, 10.1, 2.5)),
            thing(&models, 2, "singlebed", here(2.5, 15.1, 2.5)),
            thing(&models, 3, "square_window", At::Wall { wall: 2, along: 0.0, up: 10.1 + window.below + 1.1, face: 1 }),
            thing(&models, 4, "chandelier", here(2.0, chandelier, -2.0)),
            thing(&models, 5, "classic_door", At::Wall { wall: 0, along: 0.0, up: 0.1, face: 1 }),
        ];
        assert_eq!(plan(&flat(4), &flat(3), home, &things), Plan { back: vec![2, 3, 4], moved: vec![] });
    }

    #[test]
    fn the_other_shape_keeps_what_its_walls_and_floors_still_hold() {
        let models = models();
        let home = HOMES[1];
        let here = |x, y, z| on_the_plot(home, x, y, z, 0.0);
        let window = model(&models, "square_window").span.unwrap();
        let (square, flat) = (facts(model(&models, "square_house_three_floor")), facts(model(&models, "square_house_roofless_three_floor")));
        let second = hung_from(&models, &square, "chandelier", 2.0, -2.0, 5.1).expect("a chandelier hangs on the second floor");
        let things = [
            thing(&models, 1, "doublebed", here(2.5, 0.1, 2.5)),
            thing(&models, 2, "singlebed", here(2.5, 10.1, 2.5)),
            // In the front wall: a door on the ground, a window on each of
            // the two floors over it.
            thing(&models, 3, "classic_door", At::Wall { wall: 0, along: 0.0, up: 0.1, face: 1 }),
            thing(&models, 4, "square_window", At::Wall { wall: 1, along: 0.0, up: 5.1 + window.below + 1.1, face: 1 }),
            thing(&models, 5, "square_window", At::Wall { wall: 2, along: 0.0, up: 10.1 + window.below + 1.1, face: 1 }),
            // A window on the ground floor of the fourth side.
            thing(&models, 6, "square_window", At::Wall { wall: 9, along: 0.0, up: 0.1 + window.below + 1.1, face: 1 }),
            thing(&models, 7, "chandelier", here(2.0, second, -2.0)),
        ];
        // Square to Flat: the third floor is the terrace, with no walls;
        // its furniture stays.
        let across = plan(&square, &flat, home, &things);
        assert_eq!(across.back, [5]);
        // The fourth side's walls come after two to a side now, not three.
        assert_eq!(across.moved, [(6, At::Wall { wall: 6, along: 0.0, up: 0.1 + window.below + 1.1, face: 1 })]);
        // And back again, with what stayed: everything stays, the window
        // under its old number.
        let stayed: Vec<Thing> = things
            .iter()
            .filter(|thing| !across.back.contains(&thing.id))
            .map(|was| Thing {
                at: across.moved.iter().find(|(id, _)| *id == was.id).map_or(was.at, |&(_, at)| at),
                ..thing(&models, was.id, was.def.kind, was.at)
            })
            .collect();
        let again = plan(&flat, &square, home, &stayed);
        assert_eq!(again.back, [] as [u32; 0]);
        assert_eq!(again.moved, [(6, things[5].at)]);
    }

    #[test]
    fn a_wide_roof_house_changed_keeps_what_stands_on_the_floor_the_new_house_has() {
        let models = models();
        let (old, new) = (facts(model(&models, bag::WIDE_ROOF)), facts(model(&models, "square_house")));
        for home in HOMES {
            let here = |x, y, z| on_the_plot(home, x, y, z, 0.0);
            let things = [
                thing(&models, 1, "doublebed", here(0.0, 0.1, 0.0)),
                // At the far end of the long house, past where the square
                // one's floor ends.
                thing(&models, 2, "stool", here(0.0, 0.1, 6.2)),
                // Out on the plot beside the narrow house, where the square
                // one's floor now is.
                thing(&models, 3, "trash_bin", here(5.4, 0.0, 0.0)),
                // Out on the plot, clear of both.
                thing(&models, 4, "streetlamp", here(9.0, 0.0, 0.0)),
                // In its walls, which are nobody else's.
                thing(&models, 5, "classic_door", At::Wall { wall: 0, along: 0.0, up: 0.1, face: 1 }),
                thing(&models, 6, "painting", At::Wall { wall: 1, along: 0.0, up: 2.0, face: 1 }),
            ];
            assert_eq!(plan(&old, &new, home, &things), Plan { back: vec![2, 3, 5, 6], moved: vec![] }, "at {home:?}");
        }
    }

    #[test]
    fn a_house_changed_for_itself_changes_nothing() {
        let models = models();
        let window = model(&models, "square_window").span.unwrap();
        let table_top = model(&models, "table").bounds.high.y;
        for kind in ["square_house", "square_house_two_floor", "square_house_roofless_two_floor", "square_house_five_floor", bag::WIDE_ROOF] {
            let house = facts(model(&models, kind));
            let home = HOMES[1];
            let here = |x, y, z| on_the_plot(home, x, y, z, 0.0);
            let mut things = vec![
                thing(&models, 1, "doublebed", here(1.5, 0.1, 2.5)),
                thing(&models, 2, "table", here(1.5, 0.1, -3.0)),
                thing(&models, 3, "mug_with_office_tool", here(1.5, 0.1 + table_top, -3.0)),
                thing(&models, 4, "classic_door", At::Wall { wall: 0, along: 0.0, up: 0.1, face: 1 }),
                thing(&models, 5, "square_window", At::Wall { wall: 0, along: 3.0, up: 0.1 + window.below + 1.1, face: 1 }),
                thing(&models, 6, "streetlamp", here(9.0, 0.0, 0.0)),
            ];
            // A chandelier, where the house has a ceiling one hangs from.
            if let Some(lamp) = hung_from(&models, &house, "chandelier", 2.0, -2.0, 0.1) {
                things.push(thing(&models, 7, "chandelier", here(2.0, lamp, -2.0)));
            }
            assert_eq!(plan(&house, &house, home, &things), Plan::default(), "{kind}");
        }
    }

    /// A room made up for [`what_hangs_from_a_ceiling_hangs_from_the_new_one`]:
    /// a floor ten metres square with its top 0.1 m up, and, with
    /// `ceiling`, a flat one whose underside is that high.
    fn room(ceiling: Option<f32>) -> Facts {
        let floor = (Vec3::new(-5.0, 0.0, -5.0), Vec3::new(5.0, 0.1, 5.0));
        let slabs = std::iter::once(floor).chain(ceiling.map(|under| (Vec3::new(-5.0, under, -5.0), Vec3::new(5.0, under + 0.1, 5.0))));
        let mut shell = Vec::new();
        for (low, high) in slabs {
            let slab = Mesh::from(Cuboid::from_corners(low, high)).translated_by((low + high) * 0.5);
            island::add_mesh(&mut shell, &slab, &GlobalTransform::IDENTITY);
        }
        let bounds = Bounds {
            low: floor.0,
            high: Vec3::new(5.0, ceiling.map_or(0.1, |under| under + 0.1), 5.0),
        };
        Facts::new("a room made up", bounds, Vec::new(), vec![floor], shell)
    }

    #[test]
    fn what_hangs_from_a_ceiling_hangs_from_the_new_one() {
        // None of Hajun's twenty houses has one ceiling higher than
        // another's (a floor every five metres, and nothing hangs under
        // the slope of a roof), so the rule is held to rooms made up.
        let models = models();
        let (high, low, open) = (room(Some(6.0)), room(Some(5.0)), room(None));
        let lamp = hung_from(&models, &high, "chandelier", 1.0, 1.0, 0.1).expect("a chandelier hangs in the room");
        let lamp_now = hung_from(&models, &low, "chandelier", 1.0, 1.0, 0.1).expect("a chandelier hangs in the lower room");
        assert!((lamp - lamp_now - 1.0).abs() < SAME);
        for home in HOMES {
            let At::Ground { y: lift, .. } = home else {
                unreachable!();
            };
            let things = [thing(&models, 4, "chandelier", on_the_plot(home, 1.0, lamp, 1.0, 0.0)), thing(&models, 9, "doublebed", on_the_plot(home, 1.0, 0.1, 1.0, 0.0))];
            // A lower ceiling: it hangs from that, a metre lower, where it
            // was across the floor, and the bed under it stays.
            let lower = plan(&high, &low, home, &things);
            assert_eq!(lower.back, [] as [u32; 0]);
            let [(4, At::Ground { x, y, z, yaw })] = lower.moved.as_slice() else {
                panic!("{:?}", lower.moved);
            };
            let At::Ground { x: was_x, z: was_z, yaw: was_yaw, .. } = things[0].at else {
                unreachable!();
            };
            assert_eq!((*x, *z, *yaw), (was_x, was_z, was_yaw));
            assert!((y - (lift + lamp_now)).abs() < SAME, "it hangs {y} up, at {home:?}");
            // The same ceiling: as it was.
            assert_eq!(plan(&high, &high, home, &things), Plan::default());
            // No ceiling: back into the bag.
            assert_eq!(plan(&high, &open, home, &things), Plan { back: vec![4], moved: vec![] });
        }
    }

    /// Everything the 21 houses are, to read: `cargo test --lib
    /// the_houses_as_they_are -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_houses_as_they_are() {
        let at = |at: Vec3| format!("({:.3} {:.3} {:.3})", at.x, at.y, at.z);
        for model in models().iter().filter(|model| model.def.mount == Mount::House) {
            let house = facts(model);
            println!("== {} ({:?})", model.def.kind, bag::house_of(model.def.kind));
            println!("  bounds {} .. {}", at(model.bounds.low), at(model.bounds.high));
            for (low, high) in &model.floors {
                println!("  floor   {} .. {}", at(*low), at(*high));
            }
            for (low, high) in &model.fixtures {
                println!("  fixture {} .. {}", at(*low), at(*high));
            }
            for (number, wall) in house.walls.iter().enumerate() {
                println!(
                    "  wall {number:2} {} .. {} {} in {:?} storeys {:?} joins {:?}",
                    at(wall.low),
                    at(wall.high),
                    if wall.along_x() { "x" } else { "z" },
                    wall.inside,
                    wall.storeys,
                    wall.joins
                );
            }
            println!("  parts {:?}", model.parts);
        }
    }
}
