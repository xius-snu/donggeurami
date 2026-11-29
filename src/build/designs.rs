//! The houses the computer's players build in House Builder (since
//! 2026-11-29; Hajun: "make the ai bots also make some kinds of various
//! houses"), laid out here, by the game's own rules and with the models
//! themselves, and written as numbers into `roundtown_net::builder`
//! (`shared/src/builder/designs.rs`), which the server builds them from
//! online and a device offline: neither has to know anything of a model.
//!
//! `RT_BAKE_DESIGNS=1 cargo test --lib designs_bake -- --nocapture` lays them
//! out again and writes the file. Without it, the test holds every design in
//! the file to the rules a lot of the town is held to
//! (`premade_check::faults_with`), stood on a builder's plot as the game reads
//! it (`homemap.glb`, `super::game_yard`): change a model, run it, and bake
//! again if it fails.
//!
//! **How one is laid out** ([`lay_out`]), for a theme of the game's
//! ([`TASTES`], in the order of `builder::THEMES`; every taste is mine): a
//! house of those the theme likes, toward the back of the plot, its front to
//! the plot's; a door in its front wall, to one side of the middle, and
//! windows round it, upstairs too; then floor by floor what the theme wants
//! of a room, its back against a wall, a table in the middle with chairs
//! drawn up to it, small things on the tops of tables and counters, a
//! painting or two on the walls, and a few things out on the lawn; and the
//! house painted in one of the theme's sets of colours, a floor at a time.
//! Each thing is tried at many places and kept at the first where the whole
//! lot still stands by the rules; one that fits nowhere is left out. Dice
//! thrown from the theme and the design's number say which house, which
//! door, where along each wall, and which colours, so that a bake comes out
//! the same every time.

use std::fmt::Write as _;

use bevy::prelude::*;
use roundtown_net::At;
use roundtown_net::bag::{Paint, Standing};
use roundtown_net::builder::{self as house_builder, Design};
use roundtown_net::land::Lot;

use super::premade_check::{self, Model, Rules};
use super::{Bounds, Height, Mount, OnWall, PIECES, Span, Wall, WINDOW_SILL, game_yard};
use crate::island::{Island, glb};
use crate::land::Plot;

/// How many designs each theme has.
const EACH: usize = 4;
/// The file they are written to, from the repository's root.
const FILE: &str = "shared/src/builder/designs.rs";
/// What a design is held to beside the game's rules: a plot of a game is
/// drawn by itself, never 48 of them at once as the town's are, and a house
/// built for a game need not be lived in (mine).
const RULES: Rules = Rules {
    most_things: 48,
    most_triangles: 16_000,
    lived_in: false,
};
/// How far a thing's back stands off the wall it is against, and how far
/// apart two things along a wall are, in metres.
const OFF_THE_WALL: f32 = 0.03;
const APART_ALONG: f32 = 0.35;
/// How far along a wall a thing that does not fit where it is tried is
/// tried again, and how many times, in metres.
const STEP_ALONG: f32 = 0.4;

/// What a theme builds: the houses it likes; its doors and windows; what
/// stands against the walls of its ground floor, and of each floor over
/// that, in the order they are tried; a table for the middle of the ground
/// floor, the seat drawn up to it, and how many; the small things on the
/// tops of its tables, desks and counters; how many paintings it hangs;
/// what stands out on its lawn; and its colours, each set the walls, the
/// roof and the floors.
struct Taste {
    name: &'static str,
    houses: &'static [&'static str],
    doors: &'static [&'static str],
    windows: &'static [&'static str],
    downstairs: &'static [&'static str],
    upstairs: &'static [&'static str],
    table: Option<(&'static str, &'static str, usize)>,
    tops: &'static [&'static str],
    paintings: usize,
    lawn: &'static [&'static str],
    coats: &'static [[[u8; 3]; 3]],
}

const CLASSIC: &[&str] = &["classic_door", "classic_door_with_window"];
const GLASS: &[&str] = &["glass_door", "glass_double_door"];
const DOUBLE: &[&str] = &["classic_double_door", "glass_double_door"];
const WINDOWS: &[&str] = &["square_window", "wide_window"];

