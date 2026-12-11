//! Proof that the made-up lots (`roundtown_net::premade`, the land that
//! fills a plot of the town nobody who is here has) are lots the game
//! itself would let stand. **They fill nothing since 2026-11-25**
//! (`premade::FILLS`), and the tests that stand them on the town are
//! ignored: they were laid out for the 56 downloaded things at two and a
//! half times their size, which were made three times it that day, and
//! many no longer fit (`cargo test --lib premade_check -- --ignored` says
//! which). Lay them out again before turning them on. They are written by hand, as numbers, in a
//! crate that has no models: here each of the 48 is stood on its own plot
//! of the town's map, as `stand::keep_theirs` stands it, with every
//! model's own size read out of its file, and held to the rules a thing is
//! put down by.
//!
//! **Of every lot** ([`faults`]):
//!
//! * everything on it is a piece there is, one of them a house, what goes
//!   in a wall in a wall and the rest on the ground, each under a number of
//!   its own, somewhere a thing may be said to stand (`bag::sound`);
//! * the house stands where a house may be put down (`misfit`,
//!   `house_fits_in`: the whole of it on the plot, on level land, in
//!   nothing), at the height of the land there, and a metre clear of the
//!   plot's sign;
//! * each door and window is in a wall the house has, where the wall has
//!   room for it by the rule it is dragged by (`Wall::fit`), and no two
//!   holes of a wall overlap;
//! * each thing that stands on a floor may be put down where it is with
//!   everything else down (`misfit`: on the plot, in no wall and in nothing
//!   else), on the floor that is under it, a metre clear of the sign and
//!   out of the way of a door;
//! * the middle of the plot, where its owner arrives, is free floor, and
//!   from there someone walks out of every door, on to the front edge of
//!   the plot, and to where the game offers each place of the bed and of
//!   every seat (`rest::offered`), a body's width at the least all the way;
//! * a bed and a seat are in the house, on its ground floor, with floor
//!   free beside the bed and in front of the seat ([`BESIDE`]); and so has
//!   every other seat, but a chair drawn up to a table, which has it behind
//!   it or beside it;
//! * what is painted is a part its model has, once;
//! * and it is no more than a phone draws easily ([`MOST_ON_A_PLOT`]).
//!
//! **Of all of them**: no more triangles than [`MOST_IN_ALL`], no two the
//! same, each unlike the one before it, and every house, door and window
//! Hajun has modelled somewhere among them. And every one of them stands
//! by the same rules on five other plots, turned other ways
//! ([`every_lot_stands_as_well_on_plots_turned_other_ways`]): none is
//! right only by where its own plot happens to lie.
//!
//! **The same rules hold the houses the computer's players build in House
//! Builder** (`super::designs`, since 2026-11-29), on a builder's plot as
//! the game reads it, by [`faults_with`] and a few [`Rules`] of their own:
//! more on a plot, and no bed or seat they must have. A painting on a wall
//! is held to its wall as a door or a window is, and a part of a house
//! upstairs is painted by the name the game gives it there (`plain_wall@2`,
//! [`Model::parts`]).
//!
//! The town is its map as the game reads it, and a plot is the game's own
//! (`land::read_plots`), its front and its sign with it: nothing here
//! takes where a plot's sign stands for granted but
//! [`the_sign_stands_at_the_front_left_of_a_plot_s_own_space`], which says
//! where `premade` takes it to.

use bevy::prelude::*;
use roundtown_net::At;
use roundtown_net::bag::{self, Standing};
use roundtown_net::land::{Lot, PLOTS};
use roundtown_net::premade;

use super::stand::{placed, yard_of};
use super::{
    Bounds, Height, Mount, OnWall, PIECES, PieceDef, Rooms, Span, Stop, Storey, WINDOW_SILL, Wall, floor_under, house_fits_in, misfit, pane, wall_mesh,
    wall_order,
};
use crate::island::{self, Island, glb};
use crate::land::{self, Plot};
use crate::{LAND_STEP_UP, PLAYER_HEIGHT, PLAYER_RADIUS, rest};

/// How many triangles each piece is drawn with, which is what it costs a
/// phone that draws the town 120 times a second: a chair and a lamp are
/// the dear ones. [`the_pieces_are_drawn_with_as_many_triangles_as_counted`]
/// holds these to the models. The houses of three floors and more, and the
/// furniture and things that came on 2026-11-25, are the town's plots'
/// alone, and so are the bench and the planter since 2026-12-12: nothing
/// made-up stands any of them (an eight-floor house is 3,400 triangles).
const TRIANGLES: [(&str, usize); 97] = [
    ("square_house", 144),
    ("square_house_roofless", 72),
    ("square_house_two_floor", 544),
    ("square_house_roofless_two_floor", 532),
    ("classic_door", 240),
    ("classic_door_with_window", 328),
    ("classic_double_door", 446),
    ("glass_door", 348),
    ("glass_double_door", 664),
    ("square_window", 70),
    ("wide_window", 82),
    ("singlebed", 412),
    ("doublebed", 520),
    ("cafechair", 1004),
    ("circletable", 220),
    ("cafedeskedge", 36),
    ("cafedeskcorner", 84),
    ("softcouch", 636),
    ("streetlamp", 1680),
    ("wide_roof_house", 144),
    ("square_house_three_floor", 1076),
    ("square_house_four_floor", 1542),
    ("square_house_five_floor", 2008),
    ("square_house_six_floor", 2474),
    ("square_house_seven_floor", 2940),
    ("square_house_eight_floor", 3406),
    ("square_house_nine_floor", 3872),
    ("square_house_ten_floor", 4338),
    ("square_house_roofless_three_floor", 1004),
    ("square_house_roofless_four_floor", 1476),
    ("square_house_roofless_five_floor", 1948),
    ("square_house_roofless_six_floor", 2420),
    ("square_house_roofless_seven_floor", 2892),
    ("square_house_roofless_eight_floor", 3364),
    ("square_house_roofless_nine_floor", 3836),
    ("square_house_roofless_ten_floor", 4308),
    ("end_table", 162),
    ("cabinet", 324),
    ("bathtub", 474),
    ("alarm_clock", 458),
    ("chair", 88),
    ("closed_umbrella", 436),
    ("computer_mouse", 100),
    ("cup_of_tea", 436),
    ("dumbbell", 492),
    ("empty_box", 76),
    ("frying_pan", 500),
    ("hair_dryer", 480),
    ("hamburger", 404),
    ("hand_rake", 356),
    ("mug_with_office_tool", 610),
    ("screwdriver", 344),
    ("stapler", 162),
    ("stool", 610),
    ("table", 86),
    ("tissue_box", 102),
    ("trash_bin", 238),
    ("watering_can", 554),
    ("wine_glass", 336),
    ("armchair", 162),
    ("bathroom_sink", 162),
    ("coat_rack", 378),
    ("desk", 166),
    ("desk_fan", 294),
    ("doll", 1234),
    ("dresser", 430),
    ("flowers", 496),
    ("fruit_bowl", 806),
    ("globe", 478),
    ("headphones", 472),
    ("lamp_with_shade", 786),
    ("mailbox", 242),
    ("monitor", 84),
    ("painting", 164),
    ("piggy_bank", 626),
    ("potted_plant", 390),
    ("present", 228),
    ("printer", 182),
    ("propane_tank", 1008),
    ("rubber_duck", 710),
    ("table_large_circular", 298),
    ("toilet", 404),
    ("barbecue", 655),
    ("bed", 726),
    ("ceiling_fan", 188),
    ("computer", 324),
    ("couch", 268),
    ("refrigerator", 190),
    ("rocking_chair", 668),
    ("stove", 858),
    ("treadmill", 220),
    ("grandfathers_clock", 547),
    ("safe", 222),
    ("telescope", 734),
    ("chandelier", 1204),
    ("bench", 288),
    ("planter", 622),
];
/// The most triangles one made-up plot is drawn with, and all 48 together:
/// 5,000 and 190,000 until 2026-11-25, when the floors over the ground
/// floors were furnished, which the houses of two and three floors need
/// room for (mine).
const MOST_ON_A_PLOT: usize = 6_500;
const MOST_IN_ALL: usize = 205_000;
/// The most things on one of them (30 until then), and the most plots with
/// a lamp.
const MOST_THINGS: usize = 40;
const MOST_LIT: usize = 20;