/// Every theme's, in the order of the game's `builder::THEMES`.
const TASTES: [Taste; house_builder::THEMES as usize] = [
    Taste {
        name: "A Grandma and Grandpa",
        houses: &["square_house", "wide_roof_house", "square_house_two_floor"],
        doors: CLASSIC,
        windows: &["square_window"],
        downstairs: &["doublebed", "rocking_chair", "grandfathers_clock", "armchair", "dresser", "potted_plant", "lamp_with_shade"],
        upstairs: &["singlebed", "armchair", "cabinet", "potted_plant"],
        table: Some(("circletable", "cafechair", 2)),
        tops: &["cup_of_tea", "fruit_bowl", "flowers", "tissue_box", "alarm_clock"],
        paintings: 1,
        lawn: &["watering_can", "potted_plant", "mailbox"],
        coats: &[[[236, 222, 196], [150, 72, 54], [170, 128, 88]], [[214, 226, 206], [92, 104, 80], [186, 150, 110]]],
    },
    Taste {
        name: "A Young Girl",
        houses: &["square_house", "square_house_roofless_two_floor", "square_house_two_floor"],
        doors: CLASSIC,
        windows: WINDOWS,
        downstairs: &["singlebed", "dresser", "softcouch", "potted_plant", "present"],
        upstairs: &["desk", "chair", "dresser", "rubber_duck"],
        table: Some(("table", "chair", 2)),
        tops: &["doll", "present", "rubber_duck", "flowers", "headphones"],
        paintings: 1,
        lawn: &["flowers", "watering_can"],
        coats: &[[[247, 196, 214], [190, 110, 170], [240, 226, 232]], [[214, 200, 246], [150, 120, 210], [236, 232, 244]]],
    },
    Taste {
        name: "An Adult Man",
        houses: &["square_house_two_floor", "square_house", "square_house_three_floor"],
        doors: &["glass_door", "classic_door"],
        windows: &["wide_window"],
        downstairs: &["couch", "treadmill", "armchair", "refrigerator", "trash_bin"],
        upstairs: &["bed", "desk", "chair", "dresser", "dumbbell"],
        table: Some(("table", "chair", 2)),
        tops: &["computer", "monitor", "computer_mouse", "headphones", "mug_with_office_tool"],
        paintings: 0,
        lawn: &["barbecue", "propane_tank", "mailbox"],
        coats: &[[[140, 146, 156], [44, 52, 70], [92, 84, 76]], [[200, 204, 210], [60, 60, 66], [120, 100, 80]]],
    },
    Taste {
        name: "A Family",
        houses: &["square_house_two_floor", "square_house_roofless_two_floor", "square_house_three_floor"],
        doors: DOUBLE,
        windows: WINDOWS,
        downstairs: &["couch", "refrigerator", "stove", "cabinet", "toilet", "bathroom_sink"],
        upstairs: &["doublebed", "singlebed", "dresser", "bathtub", "doll"],
        table: Some(("table_large_circular", "chair", 4)),
        tops: &["fruit_bowl", "cup_of_tea", "wine_glass", "hamburger"],
        paintings: 1,
        lawn: &["barbecue", "mailbox", "closed_umbrella"],
        coats: &[[[246, 230, 170], [120, 150, 90], [196, 160, 120]], [[232, 210, 190], [170, 90, 70], [150, 120, 90]]],
    },
    Taste {
        name: "A Restaurant Chef",
        houses: &["wide_roof_house", "square_house", "square_house_two_floor"],
        doors: GLASS,
        windows: &["wide_window"],
        downstairs: &["stove", "refrigerator", "cafedeskedge", "cafedeskcorner", "stove", "cabinet", "trash_bin"],
        upstairs: &["bed", "armchair", "dresser"],
        table: Some(("circletable", "cafechair", 3)),
        tops: &["frying_pan", "hamburger", "fruit_bowl", "cup_of_tea", "wine_glass"],
        paintings: 0,
        lawn: &["barbecue", "propane_tank"],
        coats: &[[[244, 242, 236], [176, 40, 40], [80, 80, 84]], [[236, 236, 228], [40, 40, 44], [176, 140, 100]]],
    },
    Taste {
        name: "Cafe",
        houses: &["wide_roof_house", "square_house_roofless", "square_house"],
        doors: GLASS,
        windows: &["wide_window"],
        downstairs: &["cafedeskedge", "cafedeskcorner", "cafedeskedge", "refrigerator", "coat_rack", "potted_plant"],
        upstairs: &["cafechair", "circletable", "potted_plant"],
        table: Some(("circletable", "cafechair", 3)),
        tops: &["cup_of_tea", "cup_of_tea", "fruit_bowl", "flowers"],
        paintings: 1,
        lawn: &["closed_umbrella", "potted_plant", "streetlamp"],
        coats: &[[[214, 184, 150], [96, 62, 40], [120, 84, 56]], [[236, 226, 208], [60, 90, 70], [140, 100, 70]]],
    },
    Taste {
        name: "Bakery",
        houses: &["square_house", "wide_roof_house", "square_house_two_floor"],
        doors: CLASSIC,
        windows: WINDOWS,
        downstairs: &["stove", "cafedeskedge", "cafedeskcorner", "refrigerator", "cabinet", "trash_bin"],
        upstairs: &["bed", "dresser", "armchair"],
        table: Some(("table", "stool", 2)),
        tops: &["hamburger", "fruit_bowl", "cup_of_tea", "frying_pan"],
        paintings: 0,
        lawn: &["mailbox", "potted_plant"],
        coats: &[[[250, 214, 176], [168, 96, 60], [200, 160, 120]], [[246, 236, 210], [200, 130, 90], [170, 130, 96]]],
    },
    Taste {
        name: "Library",
        houses: &["square_house_two_floor", "square_house_three_floor", "square_house"],
        doors: &["classic_double_door", "classic_door"],
        windows: &["square_window"],
        downstairs: &["desk", "desk", "armchair", "grandfathers_clock", "cabinet", "dresser", "potted_plant"],
        upstairs: &["desk", "armchair", "telescope", "cabinet"],
        table: Some(("table", "chair", 2)),
        tops: &["globe", "lamp_with_shade", "mug_with_office_tool", "stapler", "alarm_clock"],
        paintings: 2,
        lawn: &["streetlamp", "potted_plant"],
        coats: &[[[96, 120, 96], [70, 52, 40], [130, 96, 66]], [[170, 150, 120], [80, 50, 40], [110, 80, 56]]],
    },
    Taste {
        name: "Art Gallery",
        houses: &["square_house_roofless", "wide_roof_house", "square_house"],
        doors: GLASS,
        windows: &["wide_window"],
        downstairs: &["couch", "potted_plant", "coat_rack", "potted_plant", "lamp_with_shade"],
        upstairs: &["armchair", "potted_plant"],
        table: None,
        tops: &["flowers"],
        paintings: 5,
        lawn: &["streetlamp", "potted_plant", "mailbox"],
        coats: &[[[246, 246, 244], [70, 70, 74], [200, 200, 196]], [[232, 230, 224], [30, 30, 34], [90, 90, 94]]],
    },
    Taste {
        name: "Movie Night",
        houses: &["square_house", "square_house_two_floor", "wide_roof_house"],
        doors: CLASSIC,
        windows: &["square_window"],
        downstairs: &["couch", "softcouch", "armchair", "refrigerator", "trash_bin"],
        upstairs: &["doublebed", "armchair"],
        table: Some(("table", "stool", 0)),
        tops: &["hamburger", "cup_of_tea", "wine_glass", "fruit_bowl", "monitor"],
        paintings: 1,
        lawn: &["mailbox"],
        coats: &[[[52, 58, 96], [26, 26, 34], [70, 60, 56]], [[90, 40, 50], [30, 26, 30], [60, 50, 46]]],
    },
    Taste {
        name: "Birthday Party",
        houses: &["square_house_roofless_two_floor", "square_house", "wide_roof_house"],
        doors: DOUBLE,
        windows: WINDOWS,
        downstairs: &["softcouch", "refrigerator", "present", "present", "potted_plant"],
        upstairs: &["armchair", "present", "chair"],
        table: Some(("table_large_circular", "chair", 4)),
        tops: &["present", "hamburger", "wine_glass", "cup_of_tea", "present"],
        paintings: 0,
        lawn: &["present", "closed_umbrella", "streetlamp"],
        coats: &[[[255, 220, 90], [230, 80, 120], [120, 200, 230]], [[150, 220, 160], [250, 140, 60], [240, 230, 250]]],
    },
    Taste {
        name: "Haunted House",
        houses: &["square_house_three_floor", "square_house_two_floor", "square_house"],
        doors: &["classic_door"],
        windows: &["square_window"],
        downstairs: &["grandfathers_clock", "rocking_chair", "empty_box", "cabinet", "coat_rack", "empty_box"],
        upstairs: &["bed", "rocking_chair", "empty_box", "dresser"],
        table: Some(("circletable", "chair", 1)),
        tops: &["alarm_clock", "empty_box"],
        paintings: 2,
        lawn: &["hand_rake", "trash_bin", "propane_tank"],
        coats: &[[[70, 56, 84], [30, 26, 34], [56, 50, 46]], [[90, 90, 86], [40, 36, 44], [60, 52, 50]]],
    },
    Taste {
        name: "Minimalist",
        houses: &["square_house_roofless", "square_house"],
        doors: &["glass_door"],
        windows: &["wide_window"],
        downstairs: &["singlebed", "potted_plant"],
        upstairs: &[],
        table: Some(("table", "chair", 1)),
        tops: &["cup_of_tea"],
        paintings: 0,
        lawn: &[],
        coats: &[[[250, 250, 248], [220, 220, 216], [214, 196, 170]], [[240, 240, 240], [40, 40, 40], [230, 226, 220]]],
    },
    Taste {
        name: "Summer",
        houses: &["square_house_roofless_two_floor", "square_house_roofless", "wide_roof_house"],
        doors: GLASS,
        windows: &["wide_window"],
        downstairs: &["couch", "refrigerator", "potted_plant", "rubber_duck"],
        upstairs: &["closed_umbrella", "chair", "armchair", "potted_plant"],
        table: Some(("circletable", "cafechair", 2)),
        tops: &["cup_of_tea", "fruit_bowl", "rubber_duck", "flowers"],
        paintings: 0,
        lawn: &["barbecue", "closed_umbrella", "watering_can", "flowers", "hand_rake"],
        coats: &[[[255, 236, 140], [40, 180, 190], [250, 240, 214]], [[150, 230, 230], [250, 150, 60], [246, 236, 210]]],
    },
    Taste {
        name: "Winter",
        houses: &["square_house", "square_house_two_floor", "wide_roof_house"],
        doors: CLASSIC,
        windows: &["square_window"],
        downstairs: &["softcouch", "armchair", "coat_rack", "rocking_chair", "lamp_with_shade", "present"],
        upstairs: &["doublebed", "dresser", "armchair"],
        table: Some(("table", "chair", 2)),
        tops: &["cup_of_tea", "present", "cup_of_tea"],
        paintings: 1,
        lawn: &["streetlamp", "present"],
        coats: &[[[214, 232, 246], [240, 246, 250], [150, 120, 96]], [[176, 40, 44], [236, 240, 244], [120, 90, 70]]],
    },
    Taste {
        name: "My Dream House",
        houses: &["square_house_four_floor", "square_house_roofless_three_floor", "square_house_six_floor", "square_house_three_floor"],
        doors: &["glass_double_door", "classic_double_door"],
        windows: WINDOWS,
        downstairs: &["couch", "softcouch", "refrigerator", "grandfathers_clock", "treadmill", "safe"],
        upstairs: &["doublebed", "bathtub", "telescope", "desk", "chair", "armchair"],
        table: Some(("table_large_circular", "chair", 4)),
        tops: &["computer", "wine_glass", "piggy_bank", "globe", "flowers"],
        paintings: 2,
        lawn: &["barbecue", "streetlamp", "mailbox", "closed_umbrella"],
        coats: &[[[246, 232, 196], [200, 160, 60], [236, 236, 236]], [[230, 236, 246], [60, 70, 110], [210, 200, 190]]],
    },
];

/// What a small thing is put up onto: tables, desks and counters, and
/// what else has a flat top to stand a cup on.
const HOSTS: &[&str] = &["circletable", "table", "table_large_circular", "desk", "cafedeskedge", "cafedeskcorner", "end_table", "dresser", "cabinet"];

/// Dice, thrown from a number so that the same number throws the same.
struct Dice(u64);

impl Dice {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, count: usize) -> usize {
        (self.next() % count.max(1) as u64) as usize
    }

    fn pick<'a, T>(&mut self, of: &'a [T]) -> &'a T {
        &of[self.below(of.len())]
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.next() % 10_000) as f32 / 10_000.0
    }
}

/// A builder's plot of a game as a plot of the town's (`land::Plot`), to
/// hold a design to the rules: its yard the game's (`super::game_yard`),
/// and a sign it has not, put out beyond its front corner, where nothing
/// stands.
fn builders_plot() -> Plot {
    let half = house_builder::YARD_HALF;
    let corners = [Vec2::new(-half, -half), Vec2::new(half, -half), Vec2::new(half, half), Vec2::new(-half, half)];
    Plot {
        middle: Vec2::ZERO,
        ground: 0.0,
        corners,
        ring: 0,
        front: Vec2::NEG_Y,
        street: false,
        sign: Vec2::new(half + 4.5, -(half + 4.5)),
    }
}