/// How near two places have to be to be the same, in metres, as `stand`
/// has it.
const SAME: f32 = 1e-3;
/// How far everything on a plot keeps from its sign, in metres.
const CLEAR_OF_THE_SIGN: f32 = 1.0;
/// How far out from the foot of a door the ground is kept clear, in
/// metres: its leaves swing 1.8 m out.
const DOOR_FRONT: f32 = 2.0;
/// How far out from a bed's side, or from a seat's front, the middle of
/// someone standing there may be for there to be floor there, in metres:
/// from just clear of it to this, a little at a time, a body being kept
/// out of the town's shape a square at a time (`island::LATTICE`).
const BESIDE: f32 = 0.8;
/// How fine the squares are that a way on foot is looked for over, in
/// metres: as fine as a body is tested against the town
/// (`island::LATTICE`).
const CELL: f32 = 0.25;
/// How far in from the edge of what a thing takes up its corners are
/// looked under for floor, in metres: what a model's box has round its
/// legs and its edges.
const OVER_FLOOR_INSET: f32 = 0.05;

/// One of the pieces as its model has it, read as the game reads it once
/// it has spawned (`super::piece_ready`): the box it fills; for what goes
/// in a wall, how much of the wall its frame takes; for a house, the boxes
/// its walls fill, in the order the game numbers them (`super::walls_of`),
/// its floors and whatever else is built into it; its triangles, and for a
/// house those of everything but its walls, which the game makes again
/// round their holes; and the names its parts are painted by.
///
/// The game takes a mesh for a wall, a floor, a frame, a roof or a gable
/// by what it, or the object it is a mesh of, is called in Blender; this
/// goes by the object's name alone, which says the same of every piece of
/// Hajun's: none has a mesh called so under an object that is not.
pub(super) struct Model {
    pub(super) def: &'static PieceDef,
    pub(super) bounds: Bounds,
    pub(super) span: Option<Span>,
    pub(super) walls: Vec<(Vec3, Vec3)>,
    pub(super) floors: Vec<(Vec3, Vec3)>,
    pub(super) fixtures: Vec<(Vec3, Vec3)>,
    pub(super) triangles: Vec<[Vec3; 3]>,
    pub(super) shell: Vec<[Vec3; 3]>,
    /// The names its parts are painted by (`super::paint::parts`): of a
    /// house, each material on each floor it is on.
    pub(super) parts: Vec<String>,
}

pub(super) fn read(def: &'static PieceDef) -> Model {
    let is_house = def.mount == Mount::House;
    let grow = |sum: Option<(Vec3, Vec3)>, (low, high): (Vec3, Vec3)| Some(sum.map_or((low, high), |(a, b): (Vec3, Vec3)| (a.min(low), b.max(high))));
    let (mut bounds, mut frame) = (None, None);
    let (mut walls, mut floors, mut fixtures) = (Vec::new(), Vec::new(), Vec::new());
    let (mut triangles, mut shell) = (Vec::new(), Vec::new());
    let mut drawn: Vec<(String, f32, f32, super::paint::Shape)> = Vec::new();
    for part in glb::read(&def.model()) {
        triangles.extend_from_slice(&part.triangles);
        if let Some(material) = &part.material {
            let (foot, top) = part.triangles.iter().flatten().fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), corner| (low.min(corner.y), high.max(corner.y)));
            let shape = match part.node.as_str() {
                node if is_house && node.starts_with("Wall") => super::paint::Shape::Wall,
                node if is_house && node.starts_with("Floor") => super::paint::Shape::Floor,
                _ => super::paint::Shape::Other,
            };
            drawn.push((material.clone(), foot, top, shape));
        }
        let corners = part.triangles.iter().flatten().map(|&corner| (corner, corner));
        let Some(filled) = corners.reduce(|(low, high), (a, b)| (low.min(a), high.max(b))) else {
            continue;
        };
        bounds = grow(bounds, filled);
        let called = |prefix: &str| part.node.starts_with(prefix);
        if called("Frame") {
            frame = grow(frame, filled);
        }
        if is_house && called("Wall") {
            walls.push(filled);
            continue;
        }
        shell.extend_from_slice(&part.triangles);
        if is_house && called("Floor") {
            floors.push(filled);
        } else if is_house && !called("Roof") && !called("Gable") {
            fixtures.push(filled);
        }
    }
    let (low, high) = bounds.unwrap_or_else(|| panic!("{} has no triangles", def.kind));
    let span = def.on_wall().then(|| {
        let (low, high) = frame.filter(|_| def.holed()).unwrap_or((low, high));
        Span::of(low, high)
    });
    walls.sort_by_key(|&(low, _)| wall_order(low));
    let drawn: Vec<super::paint::Drawn> = drawn.iter().map(|(material, foot, top, shape)| (material.as_str(), *foot, *top, *shape)).collect();
    let mut parts: Vec<String> = super::paint::parts(is_house, &floors, &drawn).into_iter().flatten().map(|(_, name)| name).collect();
    parts.sort();
    parts.dedup();
    Model {
        def,
        bounds: Bounds { low, high },
        span,
        walls,
        floors,
        fixtures,
        triangles,
        shell,
        parts,
    }
}

/// The town, to stand the lots on: its shape, as the game reads its map;
/// its plots, in Hajun's order, the plot of each number; and every piece
/// there is.
struct Town {
    island: Island,
    plots: Vec<Plot>,
    models: Vec<Model>,
}

fn town() -> Town {
    let (island, ..) = crate::roads::tests::round_town();
    let all = land::tests::plots();
    let plots: Vec<Plot> = land::in_order(&all).into_iter().map(|plot| all[plot]).collect();
    assert_eq!(plots.len(), PLOTS, "the map has not a plot for every number");
    Town {
        island,
        plots,
        models: PIECES.iter().map(read).collect(),
    }
}

/// The corners of the footprint of something as big as `bounds` that
/// stands as `place` has it, in order round it, across the ground.
pub(super) fn footprint(place: &Transform, bounds: Bounds) -> [Vec2; 4] {
    let (low, high) = (bounds.low, bounds.high);
    [(low.x, low.z), (high.x, low.z), (high.x, high.z), (low.x, high.z)].map(|(x, z)| place.transform_point(Vec3::new(x, 0.0, z)).xz())
}

/// How far apart two shapes on the ground are, each given by its corners
/// in order round it and neither with a dent in it: nothing, if they
/// overlap.
pub(super) fn apart(a: &[Vec2], b: &[Vec2]) -> f32 {
    let sides = |shape: &[Vec2]| -> Vec<(Vec2, Vec2)> { (0..shape.len()).map(|at| (shape[at], shape[(at + 1) % shape.len()])).collect() };
    let reach = |shape: &[Vec2], way: Vec2| {
        shape
            .iter()
            .map(|corner| corner.dot(way))
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(least, most), far| (least.min(far), most.max(far)))
    };
    // Apart, they are apart along the way some side of one of them looks.
    let parted = sides(a).into_iter().chain(sides(b)).any(|(from, to)| {
        let way = (to - from).perp();
        let (one, other) = (reach(a, way), reach(b, way));
        one.1 < other.0 || other.1 < one.0
    });
    if !parted {
        return 0.0;
    }
    let to_side = |point: Vec2, (from, to): (Vec2, Vec2)| {
        let along = ((point - from).dot(to - from) / (to - from).length_squared()).clamp(0.0, 1.0);
        point.distance(from + (to - from) * along)
    };
    let nearest = |points: &[Vec2], shape: &[Vec2]| {
        points
            .iter()
            .flat_map(|&point| sides(shape).into_iter().map(move |side| to_side(point, side)))
            .fold(f32::INFINITY, f32::min)
    };
    nearest(a, b).min(nearest(b, a))
}

/// A door or a window of a lot: what stands, its model, how much of its
/// wall it takes, which wall, and where on it.
struct Hung<'a> {
    stood: &'a Standing,
    model: &'a Model,
    span: Span,
    wall: usize,
    on: OnWall,
}

impl Hung<'_> {
    /// The hole it needs, as `super::carve` takes one.
    fn hole(&self) -> [f32; 4] {
        let (on, span) = (self.on, self.span);
        [on.along - span.half, on.up - span.below, on.along + span.half, on.up + span.above]
    }
}

/// Something of a lot that stands on a floor: what stands, its model,
/// where it stands in the world, its triangles there, and whether it is in
/// the house, as the game says what rides along in one that is picked up
/// (`stand::note_edits`).
struct Down<'a> {
    stood: &'a Standing,
    model: &'a Model,
    place: Transform,
    part: Vec<[Vec3; 3]>,
    inside: bool,
}

impl Down<'_> {
    fn kind(&self) -> &str {
        &self.stood.kind
    }

    /// A point of its own space, across the ground.
    fn point(&self, x: f32, z: f32) -> Vec2 {
        self.place.transform_point(Vec3::new(x, 0.0, z)).xz()
    }
}

/// What a thing is called in a fault: its kind and its number.
fn called(stood: &Standing) -> String {
    format!("{} {}", stood.kind, stood.id)
}

/// What a lot is held to beside the game's own rules: how much may stand
/// on it, and whether it is lived in, with a bed and a seat in its house.
#[derive(Clone, Copy)]
pub(super) struct Rules {
    pub(super) most_things: usize,
    pub(super) most_triangles: usize,
    pub(super) lived_in: bool,
}

/// A made-up lot's: [`MOST_THINGS`], [`MOST_ON_A_PLOT`], and lived in.
const LOTS: Rules = Rules {
    most_things: MOST_THINGS,
    most_triangles: MOST_ON_A_PLOT,
    lived_in: true,
};

/// Everything that is wrong with `lot` stood on `plot` of the town, whose
/// shape is `town`: nothing, for a lot the game would let stand.
fn faults(lot: &Lot, plot: &Plot, town: &mut Island, models: &[Model]) -> Vec<String> {
    faults_with(lot, plot, town, models, LOTS)
}