/// A builder's island, `homemap.glb`, as the game reads its shape.
fn builders_island() -> Island {
    let land: Vec<[Vec3; 3]> = glb::read("homemap.glb").into_iter().flat_map(|part| part.triangles).collect();
    Island::new_for_tests(&land)
}

/// Everything the designer works with: the island, the plot, and every
/// piece's model.
struct Ground {
    island: Island,
    plot: Plot,
    models: Vec<Model>,
}

impl Ground {
    fn new() -> Self {
        Self {
            island: builders_island(),
            plot: builders_plot(),
            models: PIECES.iter().map(premade_check::read).collect(),
        }
    }

    fn model(&self, kind: &str) -> &Model {
        self.models.iter().find(|model| model.def.kind == kind).unwrap_or_else(|| panic!("no piece {kind}"))
    }

    /// What is wrong with `lot` here: nothing, for one that stands.
    fn faults(&mut self, lot: &Lot) -> Vec<String> {
        premade_check::faults_with(lot, &self.plot, &mut self.island, &self.models, RULES)
    }
}

/// A lot as it is being laid out: what stands on it, and what is painted.
fn lot_of(stands: &[Standing], paints: &[Paint]) -> Lot {
    Lot {
        who: 0,
        name: String::new(),
        look: String::new(),
        stands: stands.to_vec(),
        paints: paints.to_vec(),
    }
}

/// One thing standing in a lot being laid out, where it is in the world
/// and the box it fills.
#[derive(Clone, Copy)]
struct Down {
    place: Transform,
    bounds: Bounds,
    kind: &'static str,
}

/// A lot being laid out: what stands, numbered from 1, what is painted, and
/// the house's place.
struct Laying<'g> {
    ground: &'g mut Ground,
    stands: Vec<Standing>,
    paints: Vec<Paint>,
    down: Vec<Down>,
    home: Transform,
}

impl Laying<'_> {
    /// Stands `kind` at `at` if the lot still stands with it: whether it
    /// did.
    fn try_put(&mut self, kind: &'static str, at: At) -> bool {
        let id = self.stands.len() as u32 + 1;
        self.stands.push(Standing { id, kind: kind.to_string(), at });
        let lot = lot_of(&self.stands, &self.paints);
        if self.ground.faults(&lot).is_empty() {
            if let At::Ground { x, y, z, yaw } = at {
                let place = Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw));
                let bounds = self.ground.model(kind).bounds;
                self.down.push(Down { place, bounds, kind });
            }
            return true;
        }
        self.stands.pop();
        false
    }

    /// Whether a thing of `bounds` at `place` is clear of everything that
    /// stands on its floor already, across the ground: what is tried
    /// before the rules, which take longer.
    fn clear(&self, place: &Transform, bounds: Bounds) -> bool {
        let shape = premade_check::footprint(place, bounds);
        self.down.iter().filter(|down| (down.place.translation.y - place.translation.y).abs() < 1.0).all(|down| {
            down.kind.starts_with("square_house") || down.kind == "wide_roof_house" || premade_check::apart(&shape, &premade_check::footprint(&down.place, down.bounds)) > 0.02
        })
    }
}

/// A room of the house, in its own space: the floor's top, and the inside
/// of its walls across the ground, from its low corner to its high.
#[derive(Clone, Copy, Debug)]
struct Room {
    floor: f32,
    low: Vec2,
    high: Vec2,
}

/// The rooms of a house: one to each of its floors, bottom first, the
/// inside of the walls that stand on that floor, or of a roof terrace's
/// parapets, 0.5 m in from its floor's edge where it has neither.
fn rooms_of(house: &Model) -> Vec<Room> {
    let mut floors = house.floors.clone();
    floors.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    floors.dedup_by(|above, below| (above.1.y - below.1.y).abs() < 0.05);
    floors
        .iter()
        .map(|&(low, high)| {
            let floor = high.y;
            let (mut inner_low, mut inner_high) = (Vec2::new(low.x, low.z), Vec2::new(high.x, high.z));
            let mut walled = [false; 4];
            for &(wall_low, wall_high) in house.walls.iter().chain(&house.fixtures) {
                // What stands on this floor and up past a body's height.
                if wall_low.y > floor + 0.5 || wall_high.y < floor + 1.0 {
                    continue;
                }
                let (wide, deep) = (wall_high.x - wall_low.x, wall_high.z - wall_low.z);
                let middle = (wall_low + wall_high) * 0.5;
                if wide >= deep && wide > 4.0 {
                    if middle.z < 0.0 {
                        inner_low.y = inner_low.y.max(wall_high.z);
                        walled[0] = true;
                    } else {
                        inner_high.y = inner_high.y.min(wall_low.z);
                        walled[1] = true;
                    }
                } else if deep > wide && deep > 4.0 {
                    if middle.x < 0.0 {
                        inner_low.x = inner_low.x.max(wall_high.x);
                        walled[2] = true;
                    } else {
                        inner_high.x = inner_high.x.min(wall_low.x);
                        walled[3] = true;
                    }
                }
            }
            if !walled[0] {
                inner_low.y += 0.5;
            }
            if !walled[1] {
                inner_high.y -= 0.5;
            }
            if !walled[2] {
                inner_low.x += 0.5;
            }
            if !walled[3] {
                inner_high.x -= 0.5;
            }
            Room { floor, low: inner_low, high: inner_high }
        })
        .collect()
}

/// The four sides of a room a thing stands with its back against: the
/// back, the left, the right and the front, each as where along it begins
/// and ends, the line it is on, and which way the room is from it, all in
/// the house's own space.
fn sides(room: &Room) -> [(Vec2, Vec2, Vec2); 4] {
    let (low, high) = (room.low, room.high);
    [
        (Vec2::new(low.x, high.y), Vec2::new(high.x, high.y), Vec2::NEG_Y),
        (Vec2::new(low.x, low.y), Vec2::new(low.x, high.y), Vec2::X),
        (Vec2::new(high.x, high.y), Vec2::new(high.x, low.y), Vec2::NEG_X),
        (Vec2::new(high.x, low.y), Vec2::new(low.x, low.y), Vec2::Y),
    ]
}