/// The same, by `rules`: for the houses of House Builder's computer players
/// too (`super::designs`), on a builder's plot.
pub(super) fn faults_with(lot: &Lot, plot: &Plot, town: &mut Island, models: &[Model], rules: Rules) -> Vec<String> {
    let mut faults: Vec<String> = Vec::new();
    let yard = yard_of(plot);
    let model_of = |kind: &str| models.iter().find(|model| model.def.kind == kind);

    // ------------------------------------------- what there is on it
    let mut ids: Vec<u32> = lot.stands.iter().map(|stood| stood.id).collect();
    ids.sort_unstable();
    if ids != (1..=lot.stands.len() as u32).collect::<Vec<_>>() {
        faults.push(format!("its things are not numbered from 1 up, each once: {ids:?}"));
    }
    if lot.stands.len() > rules.most_things {
        faults.push(format!("{} things stand on it", lot.stands.len()));
    }
    let (mut houses, mut hung, mut standing) = (Vec::new(), Vec::new(), Vec::new());
    for stood in &lot.stands {
        let Some(model) = model_of(&stood.kind) else {
            faults.push(format!("{} is no piece of the game's", called(stood)));
            continue;
        };
        if !bag::sound(&stood.at) {
            faults.push(format!("{} stands nowhere a thing may: {:?}", called(stood), stood.at));
        }
        match (model.def.mount, stood.at) {
            (Mount::House, At::Ground { x, y, z, yaw }) => houses.push((stood, model, placed(&yard, x, y, z, yaw))),
            (Mount::Floor, At::Ground { x, y, z, yaw }) => standing.push((stood, model, placed(&yard, x, y, z, yaw))),
            (Mount::Door | Mount::Window | Mount::Hanging, At::Wall { wall, along, up, face }) => {
                let on = OnWall {
                    wall: Entity::PLACEHOLDER,
                    along,
                    up,
                    face: f32::from(face),
                };
                match model.span {
                    Some(span) => hung.push(Hung {
                        stood,
                        model,
                        span,
                        wall: usize::from(wall),
                        on,
                    }),
                    None => faults.push(format!("{} has no frame", called(stood))),
                }
            }
            _ => faults.push(format!("{} stands as what it is not: {:?}", called(stood), stood.at)),
        }
    }
    let &[(_, house, home)] = houses.as_slice() else {
        faults.push(format!("{} houses stand on it", houses.len()));
        return faults;
    };
    let into_house = home.compute_affine().inverse();
    let house_shape = footprint(&home, house.bounds);

    // ------------------------------------------------------ its walls
    let against: Vec<(Vec3, Vec3)> = house.walls.iter().chain(&house.fixtures).copied().collect();
    let mut walls: Vec<Wall> = house.walls.iter().map(|&(low, high)| Wall::new(low, high, &house.floors, &against)).collect();
    for (index, opening) in hung.iter().enumerate() {
        let Some(wall) = walls.get(opening.wall) else {
            faults.push(format!("{} is in wall {}, which the house has not", called(opening.stood), opening.wall));
            continue;
        };
        let others: Vec<(OnWall, Span, bool)> = hung
            .iter()
            .enumerate()
            .filter(|&(other, beside)| other != index && beside.wall == opening.wall)
            .map(|(_, beside)| (beside.on, beside.span, beside.model.def.holed()))
            .collect();
        // Dragged to where it is, with everything else in its wall, it
        // stays where it is: a door on the floor of its storey, a window
        // at its sill.
        let (on, span, mount) = (opening.on, opening.span, opening.model.def.mount);
        let height = match mount {
            Mount::Window => Height::Share {
                share: WINDOW_SILL,
                near: on.up + (span.above - span.below) * 0.5,
            },
            _ => Height::At(on.up),
        };
        let fits = wall.fit(mount, span, height, on.along, on.face, &others);
        if !fits.is_some_and(|(along, up)| (along - on.along).abs() < SAME && (up - on.up).abs() < SAME) {
            faults.push(format!(
                "{} does not fit wall {} at {} along and {} up: the wall would have it at {fits:?}",
                called(opening.stood),
                opening.wall,
                on.along,
                on.up
            ));
        }
        // Two holes in one wall (what hangs on it is in the way of a hole,
        // and of what hangs on its face, as its wall has it above).
        let holed = |hung: &Hung| hung.model.def.holed();
        for beside in hung[index + 1..].iter().filter(|beside| beside.wall == opening.wall && holed(opening) && holed(beside)) {
            let (a, b) = (opening.hole(), beside.hole());
            if a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] {
                faults.push(format!("{} and {} overlap in wall {}", called(opening.stood), called(beside.stood), opening.wall));
            }
        }
    }
    // Each wall cut round its holes, as the game cuts it
    // (`super::carve_walls`).
    for (number, wall) in walls.iter_mut().enumerate() {
        let mut holes: Vec<[f32; 4]> = hung.iter().filter(|opening| opening.wall == number && opening.model.def.holed()).map(Hung::hole).collect();
        holes.sort_by(|a, b| a[0].total_cmp(&b[0]));
        wall.holes = holes;
    }

    // ------------------------------ everything as the town's shape has it
    // The house as `super::reshape_plot` reads it: all of it but its walls
    // in one, with the glass of its windows, and each wall on its own.
    let mut shell: Vec<[Vec3; 3]> = house.shell.iter().map(|triangle| triangle.map(|corner| home.transform_point(corner))).collect();
    for window in hung.iter().filter(|opening| opening.model.def.mount == Mount::Window) {
        if let Some(wall) = walls.get(window.wall) {
            let place = GlobalTransform::from(home * wall.place(true, window.on));
            island::add_mesh(&mut shell, &pane(window.span, wall), &place);
        }
    }
    let mut house_parts = vec![shell];
    for wall in &walls {
        let mut part = Vec::new();
        island::add_mesh(&mut part, &wall_mesh(wall), &GlobalTransform::from(home));
        house_parts.push(part);
    }
    // What feet go on: the plot's own ground, and the house's floors and
    // its stairs, at no more than `reach`. Not what stands on them: a body
    // steps up onto a low thing as it walks, and nobody is counted on to.
    let house_only: Vec<&[[Vec3; 3]]> = house_parts.iter().map(Vec::as_slice).collect();
    let underfoot = Island::of_parts_for_tests(&house_only);
    let feet_on = |at: Vec2, reach: f32| underfoot.floor(at, reach).map_or(yard.ground, |floor| floor.max(yard.ground));
    let rooms = Rooms(house.floors.clone());
    let things: Vec<Down> = standing
        .into_iter()
        .map(|(stood, model, place)| Down {
            stood,
            model,
            place,
            part: model.triangles.iter().map(|triangle| triangle.map(|corner| place.transform_point(corner))).collect(),
            // In the house: over a floor of it, its roof terrace and what is
            // on things there too.
            inside: rooms.hold(into_house.transform_point3(place.translation), house.bounds.high.y + 2.0),
        })
        .collect();
    let storeys: Vec<Storey> = house
        .floors
        .iter()
        .map(|&(low, high)| Storey {
            into: into_house,
            low,
            high,
            top: home.translation.y + high.y,
        })
        .collect();
    // The plot's sign: the box the game stands for it, and its footprint.
    let sign = land::solid(plot);
    let mut sign_shape: Vec<Vec2> = Vec::new();
    for corner in sign.iter().flatten().map(|corner| corner.xz()) {
        if sign_shape.iter().all(|had| had.distance(corner) > SAME) {
            sign_shape.push(corner);
        }
    }
    let middle_of_sign = sign_shape.iter().copied().sum::<Vec2>() / sign_shape.len().max(1) as f32;
    let round = |corner: &Vec2| (corner.x - middle_of_sign.x).atan2(corner.y - middle_of_sign.y);
    sign_shape.sort_by(|a, b| round(a).total_cmp(&round(b)));
    if sign_shape.len() != 4 {
        faults.push(format!("the sign's box has {} corners across the ground", sign_shape.len()));
        return faults;
    }

    // ------------------------------------------------------ the house
    // Where a house may be put down, with the sign and whatever stands
    // out on the lawn there already: what stands in it is carried in with
    // it (`stand::Rides`).
    let lawn: Vec<&[[Vec3; 3]]> = std::iter::once(sign.as_slice())
        .chain(things.iter().filter(|thing| !thing.inside).map(|thing| thing.part.as_slice()))
        .collect();
    town.lay_over(Some(Island::of_parts_for_tests(&lawn)));
    let (at, turn) = (home.translation, home.rotation);
    if !yard.holds_piece(at, house.bounds, turn) {
        faults.push("the house is not wholly on the plot".into());
    }
    if let Some(why) = misfit(&*town, &*town, yard, Mount::House, at, turn, house.bounds, &[]) {
        faults.push(format!("the house may not be put down where it is: {why:?}"));
    }
    match house_fits_in(town, Some(yard), house.bounds, turn, at.xz()) {
        Some(base) if (base - at.y).abs() < 0.02 => {}
        Some(base) => faults.push(format!("the house stands {} up, where the land is {base} up", at.y)),
        None => faults.push("the house does not fit where it stands".into()),
    }
    let from_the_sign = apart(&house_shape, &sign_shape);
    if from_the_sign < CLEAR_OF_THE_SIGN {
        faults.push(format!("the house is {from_the_sign} m from the sign"));
    }

    // -------------------------------------- what stands on the floors
    for (index, thing) in things.iter().enumerate() {
        // The town's shape with everything else down, as it is while this
        // one is in someone's hand: but for the small things on it, which
        // are carried with it (`stand::Rides`).
        let on_it = |other: &Down| {
            let own = thing.place.compute_affine().inverse().transform_point3(other.place.translation);
            let (low, high) = (thing.model.bounds.low, thing.model.bounds.high);
            other.model.def.small
                && own.x >= low.x
                && own.x <= high.x
                && own.z >= low.z
                && own.z <= high.z
                && own.y > low.y + 0.1
                && own.y <= high.y + 0.05
        };
        let others = things.iter().enumerate().filter(|&(other, down)| other != index && !on_it(down)).map(|(_, other)| other);
        let parts: Vec<&[[Vec3; 3]]> = std::iter::once(sign.as_slice())
            .chain(house_parts.iter().map(Vec::as_slice))
            .chain(others.clone().map(|other| other.part.as_slice()))
            .collect();
        town.lay_over(Some(Island::of_parts_for_tests(&parts)));
        // What it can be pushed flush against, as `super::stops_on` has
        // it: everything else on a floor, and the house's walls.
        let stops: Vec<Stop> = others
            .map(|other| Stop {
                place: other.place.compute_affine(),
                low: other.model.bounds.low,
                high: other.model.bounds.high,
                lines_up: true,
            })
            .chain(walls.iter().map(|wall| Stop {
                place: home.compute_affine(),
                low: wall.low,
                high: wall.high,
                lines_up: false,
            }))
            .collect();
        let (at, turn, bounds) = (thing.place.translation, thing.place.rotation, thing.model.bounds);
        if let Some(why) = misfit(&*town, &*town, yard, Mount::Floor, at, turn, bounds, &stops) {
            faults.push(format!("{} may not be put down where it is: {why:?}", called(thing.stood)));
        }
        // On its floor; or a small thing (`PieceDef::small`), on the top
        // of something else that stands there, as a finger dragging it over
        // that puts it (`super::top_under`).
        if thing.model.def.small {
            let others: Vec<&[[Vec3; 3]]> = things
                .iter()
                .enumerate()
                .filter(|&(other, _)| other != index)
                .map(|(_, other)| other.part.as_slice())
                .collect();
            let tops = Island::of_parts_for_tests(&others);
            let floor = floor_under(yard, &storeys, at.xz(), at.y + LAND_STEP_UP);
            let top = tops.floor(at.xz(), at.y + SAME).unwrap_or(f32::NEG_INFINITY).max(floor);
            if (top - at.y).abs() > 0.02 {
                faults.push(format!("{} stands {} up, where what is under it is {top} up", called(thing.stood), at.y));
            }
        } else {
            let floor = floor_under(yard, &storeys, at.xz(), at.y + LAND_STEP_UP);
            if (floor - at.y).abs() > SAME {
                faults.push(format!("{} stands {} up, where the floor under it is {floor} up", called(thing.stood), at.y));
            }
            // And the whole of it over that floor, at its corners and its
            // middle: none of it out over a stairwell, or over the hole in a
            // floor that the stairs come up through (since 2026-11-25, when
            // things first stood upstairs: a floor's box, which
            // `floor_under` goes by, takes in its holes).
            let (low, high) = (bounds.low + OVER_FLOOR_INSET, bounds.high - OVER_FLOOR_INSET);
            let over = [(low.x, low.z), (high.x, low.z), (high.x, high.z), (low.x, high.z), ((low.x + high.x) * 0.5, (low.z + high.z) * 0.5)];
            if over.iter().any(|&(x, z)| (feet_on(thing.point(x, z), at.y + 0.02) - at.y).abs() > 0.02) {
                faults.push(format!("{} stands out over no floor", called(thing.stood)));
            }
        }
        let shape = footprint(&thing.place, bounds);
        let from_the_sign = apart(&shape, &sign_shape);
        if from_the_sign < CLEAR_OF_THE_SIGN {
            faults.push(format!("{} is {from_the_sign} m from the sign", called(thing.stood)));
        }
        // On the lawn, it is clear of the house, eaves and all.
        if !thing.inside && apart(&shape, &house_shape) < 0.25 {
            faults.push(format!("{} stands on the lawn under the house", called(thing.stood)));
        }
    }

    // -------------------------------------------- walking about on it
    // The town's shape with all of it down.
    let parts: Vec<&[[Vec3; 3]]> = std::iter::once(sign.as_slice())
        .chain(house_parts.iter().map(Vec::as_slice))
        .chain(things.iter().map(|thing| thing.part.as_slice()))
        .collect();
    town.lay_over(Some(Island::of_parts_for_tests(&parts)));
    let town = &*town;
    // Whether a body with its feet at `feet` has room at `at`.
    let room = |at: Vec2, feet: f32| town.walls_round(at, &[(PLAYER_RADIUS, feet + LAND_STEP_UP, feet + PLAYER_HEIGHT)]).is_empty();
    // Where someone whose feet were at `from` has their feet at `at`, if
    // that is no more than a step up or down and a body has room there: on
    // the land, on a floor of the house or on its stairs.
    let stands_from = |at: Vec2, from: f32| {
        let feet = feet_on(at, from + LAND_STEP_UP);
        ((feet - from).abs() <= LAND_STEP_UP && room(at, feet)).then_some(feet)
    };
    let stands = |at: Vec2| stands_from(at, yard.ground);
    if stands(yard.middle).is_none() {
        faults.push("the middle of the plot, where its owner arrives, is in something".into());
    }
    // Everywhere on the plot that is walked to from its middle, a square
    // at a time, up the stairs too: each square's middle, at the height of
    // each floor a body is walked to there, where it has room.
    let across = (2.0 * yard.half / CELL).round() as usize;
    let own = yard.place();
    let into_plot = own.compute_affine().inverse();
    let spot = |column: usize, row: usize| {
        let at = |nth: usize| -yard.half + (nth as f32 + 0.5) * CELL;
        own.transform_point(Vec3::new(at(column), 0.0, at(row))).xz()
    };
    let square = |at: Vec2| {
        let here = into_plot.transform_point3(Vec3::new(at.x, yard.ground, at.y));
        let nth = |far: f32| ((far + yard.half) / CELL).floor();
        let (column, row) = (nth(here.x), nth(here.z));
        (column >= 0.0 && row >= 0.0 && column < across as f32 && row < across as f32).then_some((column as usize, row as usize))
    };
    // The heights each square has been walked to at, and whether a body
    // has room at a square at a height, asked once of each.
    let mut walked: Vec<Vec<f32>> = vec![Vec::new(); across * across];
    let mut roomy: std::collections::HashMap<(usize, i32), bool> = std::collections::HashMap::new();
    let mut next: Vec<(usize, usize, f32)> = Vec::new();
    let level = |feet: f32| (feet * 100.0).round() as i32;
    let had = |levels: &[f32], feet: f32| levels.iter().any(|&was| level(was) == level(feet));
    for (column, row) in [(across / 2 - 1, across / 2 - 1), (across / 2, across / 2 - 1), (across / 2 - 1, across / 2), (across / 2, across / 2)] {
        if let Some(feet) = stands(spot(column, row))
            && !had(&walked[row * across + column], feet)
        {
            walked[row * across + column].push(feet);
            next.push((column, row, feet));
        }
    }
    while let Some((column, row, from)) = next.pop() {
        let beside = [(column.wrapping_sub(1), row), (column + 1, row), (column, row.wrapping_sub(1)), (column, row + 1)];
        for (column, row) in beside.into_iter().filter(|&(column, row)| column < across && row < across) {
            let index = row * across + column;
            let at = spot(column, row);
            let feet = feet_on(at, from + LAND_STEP_UP);
            if (feet - from).abs() > LAND_STEP_UP || had(&walked[index], feet) {
                continue;
            }
            if *roomy.entry((index, level(feet))).or_insert_with(|| room(at, feet)) {
                walked[index].push(feet);
                next.push((column, row, feet));
            }
        }
    }
    // Most of a plot is lawn: a walk that got nowhere would say nothing.
    let afoot = walked.iter().filter(|levels| !levels.is_empty()).count();
    if afoot < across * across / 4 {
        faults.push(format!("only {afoot} squares of the plot are walked to from its middle"));
    }
    // Whether the square `at` is in has been walked to with feet within a
    // step of `feet`, or one beside it.
    let walked_to = |at: Vec2, feet: f32| {
        square(at).is_some_and(|(column, row)| {
            let about = |nth: usize| nth.saturating_sub(1)..=(nth + 1).min(across - 1);
            about(row).any(|row| about(column).any(|column| walked[row * across + column].iter().any(|&was| (was - feet).abs() <= LAND_STEP_UP)))
        })
    };
    // Out of every door, over ground that is clear and the plot's own; and
    // on to the front edge of the plot.
    let doors: Vec<&Hung> = hung.iter().filter(|opening| opening.model.def.mount == Mount::Door).collect();
    if doors.is_empty() {
        faults.push("the house has no door".into());
    }
    for door in &doors {
        let Some(wall) = walls.get(door.wall) else {
            continue;
        };
        // In the house's space, so far out from the wall's outer face.
        let out = |along: f32, far: f32| {
            let at = wall.point(along, 0.0, 0.0) - wall.way_in() * (wall.thin().1 + far);
            home.transform_point(at).xz()
        };
        for far in [1.0, DOOR_FRONT] {
            let at = out(door.on.along, far);
            if !yard.holds(at, -PLAYER_RADIUS) {
                faults.push(format!("{} opens off the plot", called(door.stood)));
            } else if !walked_to(at, yard.ground) {
                faults.push(format!("nobody walks from the middle of the plot to {far} m out of {}", called(door.stood)));
            }
        }
        let half = door.span.half;
        let front = [out(door.on.along - half, 0.0), out(door.on.along + half, 0.0), out(door.on.along + half, DOOR_FRONT), out(door.on.along - half, DOOR_FRONT)];
        for thing in things.iter().filter(|thing| !thing.inside) {
            if apart(&footprint(&thing.place, thing.model.bounds), &front) <= 0.0 {
                faults.push(format!("{} stands in front of {}", called(thing.stood), called(door.stood)));
            }
        }
        if apart(&sign_shape, &front) <= 0.0 {
            faults.push(format!("the sign stands in front of {}", called(door.stood)));
        }
    }
    if !(0..across).any(|column| !walked[column].is_empty()) {
        faults.push("nobody walks from the middle of the plot to its front edge".into());
    }
    // Nothing stands between the sign and the front edge it is read from.
    let ahead = |corner: &Vec2| (*corner - yard.middle).dot(yard.front);
    let mut fore = sign_shape.clone();
    fore.sort_by(|a, b| ahead(a).total_cmp(&ahead(b)));
    let to_the_edge = yard.front * (yard.half - ahead(&fore[0]));
    let before_the_sign = [fore[0], fore[1], fore[1] + to_the_edge, fore[0] + to_the_edge];
    for thing in &things {
        if apart(&footprint(&thing.place, thing.model.bounds), &before_the_sign) <= 0.0 {
            faults.push(format!("{} stands in front of the sign", called(thing.stood)));
        }
    }

    // Whatever stands upstairs, on a floor over the ground floor or on a
    // roof terrace, is walked up to: up the stairs, to floor beside it.
    for thing in things.iter().filter(|thing| !thing.model.def.small && thing.inside && thing.place.translation.y - home.translation.y >= 1.0) {
        let shape = footprint(&thing.place, thing.model.bounds);
        let middle = shape.iter().copied().sum::<Vec2>() / 4.0;
        let near = shape.iter().map(|corner| corner.distance(middle)).fold(0.0, f32::max) + 1.0;
        let floor = thing.place.translation.y;
        let reached = (0..across * across).any(|index| {
            walked[index].iter().any(|&feet| (feet - floor).abs() <= LAND_STEP_UP) && spot(index % across, index / across).distance(middle) <= near
        });
        if !reached {
            faults.push(format!("nobody walks up to {}", called(thing.stood)));
        }
    }

    // --------------------------------------------- resting, and floor
    // Whether there is floor beside a thing for someone who has walked
    // there to stand on: out from the point (`x`, `z`) of its edge, in its
    // own space, the way `out`, with their middle from just clear of it to
    // [`BESIDE`] out.
    let floor_beside = |thing: &Down, (x, z): (f32, f32), out: (f32, f32)| {
        let floor = thing.place.translation.y;
        (1..=7).map(|step| PLAYER_RADIUS + 0.05 * step as f32).take_while(|far| *far <= BESIDE + 1e-4).any(|far| {
            let at = thing.point(x + out.0 * far, z + out.1 * far);
            stands_from(at, floor).is_some() && walked_to(at, floor)
        })
    };
    let clear = |from: Vec3, to: Vec3| town.sweep(from, to, 0.05).is_none();
    // Which of a thing's places the game offers to someone who has walked
    // up to it (`rest::offered`): from some square walked to.
    let offered_somewhere = |thing: &Down, places: &[rest::Spot]| {
        let mut offered = vec![false; places.len()];
        for row in 0..across {
            for column in 0..across {
                let at = spot(column, row);
                if at.distance(thing.place.translation.xz()) > 6.0 {
                    continue;
                }
                for &feet in &walked[row * across + column] {
                    let you = Vec3::new(at.x, feet, at.y);
                    for place in rest::offered(you, &thing.place, &thing.model.bounds, places, false, &[], &clear) {
                        offered[place] = true;
                    }
                }
            }
        }
        offered
    };
    let (mut beds, mut seats, mut fronted) = (0, 0, 0);
    for thing in &things {
        let places = rest::spots(thing.kind());
        if places.is_empty() {
            continue;
        }
        let bounds = thing.model.bounds;
        let lain_in = places.iter().any(|place| place.pose == roundtown_net::Pose::Lie);
        // The bathtub is lain in, along it, and is no bed: floor beside one
        // of its long sides, and it counts as neither a bed nor a seat.
        if thing.kind() == "bathtub" {
            if offered_somewhere(thing, places).contains(&false) {
                faults.push(format!("nobody gets into {}", called(thing.stood)));
            }
            if !(floor_beside(thing, (0.0, bounds.low.z), (0.0, -1.0)) || floor_beside(thing, (0.0, bounds.high.z), (0.0, 1.0))) {
                faults.push(format!("there is no floor beside {}", called(thing.stood)));
            }
            continue;
        }
        let is_bed = lain_in;
        // In the house, on its ground floor.
        let housed = thing.inside && thing.place.translation.y - home.translation.y < 1.0;
        // The game offers each of its places to someone who has walked up
        // to it (`rest::offered`): from some square walked to.
        let offered = offered_somewhere(thing, places);
        if offered.contains(&false) {
            faults.push(format!("nobody gets to rest on {}: of its places, the game offers {offered:?}", called(thing.stood)));
        }
        if is_bed {
            // Floor beside it, along one of its long sides.
            if housed {
                beds += 1;
            }
            if !(floor_beside(thing, (bounds.high.x, 0.0), (1.0, 0.0)) || floor_beside(thing, (bounds.low.x, 0.0), (-1.0, 0.0))) {
                faults.push(format!("there is no floor beside {}", called(thing.stood)));
            }
            continue;
        }
        if housed {
            seats += 1;
        }
        // Floor in front of each of its places; or, of a chair drawn up to
        // a table, behind it or beside it.
        let in_front = places.iter().all(|place| floor_beside(thing, (place.at.x, bounds.low.z), (0.0, -1.0)));
        let before = thing.point(0.0, bounds.low.z - 0.1);
        let at_a_table = things.iter().any(|other| {
            let own = other.place.compute_affine().inverse().transform_point3(Vec3::new(before.x, other.place.translation.y, before.y));
            let (low, high) = (other.model.bounds.low, other.model.bounds.high);
            ["circletable", "table", "table_large_circular", "desk"].contains(&other.kind()) && own.x > low.x && own.x < high.x && own.z > low.z && own.z < high.z
        });
        let about = floor_beside(thing, (0.0, bounds.high.z), (0.0, 1.0))
            || floor_beside(thing, (bounds.high.x, 0.0), (1.0, 0.0))
            || floor_beside(thing, (bounds.low.x, 0.0), (-1.0, 0.0));
        if in_front && housed {
            fronted += 1;
        }
        if !(in_front || (at_a_table && about)) {
            faults.push(format!("there is no floor in front of {}", called(thing.stood)));
        }
    }
    if rules.lived_in && beds != 1 {
        faults.push(format!("{beds} beds stand in the house"));
    }
    if rules.lived_in && (seats == 0 || fronted == 0) {
        faults.push(format!("{seats} seats stand in the house, {fronted} of them with floor in front"));
    }

    // -------------------------------------------- paint, and triangles
    for (index, paint) in lot.paints.iter().enumerate() {
        let Some(stood) = lot.stands.iter().find(|stood| stood.id == paint.id) else {
            faults.push(format!("{:?} is painted on nothing that stands", paint.part));
            continue;
        };
        if !model_of(&stood.kind).is_some_and(|model| model.parts.contains(&paint.part)) {
            faults.push(format!("{} has no part called {:?} to paint", called(stood), paint.part));
        }
        if lot.paints[..index].iter().any(|other| other.id == paint.id && other.part == paint.part) {
            faults.push(format!("{:?} of {} is painted twice", paint.part, called(stood)));
        }
    }
    let drawn = triangles(lot);
    if drawn > rules.most_triangles {
        faults.push(format!("{drawn} triangles are drawn for it"));
    }
    faults
}