/// The turn about the upright that puts a thing's back (its own +z) toward
/// `back`, across the ground: a turn of `yaw` puts it at (sin, cos).
fn facing_away_from(back: Vec2) -> f32 {
    back.x.atan2(back.y)
}

/// Where along a wall from `from` toward `to`, the room `inward` of it, a
/// thing of `bounds` turned `yaw` stands with its back against it, the near
/// end of it `along` from `from`: its origin across the ground.
fn against(from: Vec2, to: Vec2, inward: Vec2, bounds: Bounds, yaw: f32, along: f32) -> Option<Vec2> {
    let way = (to - from).normalize_or_zero();
    let turn = Quat::from_rotation_y(yaw);
    let corners = [(bounds.low.x, bounds.low.z), (bounds.high.x, bounds.low.z), (bounds.high.x, bounds.high.z), (bounds.low.x, bounds.high.z)]
        .map(|(x, z)| (turn * Vec3::new(x, 0.0, z)).xz());
    let reach = |axis: Vec2| corners.iter().map(|corner| corner.dot(axis)).fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), far| (a.min(far), b.max(far)));
    let (along_low, along_high) = reach(way);
    let (in_low, _) = reach(inward);
    let length = (to - from).length();
    if along + (along_high - along_low) > length {
        return None;
    }
    Some(from + way * (along - along_low) + inward * (OFF_THE_WALL - in_low))
}

/// A thing's origin in the house's space at `at` across the ground on
/// `room`'s floor, turned `yaw`, as where it stands on the plot.
fn standing_at(home: &Transform, room: &Room, at: Vec2, yaw: f32) -> (Transform, At) {
    let place = *home * Transform::from_xyz(at.x, room.floor, at.y).with_rotation(Quat::from_rotation_y(yaw));
    let (x, y, z) = (place.translation.x, place.translation.y, place.translation.z);
    let world_yaw = place.rotation.to_euler(EulerRot::YXZ).0;
    (place, At::Ground { x, y, z, yaw: world_yaw })
}

/// Lays `kinds` out against the walls of `room`, each its back to one,
/// along the back first, then the sides and the front: each tried along its
/// wall from where the last left off, and on the next wall when it fits
/// nowhere on this one, and left out if it fits on none.
fn along_the_walls(laying: &mut Laying, room: &Room, kinds: &[&'static str], dice: &mut Dice) {
    let sides = sides(room);
    // Where along each wall the next thing goes: a little way in from its
    // start, thrown.
    let mut next: Vec<f32> = sides.iter().map(|_| dice.between(0.1, 1.2)).collect();
    let first = dice.below(4);
    'things: for &kind in kinds {
        let bounds = laying.ground.model(kind).bounds;
        for turn in 0..4 {
            let side = (first + turn) % 4;
            let (from, to, inward) = sides[side];
            let yaw = facing_away_from(-inward);
            let mut along = next[side];
            while let Some(at) = against(from, to, inward, bounds, yaw, along) {
                let (place, stood) = standing_at(&laying.home, room, at, yaw);
                if laying.clear(&place, bounds) && laying.try_put(kind, stood) {
                    // The next one along from its far end.
                    let reach = premade_check::footprint(&place, bounds)
                        .iter()
                        .map(|corner| (laying.home.compute_affine().inverse().transform_point3(Vec3::new(corner.x, 0.0, corner.y)).xz() - from).dot((to - from).normalize_or_zero()))
                        .fold(f32::NEG_INFINITY, f32::max);
                    next[side] = reach + APART_ALONG;
                    continue 'things;
                }
                along += STEP_ALONG;
            }
        }
    }
}

/// A table near the middle of `room`, and `seats` of `chair` drawn up to
/// it, each facing it: the table where it first fits, from the middle out,
/// and each chair where it fits round it. Whether the table stood.
fn round_a_table(laying: &mut Laying, room: &Room, table: &'static str, chair: &'static str, seats: usize, dice: &mut Dice) -> bool {
    let middle = (room.low + room.high) * 0.5;
    let table_bounds = laying.ground.model(table).bounds;
    let yaw = if dice.below(2) == 0 { 0.0 } else { std::f32::consts::FRAC_PI_2 };
    let tries = [Vec2::ZERO, Vec2::new(0.0, 1.5), Vec2::new(0.0, -1.5), Vec2::new(1.5, 0.0), Vec2::new(-1.5, 0.0), Vec2::new(1.5, 1.5), Vec2::new(-1.5, 1.5), Vec2::new(0.0, 3.0), Vec2::new(0.0, -3.0)];
    let Some(at) = tries.iter().map(|off| middle + *off).find(|&at| {
        let (place, stood) = standing_at(&laying.home, room, at, yaw);
        laying.clear(&place, table_bounds) && laying.try_put(table, stood)
    }) else {
        return false;
    };
    let chair_bounds = laying.ground.model(chair).bounds;
    let half = (table_bounds.high - table_bounds.low) * 0.5;
    let reach = half.x.max(half.z);
    let mut placed = 0;
    for way in [Vec2::NEG_Y, Vec2::Y, Vec2::X, Vec2::NEG_X] {
        if placed >= seats {
            break;
        }
        // Its front toward the table: its back away from it.
        let chair_yaw = facing_away_from(way);
        let out = reach + (chair_bounds.high.z - chair_bounds.low.z) * 0.5 + 0.25;
        let spot = at + way * out;
        let (place, stood) = standing_at(&laying.home, room, spot, chair_yaw);
        if laying.clear(&place, chair_bounds) && laying.try_put(chair, stood) {
            placed += 1;
        }
    }
    true
}

/// Small things up on the tops of what stands in the house to put them on
/// ([`HOSTS`]): a few to each, where the top under them is, and each where
/// the lot still stands with it.
fn on_the_tops(laying: &mut Laying, tops: &[&'static str], dice: &mut Dice) {
    if tops.is_empty() {
        return;
    }
    let hosts: Vec<Down> = laying.down.iter().copied().filter(|down| HOSTS.contains(&down.kind)).collect();
    for host in hosts {
        let shape: Vec<[Vec3; 3]> = laying
            .ground
            .model(host.kind)
            .triangles
            .iter()
            .map(|triangle| triangle.map(|corner| host.place.transform_point(corner)))
            .collect();
        let top_of = Island::of_parts_for_tests(&[shape.as_slice()]);
        let how_many = 1 + dice.below(2);
        let half = (host.bounds.high - host.bounds.low) * 0.5;
        let middle = (host.bounds.high + host.bounds.low) * 0.5;
        let spots = [Vec2::ZERO, Vec2::new(-0.45, 0.0), Vec2::new(0.45, 0.0), Vec2::new(0.0, -0.4), Vec2::new(0.0, 0.4)];
        let mut put = 0;
        for off in spots {
            if put >= how_many {
                break;
            }
            let kind = *dice.pick(tops);
            let own = Vec3::new(middle.x + off.x * half.x, 0.0, middle.z + off.y * half.z);
            let over = host.place.transform_point(own);
            let Some(top) = top_of.floor(over.xz(), host.place.translation.y + 20.0) else {
                continue;
            };
            let yaw = host.place.rotation.to_euler(EulerRot::YXZ).0;
            if laying.try_put(kind, At::Ground { x: over.x, y: top, z: over.z, yaw }) {
                put += 1;
            }
        }
    }
}

/// Paintings on the inside of the house's walls, on its ground floor: each
/// where its wall has room for it, as a finger dragging it there would put
/// it (`Wall::fit`).
fn on_the_walls(laying: &mut Laying, house: &Model, count: usize, dice: &mut Dice) {
    if count == 0 {
        return;
    }
    let painting = laying.ground.model("painting");
    let Some(span) = painting.span else {
        return;
    };
    let against: Vec<(Vec3, Vec3)> = house.walls.iter().chain(&house.fixtures).copied().collect();
    let mut hung = 0;
    let mut order: Vec<usize> = (0..house.walls.len()).collect();
    for at in (1..order.len()).rev() {
        order.swap(at, dice.below(at + 1));
    }
    for index in order {
        if hung >= count {
            break;
        }
        let (low, high) = house.walls[index];
        let wall = Wall::new(low, high, &house.floors, &against);
        let Some(&(bottom, _)) = wall.storeys.first() else {
            continue;
        };
        // The ground floor's walls alone.
        if bottom > 1.0 {
            continue;
        }
        let face = wall.inside.dot(wall.across()).signum();
        let (start, end) = wall.span();
        let others = openings_on(laying, index, house);
        let want = dice.between(start + 1.5, end - 1.5);
        let Some((along, up)) = wall.fit(Mount::Hanging, span, Height::At(bottom + 2.6), want, face, &others) else {
            continue;
        };
        if laying.try_put("painting", At::Wall { wall: index as u8, along, up, face: face as i8 }) {
            hung += 1;
        }
    }
}

/// What is already in or on wall `index` of `house`: each with how much of
/// the wall it takes, and whether it has a hole.
fn openings_on(laying: &Laying, index: usize, _house: &Model) -> Vec<(OnWall, Span, bool)> {
    laying
        .stands
        .iter()
        .filter_map(|stood| match stood.at {
            At::Wall { wall, along, up, face } if usize::from(wall) == index => {
                let model = laying.ground.model(&stood.kind);
                Some((
                    OnWall {
                        wall: Entity::PLACEHOLDER,
                        along,
                        up,
                        face: f32::from(face),
                    },
                    model.span?,
                    model.def.holed(),
                ))
            }
            _ => None,
        })
        .collect()
}

/// The door in the house's front wall, a little to one side of its middle,
/// and windows round the house on every floor that has walls: each where
/// its wall has room for it (`Wall::fit`). Whether a door went in.
fn openings(laying: &mut Laying, house: &Model, taste: &Taste, dice: &mut Dice) -> bool {
    let against: Vec<(Vec3, Vec3)> = house.walls.iter().chain(&house.fixtures).copied().collect();
    let walls: Vec<Wall> = house.walls.iter().map(|&(low, high)| Wall::new(low, high, &house.floors, &against)).collect();
    // The front wall of the ground floor: the lowest that runs across the
    // house, at the front.
    let front = walls
        .iter()
        .enumerate()
        .filter(|(_, wall)| wall.along_x() && wall.thin().0 < 0.0 && wall.storeys.first().is_some_and(|&(bottom, _)| bottom < 1.0))
        .map(|(index, _)| index)
        .next();
    let door = *dice.pick(taste.doors);
    let mut doored = false;
    if let (Some(index), Some(span)) = (front, laying.ground.model(door).span) {
        let wall = &walls[index];
        let (start, end) = wall.span();
        let side = if dice.below(2) == 0 { -1.0 } else { 1.0 };
        for off in [2.2, 2.8, 1.8, 3.4] {
            let want = (start + end) * 0.5 + side * off;
            let others = openings_on(laying, index, house);
            let bottom = wall.storeys.first().map_or(0.0, |&(bottom, _)| bottom);
            if let Some((along, up)) = wall.fit(Mount::Door, span, Height::At(bottom), want, 1.0, &others)
                && laying.try_put(door, At::Wall { wall: index as u8, along, up, face: 1 })
            {
                doored = true;
                break;
            }
        }
    }
    if !doored {
        return false;
    }
    // Windows: on each floor, one in each of a few of its walls, thrown
    // along it; fewer to a floor in a tall house, whose windows would
    // otherwise be most of what stands on its plot.
    let floors = rooms_of(house).len();
    let to_a_floor = if floors > 3 { 0.5 } else { 0.8 };
    for (index, wall) in walls.iter().enumerate() {
        for &(bottom, top) in &wall.storeys {
            if dice.between(0.0, 1.0) > to_a_floor {
                continue;
            }
            let window = *dice.pick(taste.windows);
            let Some(span) = laying.ground.model(window).span else {
                continue;
            };
            let (start, end) = wall.span();
            let near = bottom + (top - bottom) * WINDOW_SILL + (span.above - span.below) * 0.5;
            for _ in 0..3 {
                let want = dice.between(start + 1.0, end - 1.0);
                let others = openings_on(laying, index, house);
                if let Some((along, up)) = wall.fit(Mount::Window, span, Height::Share { share: WINDOW_SILL, near }, want, 1.0, &others)
                    && laying.try_put(window, At::Wall { wall: index as u8, along, up, face: 1 })
                {
                    break;
                }
            }
        }
    }
    true
}

/// `kinds` in an order thrown, and some of them left out: each design of a
/// theme something of its own (mine).
fn thinned(kinds: &[&'static str], dice: &mut Dice) -> Vec<&'static str> {
    let mut kept: Vec<&'static str> = kinds.iter().copied().filter(|_| dice.between(0.0, 1.0) < 0.85).collect();
    for at in (1..kept.len()).rev() {
        kept.swap(at, dice.below(at + 1));
    }
    if kept.is_empty() && !kinds.is_empty() {
        kept.push(*dice.pick(kinds));
    }
    kept
}

/// Things out on the lawn in front of the house: by the plot's sides and
/// along its front, each where the lot still stands with it.
fn on_the_lawn(laying: &mut Laying, kinds: &[&'static str], dice: &mut Dice) {
    let half = house_builder::YARD_HALF;
    let front_of_house = laying
        .down
        .first()
        .map_or(-2.0, |house| premade_check::footprint(&house.place, house.bounds).iter().map(|corner| corner.y).fold(f32::INFINITY, f32::min));
    for &kind in kinds {
        let bounds = laying.ground.model(kind).bounds;
        let mut stood = false;
        for _ in 0..12 {
            let side = if dice.below(2) == 0 { -1.0 } else { 1.0 };
            let x = side * dice.between(half - 4.5, half - 1.5);
            let z = dice.between(-half + 1.5, (front_of_house - 1.5).max(-half + 1.6));
            let yaw = dice.below(4) as f32 * std::f32::consts::FRAC_PI_2;
            let place = Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(yaw));
            if laying.clear(&place, bounds) && laying.try_put(kind, At::Ground { x, y: 0.0, z, yaw }) {
                stood = true;
                break;
            }
        }
        let _ = stood;
    }
}

/// The house painted in one of the theme's sets of colours: its walls, its
/// roof and its floors, on every floor, each a little lighter or darker
/// than the one under it (mine).
fn paint_the_house(laying: &mut Laying, house: &Model, taste: &Taste, dice: &mut Dice) {
    let [walls, roof, floors] = *dice.pick(taste.coats);
    for part in &house.parts {
        let (base, storey) = match part.split_once('@') {
            Some((base, storey)) => (base, storey.parse::<i32>().unwrap_or(1)),
            None => (part.as_str(), 1),
        };
        let colour = match base {
            "plain_wall" => walls,
            "plain_roof" => roof,
            "plain_floor" => floors,
            _ => continue,
        };
        let shade = 1.0 - 0.05 * (storey - 1) as f32;
        let colour = colour.map(|channel| (f32::from(channel) * shade).round().clamp(0.0, 255.0) as u8);
        laying.paints.push(Paint { id: 1, part: part.clone(), colour });
    }
}

/// The design numbered `nth` of theme `theme`: a house of the theme's,
/// furnished and painted, by the rules; `None` if no house of it would
/// take a door.
fn lay_out(ground: &mut Ground, theme: usize, nth: usize) -> Option<(Vec<Standing>, Vec<Paint>)> {
    let taste = &TASTES[theme];
    let mut dice = Dice::new((theme * 1_000 + nth) as u64 + 17);
    // The houses in turn from one thrown, until one takes a door.
    let start = dice.below(taste.houses.len());
    for turn in 0..taste.houses.len() {
        let kind = taste.houses[(start + turn + nth) % taste.houses.len()];
        let house = premade_check::read(super::PIECES.iter().find(|def| def.kind == kind).expect("a house of the game's"));
        // Toward the back of the plot, its back a metre and a half in from
        // the plot's back edge, or nearer the middle, thrown.
        let back = house_builder::YARD_HALF - dice.between(1.5, 3.5);
        let z = back - house.bounds.high.z;
        let home = Transform::from_xyz(0.0, 0.0, z);
        let at = At::Ground { x: 0.0, y: 0.0, z, yaw: 0.0 };
        let mut laying = Laying {
            ground,
            stands: Vec::new(),
            paints: Vec::new(),
            down: Vec::new(),
            home,
        };
        // The house alone, before its door, would have no door: so it is
        // stood unasked, and the two held to the rules together.
        laying.stands.push(Standing { id: 1, kind: kind.to_string(), at });
        laying.down.push(Down { place: home, bounds: house.bounds, kind });
        if !openings(&mut laying, &house, taste, &mut dice) {
            continue;
        }
        let rooms = rooms_of(&house);
        if let (Some(room), Some((table, chair, seats))) = (rooms.first(), taste.table) {
            round_a_table(&mut laying, room, table, chair, seats, &mut dice);
        }
        if let Some(room) = rooms.first() {
            let kinds = thinned(taste.downstairs, &mut dice);
            along_the_walls(&mut laying, room, &kinds, &mut dice);
        }
        for room in rooms.iter().skip(1) {
            let kinds = thinned(taste.upstairs, &mut dice);
            along_the_walls(&mut laying, room, &kinds, &mut dice);
        }
        on_the_tops(&mut laying, taste.tops, &mut dice);
        on_the_walls(&mut laying, &house, taste.paintings, &mut dice);
        on_the_lawn(&mut laying, taste.lawn, &mut dice);
        paint_the_house(&mut laying, &house, taste, &mut dice);
        let (stands, paints) = (laying.stands, laying.paints);
        let lot = lot_of(&stands, &paints);
        let faults = ground.faults(&lot);
        assert!(faults.is_empty(), "{} {nth}: {faults:?}", taste.name);
        return Some((stands, paints));
    }
    None
}

/// A design as the file has it, numbers and all.
fn written(theme: usize, stands: &[Standing], paints: &[Paint]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "    // {}", TASTES[theme].name);
    let _ = writeln!(out, "    Design {{");
    let _ = writeln!(out, "        theme: {theme},");
    let _ = writeln!(out, "        things: &[");
    for stood in stands {
        let at = match stood.at {
            At::Ground { x, y, z, yaw } => format!("At::Ground {{ x: {x:?}, y: {y:?}, z: {z:?}, yaw: {yaw:?} }}"),
            At::Wall { wall, along, up, face } => format!("At::Wall {{ wall: {wall}, along: {along:?}, up: {up:?}, face: {face} }}"),
        };
        let _ = writeln!(out, "            ({:?}, {at}),", stood.kind);
    }
    let _ = writeln!(out, "        ],");
    let _ = writeln!(out, "        coats: &[");
    for paint in paints {
        let place = stands.iter().position(|stood| stood.id == paint.id).unwrap_or(0);
        let _ = writeln!(out, "            ({place}, {:?}, {:?}),", paint.part, paint.colour);
    }
    let _ = writeln!(out, "        ],");
    let _ = writeln!(out, "    }},");
    out
}

/// A design out of the file as a lot, numbered from 1 in its order.
fn as_lot(design: &Design) -> Lot {
    let stands: Vec<Standing> = design
        .things
        .iter()
        .enumerate()
        .map(|(place, &(kind, at))| Standing { id: place as u32 + 1, kind: kind.to_string(), at })
        .collect();
    let paints: Vec<Paint> = design
        .coats
        .iter()
        .map(|&(thing, part, colour)| Paint { id: u32::from(thing) + 1, part: part.to_string(), colour })
        .collect();
    lot_of(&stands, &paints)
}

#[test]
fn the_builders_plot_is_the_game_s() {
    let plot = builders_plot();
    assert_eq!(super::stand::yard_of(&plot), game_yard());
    // Every theme a taste, and every kind one there is.
    assert_eq!(TASTES.len(), crate::builder::themes());
    for taste in &TASTES {
        let kinds = taste
            .houses
            .iter()
            .chain(taste.doors)
            .chain(taste.windows)
            .chain(taste.downstairs)
            .chain(taste.upstairs)
            .chain(taste.tops)
            .chain(taste.lawn)
            .chain(taste.table.iter().flat_map(|(table, chair, _)| [table, chair]));
        for kind in kinds {
            assert!(PIECES.iter().any(|def| def.kind == *kind), "{}: {kind}", taste.name);
        }
        for kind in taste.tops {
            assert!(PIECES.iter().any(|def| def.kind == *kind && def.small), "{}: {kind} goes on no top", taste.name);
        }
    }
}

/// Lays every design out again and writes the file, with `RT_BAKE_DESIGNS`
/// set; and whether or not, holds every design the file has to the rules.
#[test]
fn designs_bake() {
    let mut ground = Ground::new();
    if std::env::var_os("RT_BAKE_DESIGNS").is_some() {
        let mut file = String::from(
            "//! The houses the computer's players build in House Builder, written by\n//! `RT_BAKE_DESIGNS=1 cargo test --lib designs_bake` (the game's\n//! `build::designs`): **do not edit by hand**; bake them again.\n\n// Each turn is written to the bit as it was laid out: a quarter turn as\n// near a quarter of a turn as a number can be, not the constant.\n#![allow(clippy::approx_constant)]\n\nuse super::Design;\nuse crate::At;\n\npub(super) const DESIGNS: &[Design] = &[\n",
        );
        for theme in 0..TASTES.len() {
            for nth in 0..EACH {
                let started = std::time::Instant::now();
                let Some((stands, paints)) = lay_out(&mut ground, theme, nth) else {
                    println!("{} {nth}: no house took a door", TASTES[theme].name);
                    continue;
                };
                println!(
                    "{} {nth}: {} with {} things, {} painted, {} coins, {} triangles, in {:.1} s",
                    TASTES[theme].name,
                    stands[0].kind,
                    stands.len(),
                    paints.len(),
                    house_builder::cost(stands.iter().map(|stood| stood.kind.as_str())),
                    premade_check::triangles(&lot_of(&stands, &paints)),
                    started.elapsed().as_secs_f32()
                );
                file.push_str(&written(theme, &stands, &paints));
            }
        }
        file.push_str("];\n");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE);
        std::fs::write(&path, file).expect("the designs written");
        println!("written to {}: build again for the game to have them", path.display());
        return;
    }
    let designs = house_builder::designs();
    assert!(designs.len() >= TASTES.len(), "{} designs: bake them (RT_BAKE_DESIGNS=1)", designs.len());
    for (nth, design) in designs.iter().enumerate() {
        let faults = ground.faults(&as_lot(design));
        assert!(faults.is_empty(), "design {nth} ({}): {faults:?}", TASTES[usize::from(design.theme)].name);
        // Every one within the least purse there is, so that a theme's are
        // always there to be built.
        assert!(design.cost() <= house_builder::LEAST, "design {nth} costs {}", design.cost());
    }
    // Every theme has its own.
    for theme in 0..TASTES.len() {
        assert!(designs.iter().any(|design| usize::from(design.theme) == theme), "{} has no design", TASTES[theme].name);
    }
}