/// How many triangles `lot` is drawn with ([`TRIANGLES`]).
pub(super) fn triangles(lot: &Lot) -> usize {
    lot.stands
        .iter()
        .map(|stood| TRIANGLES.iter().find(|(kind, _)| *kind == stood.kind).map_or(usize::MAX / 64, |&(_, count)| count))
        .sum()
}

/// Holds the lots of the plots numbered `from` and after, up to `to`, each
/// on its own plot of the town.
fn check(from: usize, to: usize) {
    let mut town = town();
    let mut wrong: Vec<String> = Vec::new();
    for number in from..to {
        let lot = premade::lot(number);
        for fault in faults(&lot, &town.plots[number], &mut town.island, &town.models) {
            wrong.push(format!("plot {number} ({}'s): {fault}", lot.name));
        }
    }
    assert!(wrong.is_empty(), "{} things wrong with the made-up lots:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
#[ignore = "the made-up land fills nothing since 2026-11-25 (premade::FILLS), and was laid out for the downloads at 2.5 times their size, 3 since: lay it out again, and run this, before turning it on"]
fn the_lots_round_the_pond_stand_by_the_game_s_own_rules() {
    check(0, 12);
}

#[test]
#[ignore = "the made-up land fills nothing since 2026-11-25 (premade::FILLS), and was laid out for the downloads at 2.5 times their size, 3 since: lay it out again, and run this, before turning it on"]
fn the_lots_of_the_ring_behind_them_stand_by_the_game_s_own_rules() {
    check(12, 28);
}

#[test]
#[ignore = "the made-up land fills nothing since 2026-11-25 (premade::FILLS), and was laid out for the downloads at 2.5 times their size, 3 since: lay it out again, and run this, before turning it on"]
fn the_lots_of_the_outer_ring_stand_by_the_game_s_own_rules() {
    check(28, PLOTS);
}

#[test]
#[ignore = "the made-up land fills nothing since 2026-11-25 (premade::FILLS), and was laid out for the downloads at 2.5 times their size, 3 since: lay it out again, and run this, before turning it on"]
fn every_lot_stands_as_well_on_plots_turned_other_ways() {
    // Each is for its own plot, and stands on no other. But a plot is a
    // plot: on Hajun's 1, 6, 10, 21 and 45, which lie square to the map
    // and aslant, round the pond, behind it and in a corner of the town,
    // every one of the 48 stands by the same rules. A thread to a plot,
    // each with the town to itself.
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let plots = [0, 5, 9, 20, 44].map(|on| {
            scope.spawn(move || {
                let mut town = town();
                let mut wrong = Vec::new();
                for number in 0..PLOTS {
                    let lot = premade::lot(number);
                    for fault in faults(&lot, &town.plots[on], &mut town.island, &town.models) {
                        wrong.push(format!("the lot of plot {number} on plot {on}: {fault}"));
                    }
                }
                wrong
            })
        });
        plots.into_iter().flat_map(|plot| plot.join().unwrap_or_else(|_| vec!["a plot's check did not finish".into()])).collect()
    });
    assert!(wrong.is_empty(), "{} things wrong with the made-up lots on other plots:
{}", wrong.len(), wrong.join("
"));
}

#[test]
#[ignore = "the made-up land fills nothing since 2026-11-25 (premade::FILLS), and was laid out for the downloads at 2.5 times their size, 3 since: lay it out again, and run this, before turning it on"]
fn a_lot_the_game_would_not_let_stand_is_found_out() {
    // The same lot with one thing wrong at a time: the rules above are
    // not rules that anything passes.
    let mut town = town();
    let good = premade::lot(0);
    let mut said = |lot: &Lot| faults(lot, &town.plots[0], &mut town.island, &town.models).join("; ");
    assert_eq!(said(&good), "");
    let at = |lot: &Lot, kind: &str| lot.stands.iter().position(|stood| stood.kind == kind).unwrap_or_else(|| panic!("plot 0 has no {kind}"));
    let moved = |kind: &str, to: At| {
        let mut lot = good.clone();
        let which = at(&lot, kind);
        lot.stands[which].at = to;
        lot
    };
    let on_the_ground = |x: f32, y: f32, z: f32| At::Ground { x, y, z, yaw: 0.0 };
    // The house over the sign, and half off the plot.
    assert!(said(&moved("square_house", on_the_ground(-5.5, 0.0, -5.5))).contains("the house"));
    assert!(said(&moved("square_house", on_the_ground(9.0, 0.0, 0.0))).contains("not wholly on the plot"));
    // The bed in the house's back wall, in the couch, off the floor, and
    // out on the lawn.
    assert!(said(&moved("doublebed", on_the_ground(3.95, 0.1, 8.5))).contains("may not be put down"));
    assert!(said(&moved("doublebed", on_the_ground(-4.0, 0.1, 3.9))).contains("may not be put down"));
    assert!(said(&moved("doublebed", on_the_ground(3.95, 0.6, 7.72))).contains("where the floor under it is"));
    assert!(said(&moved("doublebed", on_the_ground(-8.0, 0.0, 0.0))).contains("0 beds stand in the house"));
    // The barbecue on its lawn against the sign, and at the foot of the door.
    assert!(said(&moved("barbecue", on_the_ground(-6.0, 0.0, -10.5))).contains("from the sign"));
    assert!(said(&moved("barbecue", on_the_ground(-2.6, 0.0, -2.5))).contains("in front of"));
    // The door where the window is, half out of the end of its wall, and
    // in a wall there is not; and a window off its sill.
    let in_a_wall = |wall: u8, along: f32, up: f32| At::Wall { wall, along, up, face: 1 };
    assert!(said(&moved("classic_door_with_window", in_a_wall(0, 2.0, 0.1))).contains("does not fit"));
    assert!(said(&moved("classic_door_with_window", in_a_wall(0, 5.2, 0.1))).contains("does not fit"));
    assert!(said(&moved("classic_door_with_window", in_a_wall(7, 0.0, 0.1))).contains("which the house has not"));
    assert!(said(&moved("wide_window", in_a_wall(3, -2.2, 2.5))).contains("does not fit"));
    // A wall where the door was: nobody gets out of the house, whose
    // floor is all that is walked to.
    let mut shut = good.clone();
    let door = at(&shut, "classic_door_with_window");
    shut.stands[door].kind = "square_window".into();
    shut.stands[door].at = in_a_wall(2, -3.0, 1.2);
    let wrong = said(&shut);
    assert!(wrong.contains("the house has no door") && wrong.contains("to its front edge") && wrong.contains("squares of the plot are walked to"), "{wrong}");
    // The couch across the doorway, inside: nobody gets out either.
    let wrong = said(&moved("softcouch", on_the_ground(-2.6, 0.1, 0.1)));
    assert!(wrong.contains("m out of classic_door_with_window") && wrong.contains("to its front edge"), "{wrong}");
    // Paint on a part its model has not, and more chairs than a phone
    // draws easily.
    let mut painted = good.clone();
    painted.paints.push(bag::Paint {
        id: 1,
        part: "plain_door".into(),
        colour: [1, 2, 3],
    });
    assert!(said(&painted).contains("no part called"));
    let mut crowded = good.clone();
    for nth in 0..3 {
        let id = crowded.stands.len() as u32 + 1;
        crowded.stands.push(Standing {
            id,
            kind: "cafechair".into(),
            at: on_the_ground(-9.0, 0.0, 2.0 + nth as f32 * 2.0),
        });
    }
    assert!(said(&crowded).contains("triangles are drawn"));

    // Upstairs, in the Two Floor House of plot 3, which stands 4.5 m to the
    // right of the middle and 4.5 m behind it, unturned: the couch over the
    // edge of the stairwell, and the desk across the top of the stairs, so
    // that nobody gets up to the rest.
    let upstairs = premade::lot(2);
    let mut said = |lot: &Lot| faults(lot, &town.plots[2], &mut town.island, &town.models).join("; ");
    assert_eq!(said(&upstairs), "");
    let moved = |kind: &str, to: At| {
        let mut lot = upstairs.clone();
        let which = lot.stands.iter().position(|stood| stood.kind == kind).unwrap_or_else(|| panic!("plot 2 has no {kind}"));
        lot.stands[which].at = to;
        lot
    };
    let (x, z) = (4.5, 4.5);
    let over = said(&moved("couch", At::Ground { x: x - 2.5, y: 5.1, z, yaw: std::f32::consts::FRAC_PI_2 }));
    assert!(over.contains("couch") && over.contains("out over no floor"), "{over}");
    let blocked = said(&moved("desk", At::Ground { x: x - 2.7, y: 5.1, z: z + 3.0, yaw: std::f32::consts::FRAC_PI_2 }));
    assert!(blocked.contains("nobody walks up to couch") && blocked.contains("nobody gets to rest on chair"), "{blocked}");
}

#[test]
fn the_sign_stands_at_the_front_left_of_a_plot_s_own_space() {
    // What `premade` takes a plot for: 24 m square about its own origin,
    // its ground at nothing, its front toward -z, and its sign a metre
    // and a half in from the front edge and from the corner on the left
    // of someone in the middle looking out over the front.
    let town = town();
    for (number, plot) in town.plots.iter().enumerate() {
        let yard = yard_of(plot);
        assert!((yard.half - 12.0).abs() < 0.01, "plot {number}: {} m to a side", 2.0 * yard.half);
        let into = yard.place().compute_affine().inverse();
        let middle = into.transform_point3(Vec3::new(plot.sign.x, plot.ground, plot.sign.y));
        assert!(middle.distance(Vec3::new(-8.97, 0.0, -10.5)) < 0.02, "plot {number}: its sign at {middle}");
        let corners: Vec<Vec3> = land::solid(plot).iter().flatten().map(|&corner| into.transform_point3(corner)).collect();
        let low = corners.iter().copied().reduce(Vec3::min).unwrap_or_default();
        let high = corners.iter().copied().reduce(Vec3::max).unwrap_or_default();
        assert!(low.distance(Vec3::new(-10.5, -0.1, -10.65)) < 0.02 && high.distance(Vec3::new(-7.44, 2.73, -10.35)) < 0.02, "plot {number}: {low} to {high}");
        // Out over the front is out of the plot, toward its street or the
        // pond: -z, and nothing of the town stands on the plot.
        let before = placed(&yard, 0.0, 0.0, -13.0, 0.0).translation.xz();
        assert!(!yard.holds(before, 0.0) && (before - plot.middle).normalize().distance(plot.front) < 1e-4, "plot {number}");
        let body = [(PLAYER_RADIUS, plot.ground + LAND_STEP_UP, plot.ground + PLAYER_HEIGHT)];
        for (x, z) in [(0.0, 0.0), (-11.0, 11.0), (11.0, 11.0), (11.0, -11.0), (-11.0, -11.0), (6.0, -6.0)] {
            let at = placed(&yard, x, 0.0, z, 0.0).translation;
            let ground = town.island.floor(at.xz(), f32::INFINITY);
            assert!(ground.is_some_and(|ground| (ground - plot.ground).abs() < 0.01), "plot {number}: {ground:?} up at {at}");
            assert!(town.island.walls_round(at.xz(), &body).is_empty(), "plot {number}: something of the town stands at {at}");
        }
    }
}

#[test]
fn the_pieces_are_drawn_with_as_many_triangles_as_counted() {
    for def in PIECES {
        let model = read(def);
        let counted = TRIANGLES.iter().find(|(kind, _)| *kind == def.kind).map(|&(_, count)| count);
        assert_eq!(Some(model.triangles.len()), counted, "{}", def.kind);
        // A house has four walls, each a box of its own, and a floor: four
        // to a storey, in the houses of three floors and more (Hajun's own,
        // 2026-11-24), but for the roof terrace's two lowest storeys, which
        // are walled as one, as in the Roof Terrace House of two.
        if def.mount == Mount::House {
            let (walls, floors) = (model.walls.len(), model.floors.len());
            assert!(walls >= 4 && walls % 4 == 0 && walls <= 4 * floors && floors > 0, "{}: {walls} walls, {floors} floors", def.kind);
        }
        assert_eq!(model.span.is_some(), def.on_wall(), "{}", def.kind);
    }
    assert_eq!(TRIANGLES.len(), PIECES.len());
}

#[test]
fn all_the_made_up_lots_together_are_light_to_draw_and_no_two_alike() {
    let lots: Vec<Lot> = (0..PLOTS).map(premade::lot).collect();
    let drawn: Vec<usize> = lots.iter().map(triangles).collect();
    let all: usize = drawn.iter().sum();
    let heaviest = drawn.iter().enumerate().max_by_key(|&(_, count)| *count).unwrap_or((0, &0));
    println!("the made-up lots: {all} triangles in all, the most on plot {}, {}", heaviest.0, heaviest.1);
    assert!(all <= MOST_IN_ALL, "{all} triangles in all");
    assert!(drawn.iter().all(|&count| count <= MOST_ON_A_PLOT), "{drawn:?}");
    let has = |lot: &Lot, kind: &str| lot.stands.iter().any(|stood| stood.kind == kind);
    let lit = lots.iter().filter(|lot| has(lot, bag::LAMP)).count();
    assert!(lit <= MOST_LIT, "{lit} plots with a lamp");
    // Every house, door and window there is stands somewhere, and so does
    // every other piece of House Builder's: what came for the town's plots
    // alone on 2026-11-25 stands on nobody's made-up land.
    for def in PIECES.iter().filter(|def| def.house_builder) {
        assert!(lots.iter().any(|lot| has(lot, def.kind)), "no made-up lot has a {}", def.kind);
    }
    // No two alike, whoever they are, and each unlike the one before it in
    // at least three ways: its house, where the house stands, which way it
    // is turned, its door, and its walls' colour.
    let is_house = |kind: &str| PIECES.iter().any(|def| def.kind == kind && def.mount == Mount::House);
    let house = |lot: &Lot| lot.stands.iter().find(|stood| is_house(&stood.kind)).cloned();
    let door = |lot: &Lot| lot.stands.iter().find(|stood| stood.kind.contains("door")).map(|stood| stood.kind.clone());
    let walls = |lot: &Lot| lot.paints.iter().find(|paint| paint.part == "plain_wall").map(|paint| paint.colour);
    let (mut flat, mut eighths) = (0, 0);
    for (number, lot) in lots.iter().enumerate() {
        assert!(lots[..number].iter().all(|other| other.stands != lot.stands), "plot {number} is another over again");
        let Some(Standing { kind, at: At::Ground { x, z, yaw, .. }, .. }) = house(lot) else {
            panic!("plot {number} has no house on the ground");
        };
        // A quarter turn or none, or an eighth.
        let quarters = yaw / std::f32::consts::FRAC_PI_2;
        if (quarters - quarters.round()).abs() > 0.01 {
            eighths += 1;
        }
        flat += usize::from(kind == "square_house_roofless");
        let Some(before) = number.checked_sub(1).map(|before| &lots[before]) else {
            continue;
        };
        let Some(Standing { kind: kind_before, at: At::Ground { x: x_before, z: z_before, yaw: yaw_before, .. }, .. }) = house(before) else {
            continue;
        };
        let differences = [kind != kind_before, (x, z) != (x_before, z_before), yaw != yaw_before, door(lot) != door(before), walls(lot) != walls(before)];
        let unlike = differences.iter().filter(|differs| **differs).count();
        assert!(unlike >= 3, "plots {} and {number} are alike in all but {unlike} ways", number - 1);
    }
    // Some turned an eighth, and the plain house and the flat one the
    // most of them.
    let square = lots.iter().filter(|lot| has(lot, "square_house")).count();
    assert!(eighths >= 4 && square >= 14 && flat >= 12, "{eighths} turned an eighth, {square} Square Houses, {flat} Flat Houses");
    // Until 2026-11-25 the first sixteen had the most in them, someone of
    // the computer's walking those alone; since the day before someone walks
    // every plot, and where each lot stands is thrown as a channel opens, so
    // that no lot is at the front.
}

#[test]
fn no_house_has_a_floor_or_a_ceiling_facing_into_itself() {
    // The game takes the space under a face that looks up for the inside
    // of something solid (`island::buried`). Each upper floor of the Square
    // Houses of three to ten floors had a piece over the foot of the stairs
    // whose underside looked up, and nobody could stand at the foot of the
    // stairs, nor go upstairs (found 2026-11-25, turned out in their .blend
    // files by `blender/turn_floors_out.py`). Of every part of every house:
    // over a flat face that looks up, the nearest face of the part, if any,
    // looks down; over one that looks down, the nearest looks up.
    let normal = |corners: &[Vec3; 3]| (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or_zero();
    let mut wrong: Vec<String> = Vec::new();
    for def in PIECES.iter().filter(|def| def.mount == Mount::House) {
        for part in glb::read(&def.model()) {
            for face in part.triangles.iter().filter(|face| normal(face).y.abs() > 0.99) {
                let middle = (face[0] + face[1] + face[2]) / 3.0;
                // The nearest face of the part straight over its middle, and
                // which way that one looks.
                let over = part
                    .triangles
                    .iter()
                    .filter(|other| normal(other).y.abs() > 0.01)
                    .filter_map(|other| {
                        let (a, b, c) = (other[0], other[1], other[2]);
                        let (along, across, to) = ((b - a).xz(), (c - a).xz(), (middle - a).xz());
                        let det = along.perp_dot(across);
                        let (u, v) = (to.perp_dot(across) / det, along.perp_dot(to) / det);
                        let inside = det.abs() > 1e-9 && u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4;
                        let height = a.y + u * (b.y - a.y) + v * (c.y - a.y);
                        (inside && height > middle.y + 1e-3).then_some((height, normal(other).y > 0.0))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                let looks_up = normal(face).y > 0.0;
                let faces_in = match over {
                    Some((_, up)) => up == looks_up,
                    None => !looks_up,
                };
                if faces_in {
                    wrong.push(format!("{}: {} at {middle}, looking {}", def.kind, part.node, if looks_up { "up" } else { "down" }));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "faces looking into what they are faces of:
{}", wrong.join("
"));
}

