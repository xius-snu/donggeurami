//! Bakes the map the computer's players walk by (`roundtown_net::nav`,
//! since 2026-11-12) out of Hajun's `pvptownmap.glb`, with the game's own
//! collision, and checks that the one built into the game and the server
//! is the map's as it is now.
//!
//! The server has no map, and a bot there has to know where it can stand,
//! where the stands, the anchors' slabs, the benches, the planters and the
//! lamps are, and where each island ends (and the pond was, until Hajun's
//! map of 2026-12-11, which has the void there and an island in it with a
//! fifth amethyst pad: `Region::Core`). So the map is read here as the game reads it
//! (`island::read_island`: every mesh but the water and the skinned), and
//! walked over a grid half a metre to a square from where everyone
//! arrives, the way a body walks: onto a square whose floor is no more
//! than a step up or down from the one it is on, where nothing reaches
//! into a body standing there, and where there is ground under all of it.
//! What that reaches is a body's to walk ([`Grid::clear`]); whatever other
//! floor there is holds a body knocked onto it, and no more.
//!
//! Since later on 2026-12-11 there are two maps, each with a grid of its
//! own: Hajun's second, `pvptownmap2.glb`, Mars, is baked the same way into
//! `shared/src/mars.nav`, its lands the teams' islands, the smaller ones,
//! the landing before each team's island, which has its amethyst pad
//! (`Region::Landing`), and the domed island in the middle.
//!
//! Since later on 2026-12-14 there is a third, `pvptownmap3.glb`, the
//! volcano, baked into `shared/src/volcano.nav`: its lands the teams'
//! islands, each one's smaller island, the island half way from each to
//! the ring round the crater (`Region::Landing`), the ring
//! (`Region::Middle`), the island in the lava (`Region::Core`), the eight
//! pillars round it (`Region::Step`) and the twelve small islands in rows
//! of three from the smaller islands in to the ring (`Region::Chain`).
//! Its lava is left out of the shape, as water is
//! (`island::LAVA_MATERIAL`): no floor, the void and nearer.
//!
//! Since 2026-12-17 there is a fourth, `pvptownmap4.glb`, the atoll, baked
//! into `shared/src/atoll.nav`: its lands the teams' islands, the smaller
//! islands on the diagonals, the two sandbars between each team's island
//! and those (`Region::Bar`), the island with an amethyst pad in from each
//! smaller island (`Region::Stone`), the island in the middle
//! (`Region::Middle`) and the stepping stone off it toward each team
//! (`Region::Landing`); and its islets, each walked as a piece of the land
//! it lies a jump off ([`islets`]).
//!
//! Since 2026-12-18 there is a fifth, `pvptownmap5.glb`, the city, baked
//! into `shared/src/city.nav`: its lands the teams' round roofs, the roofs
//! with a sapphire pad on the axes, the two bare roofs beside each team's
//! (`Region::Bar`, numbered as the atoll's sandbars), the roof with an
//! amethyst pad in from each team's (`Region::Landing`), the bare red roof
//! between the middle and each roof with a sapphire pad
//! (`Region::Stone`) and the middle (`Region::Middle`); each roof flat to
//! its edge since Hajun's export of 2026-12-19, and until then sunk half a
//! metre inside its rim and walked with it as one ([`step_of`]).
//!
//! **After Hajun exports any of the maps again**, `cargo test --lib` fails here
//! until its grid is baked again: `RT_BAKE_NAV=1 cargo test --lib nav_bake`
//! writes `shared/src/arena.nav`, `mars.nav`, `volcano.nav`, `atoll.nav` and `city.nav`,
//! the next build has them built in, and the server has to be deployed with
//! them, as with any other of the maps' numbers it goes by.

use std::collections::{HashMap, VecDeque};

use roundtown_net::nav::{CELL, FLOOR_BASE, Grid, Nav, Region};
use roundtown_net::{ArenaMap, Layout, MIDDLE_PAD, PAD_TOP};

use super::*;
use crate::LAND_STEP_UP;
use crate::island::{LATTICE, LAVA_MATERIAL, WATER_MATERIAL, glb};
/// How much room a body is left beyond its own width, in metres, by what
/// stands on the map, for a bot to walk past it without brushing it.
const ROOM: f32 = 0.1;
/// How far each way from a body's middle there has to be ground under it,
/// in metres: most of its width, so that it stands on the island and not
/// over its edge.
const FOOTING: f32 = 0.3;
/// How far from land a body walks, a floor still takes that land's name,
/// in metres: the rim of an island, which holds a body and is not walked,
/// is that island's.
const NAMED_WITHIN: f32 = 1.5;

/// How far from the middle of an islet's top a body may be put down on it
/// to begin walking it, at the most, as a share of how far its top
/// reaches ([`islets`]): some have a palm in their very middle.
const ISLET_SEED_WITHIN: f32 = 0.6;
/// How big an object's top is at the most, across the ground from its
/// middle, for it to be an islet ([`islets`]), in metres: the atoll's
/// reach 2 and 3 m, the stepping stones off its middle 2.08 (walked from a
/// seed of their own), and its smaller islands 10.3.
const ISLET_REACH: f32 = 3.5;
/// How far from an islet's middle the land it is a piece of is looked for,
/// in metres ([`islets`]): the atoll's are 2.4 to 5.6 m of void from what
/// they lie by, and 3 m across at the most.
const ISLET_LAND_WITHIN: f32 = 12.0;

/// How high a step up or down the grid of `arena`'s map is walked by as it
/// is baked, in metres: a body's ([`LAND_STEP_UP`]), but on a map whose
/// land is sunk inside rims ([`Layout::sunk`]), from which a bridge is laid
/// and onto which a person jumps: [`CITY_STEP`], so that a roof and its rim
/// are one land to the computer's players, whose own bodies step up 0.51 m
/// (`bots::STEP`), and the bridge from the rim is theirs to get to. Mine.
/// The city's roofs were so from 2026-12-18 until Hajun's export of
/// 2026-12-19, flat since ("no more edge rises on top of buildings"), and
/// no map's land is sunk now: every grid is baked by a body's step.
fn step_of(arena: ArenaMap) -> f32 {
    if arena.layout().sunk > 0.0 { CITY_STEP } else { LAND_STEP_UP }
}
/// The step of a map whose land is sunk inside rims ([`step_of`]): the
/// city's rims were 0.5 m over their roofs, and this is under the
/// computer's players' own step. (Each anchor's foot there is two steps
/// of a quarter of a metre, as a body steps anywhere: Mars's foot.)
const CITY_STEP: f32 = 0.505;

/// The islets of `arena`'s map, as the middles of their tops and how far
/// those reach: every object of it whose top faces up at the height of its
/// land, 0.3 m either way, and reaches no further than [`ISLET_REACH`]
/// across the ground. The atoll's (since 2026-12-17): small round islands
/// about its sandbars, its smaller islands and its islands with an
/// amethyst pad, a jump off each, which no walk from the land reaches.
/// Each is walked as a piece of the land it lies by ([`bake`]), so that a
/// body knocked onto one stands on it and not on that land across the
/// void, and its way back is a jump ([`Nav::hops`]).
fn islets(arena: ArenaMap) -> Vec<(Vec2, f32)> {
    let parts = glb::read_venue(Venue::Arena(arena));
    let solid: Vec<glb::Part> = parts
        .into_iter()
        .filter(|part| !part.skinned)
        .filter(|part| !part.material.as_deref().is_some_and(|material| is_material(material, WATER_MATERIAL) || is_material(material, LAVA_MATERIAL)))
        .collect();
    let mut found = Vec::new();
    for triangles in glb::objects(&solid) {
        let tops: Vec<&[Vec3; 3]> = triangles
            .iter()
            .filter(|[a, b, c]| (*b - *a).cross(*c - *a).normalize_or_zero().y >= 50f32.to_radians().cos())
            .collect();
        let area = |[a, b, c]: &[Vec3; 3]| (*b - *a).cross(*c - *a).length() * 0.5;
        let whole: f32 = tops.iter().map(|triangle| area(triangle)).sum();
        if whole < 5.0 {
            continue;
        }
        let middle = tops.iter().map(|triangle| (triangle[0] + triangle[1] + triangle[2]).xz() / 3.0 * area(triangle)).sum::<Vec2>() / whole;
        let corners = || tops.iter().flat_map(|triangle| triangle.iter());
        let reach = corners().map(|corner| corner.xz().distance(middle)).fold(0.0, f32::max);
        let (low, high) = corners().fold((f32::MAX, f32::MIN), |(low, high), corner| (low.min(corner.y), high.max(corner.y)));
        let top = island::LAND_TOP_OF_THE_ISLANDS;
        if reach <= ISLET_REACH && low >= top - 0.3 && high <= top + 0.3 {
            found.push((middle, reach));
        }
    }
    found
}

/// The shape of the map `arena` as the game has it, stood as high as the
/// game stands it: every mesh of it but the water and the lava, which a
/// body goes through, and the skinned, which are bodies; and a map over the
/// void, as every one of Bridge Wars' is ([`Island::over_the_void`]), whose
/// columns with nothing in them from [`FLOOR_BASE`] up to a metre and a
/// floor lower down are nothing (since later on 2026-12-19: the ledges past
/// the city's middle roof's cut corners).
fn map(arena: ArenaMap) -> Island {
    let parts = glb::read_venue(Venue::Arena(arena));
    let corners: Vec<[Vec3; 3]> = parts
        .iter()
        .filter(|part| !part.skinned)
        .filter(|part| !part.material.as_deref().is_some_and(|material| is_material(material, WATER_MATERIAL) || is_material(material, LAVA_MATERIAL)))
        .flat_map(|part| part.triangles.iter().copied())
        .collect();
    Island::new(&corners).over_the_void()
}

/// The grid of the map `arena` as it is now, as far out from its middle as
/// its layout's `reach`.
fn bake(arena: ArenaMap) -> Grid {
    let map = map(arena);
    let layout = arena.layout();
    let step = step_of(arena);
    let half = layout.reach;
    let side = (2.0 * half / CELL).round() as usize;
    let mut grid = Grid::blank_on(arena, side, side, Vec2::splat(-half));
    let index_of = |at: Vec2| grid.index(at).expect("on the grid");

    // Whether anything on the map fills a square of the lattice bodies are
    // kept out of walls on, at a body's heights over a floor: asked once
    // for each square and floor, however many places near it are tried.
    let mut filled: HashMap<(i32, i32, i32), bool> = HashMap::new();
    let mut fits = |at: Vec2, floor: f32| -> bool {
        let reach = PLAYER_RADIUS + ROOM;
        let first = ((at - reach) / LATTICE).floor().as_ivec2();
        let last = ((at + reach) / LATTICE).floor().as_ivec2();
        for row in first.y..=last.y {
            for column in first.x..=last.x {
                let low = IVec2::new(column, row).as_vec2() * LATTICE;
                if at.distance(at.clamp(low, low + LATTICE)) >= reach {
                    continue;
                }
                let key = (column, row, (floor * 100.0).round() as i32);
                let full = *filled
                    .entry(key)
                    .or_insert_with(|| map.blocked(low + LATTICE * 0.5, floor + step, floor + PLAYER_HEIGHT));
                if full {
                    return false;
                }
            }
        }
        true
    };
    let footed = |at: Vec2, floor: f32| -> bool {
        [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].into_iter().all(|way| {
            map.floor(at + way * FOOTING, floor + step)
                .is_some_and(|beside| (floor - beside).abs() <= step)
        })
    };

    // Where the walking begins: where everyone arrives, the smaller
    // islands' open ground, and on the town's map the path round the void
    // in the middle, on each of its four arcs since Hajun's export of
    // 2026-12-13 (on the diagonals, where the void runs out between the
    // arcs since then, until then), and the island in the void, by its pad (the pond's
    // floor, until the map of 2026-12-11: a pocket nobody walked into or
    // out of); on Mars, each landing by its pad, the middle island by its
    // own, under its dome, and each landing with a rock on it 6 m in from
    // its middle toward the middle of the map, between the rock and the
    // dome (since Hajun's export of 2026-12-12; its middle is the rock's);
    // and on the town's map, since Hajun's last export of 2026-12-13
    // (23:59), each of its four stone steps round the island in the void,
    // on the diagonals, by its middle. On the volcano (since later on
    // 2026-12-14): each of the eight pieces of land round its crater,
    // half way across it; the island in its lava by its pad; each of
    // its eight pillars, its four islands half way and its twelve small
    // islands by its middle. On the atoll (since 2026-12-17): the island
    // in the middle by its pad, each stepping stone off it and each
    // sandbar by its middle, and each island with an amethyst pad by its
    // pad; and once all that is walked, each of its islets ([`islets`]).
    // On the city (since 2026-12-18): the roof in the middle and each roof
    // with an amethyst pad by its pad, and each bare roof by its middle.
    let mut seeds: Vec<(Vec2, Region)> = Vec::new();
    for seat in 0..ARENA_SEATS {
        let at = island::arrival(Venue::Arena(arena), seat).translation.xz();
        seeds.push((at, Region::Team(arena_team(seat))));
    }
    // (Each of the smaller islands 4 m from its pad toward the middle of
    // the map, and the path round the void in the middle of each of its
    // arcs, inside its amethyst pad.)
    for island in 0..4 {
        let pad = layout.sapphire_pads[island];
        seeds.push((pad - pad.normalize() * 4.0, Region::Sapphire(island as u8)));
        match arena {
            ArenaMap::Town => {
                let angle = island as f32 * std::f32::consts::TAU / 4.0;
                seeds.push((Vec2::from_angle(angle) * rules::TOWN_ZOMBIE_RING, Region::Middle));
                seeds.push((layout.steps[island], Region::Step(island as u8)));
            }
            ArenaMap::Mars => {
                seeds.push((layout.amethyst_pads[island], Region::Landing(island as u8)));
                let stone = layout.stones[island];
                seeds.push((stone - stone.normalize() * 6.0, Region::Stone(island as u8)));
            }
            ArenaMap::Volcano => {
                // (Its middle is eight pieces of land, the channels of
                // lava between them: the four toward the teams' islands,
                // and the four between, each by its amethyst pad.)
                let angle = island as f32 * std::f32::consts::TAU / 4.0;
                seeds.push((Vec2::from_angle(angle) * rules::VOLCANO_ZOMBIE_RING, Region::Middle));
                seeds.push((layout.amethyst_pads[island], Region::Middle));
                seeds.push((layout.halfway[island], Region::Landing(island as u8)));
            }
            ArenaMap::Atoll => {
                seeds.push((layout.halfway[island], Region::Landing(island as u8)));
                seeds.push((layout.stones[island], Region::Stone(island as u8)));
                for bar in [2 * island, 2 * island + 1] {
                    seeds.push((layout.bars[bar], Region::Bar(bar as u8)));
                }
            }
            ArenaMap::City => {
                seeds.push((layout.amethyst_pads[island], Region::Landing(island as u8)));
                seeds.push((layout.stones[island], Region::Stone(island as u8)));
                for bar in [2 * island, 2 * island + 1] {
                    seeds.push((layout.bars[bar], Region::Bar(bar as u8)));
                }
            }
        }
    }
    if arena == ArenaMap::Volcano {
        seeds.extend(layout.steps.iter().enumerate().map(|(step, &at)| (at, Region::Step(step as u8))));
        seeds.extend(layout.chains.iter().enumerate().map(|(place, &at)| (at, Region::Chain(place as u8))));
    }
    seeds.push((
        layout.amethyst_pads[MIDDLE_PAD],
        if matches!(arena, ArenaMap::Mars | ArenaMap::Atoll | ArenaMap::City) { Region::Middle } else { Region::Core },
    ));

    let mut walked: Vec<Option<(f32, Region)>> = vec![None; side * side];
    let mut waiting: VecDeque<usize> = VecDeque::new();
    for (at, region) in seeds {
        let index = index_of(at);
        let middle = grid.centre(index);
        let floor = map.floor(middle, 3.0).unwrap_or_else(|| panic!("nothing to stand on at {middle}, for {region:?}"));
        assert!(fits(middle, floor) && footed(middle, floor), "no room to stand at {middle}, for {region:?}");
        if walked[index].is_none() {
            walked[index] = Some((floor, region));
            waiting.push_back(index);
        }
    }
    // (The islets after the rest: what each is a piece of is what was
    // walked nearest it.)
    let mut islets_left = if arena == ArenaMap::Atoll { islets(arena) } else { Vec::new() };
    loop {
    while let Some(index) = waiting.pop_front() {
        let (floor, region) = walked[index].expect("walked");
        let (column, row) = ((index % side) as i32, (index / side) as i32);
        for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (c, r) = (column + dc, row + dr);
            if c < 0 || r < 0 || c as usize >= side || r as usize >= side {
                continue;
            }
            let next = r as usize * side + c as usize;
            if walked[next].is_some() {
                continue;
            }
            let at = grid.centre(next);
            // The highest floor a step reaches, and not down more than a
            // step: where a body walking can go and come back.
            let Some(there) = map.floor(at, floor + step) else {
                continue;
            };
            if floor - there > step || !fits(at, there) || !footed(at, there) {
                continue;
            }
            walked[next] = Some((there, region));
            waiting.push_back(next);
        }
    }
    if islets_left.is_empty() {
        break;
    }
    for (middle, reach) in std::mem::take(&mut islets_left) {
        // What it is a piece of: the land walked nearest it.
        let near = (ISLET_LAND_WITHIN / CELL).ceil() as i32;
        let centre = index_of(middle);
        let (column, row) = ((centre % side) as i32, (centre / side) as i32);
        let mut land: Option<(f32, Region)> = None;
        for dr in -near..=near {
            for dc in -near..=near {
                let (c, r) = (column + dc, row + dr);
                if c < 0 || r < 0 || c as usize >= side || r as usize >= side {
                    continue;
                }
                let index = r as usize * side + c as usize;
                let Some((_, region)) = walked[index] else {
                    continue;
                };
                let away = grid.centre(index).distance(middle);
                if away <= ISLET_LAND_WITHIN && land.is_none_or(|(least, _)| away < least) {
                    land = Some((away, region));
                }
            }
        }
        let Some((away, region)) = land else {
            panic!("an islet at {middle}, {reach} m across the ground, with no land within {ISLET_LAND_WITHIN} m");
        };
        // (Walked already: one of the lands, as the stepping stones off the
        // atoll's middle are, each seeded as its own.)
        if away <= reach {
            continue;
        }
        // Where to begin walking it: the square nearest its middle a body
        // stands on (a palm stands in the very middle of some).
        let within = reach * ISLET_SEED_WITHIN;
        let mut tried: Vec<usize> = Vec::new();
        let steps = (within / CELL).ceil() as i32;
        for dr in -steps..=steps {
            for dc in -steps..=steps {
                let (c, r) = (column + dc, row + dr);
                if c < 0 || r < 0 || c as usize >= side || r as usize >= side {
                    continue;
                }
                let index = r as usize * side + c as usize;
                if grid.centre(index).distance(middle) <= within {
                    tried.push(index);
                }
            }
        }
        tried.sort_by(|a, b| grid.centre(*a).distance(middle).total_cmp(&grid.centre(*b).distance(middle)).then(a.cmp(b)));
        let seed = tried.into_iter().find_map(|index| {
            let at = grid.centre(index);
            let floor = map.floor(at, island::LAND_TOP_OF_THE_ISLANDS + 0.5)?;
            (fits(at, floor) && footed(at, floor)).then_some((index, floor))
        });
        let Some((index, floor)) = seed else {
            panic!("no room to stand on the islet at {middle}, {reach} m across the ground");
        };
        walked[index] = Some((floor, region));
        waiting.push_back(index);
    }
    }

    // Every square: walked, or only a floor, which takes the name of the
    // land beside it; or nothing.
    let within = (NAMED_WITHIN / CELL).ceil() as i32;
    for row in 0..side {
        for column in 0..side {
            let index = row * side + column;
            if let Some((floor, region)) = walked[index] {
                grid.set(column, row, Some(floor), region != Region::Pocket, Some(region));
                continue;
            }
            let at = grid.centre(index);
            let Some(floor) = map.floor(at, 1.0) else {
                continue;
            };
            // (Nor a floor lower than the grid keeps one ([`FLOOR_BASE`]),
            // which it would keep at that height, where there is nothing:
            // since 2026-12-19, when Hajun's export of the city had the top
            // of its middle building two metres under its roof where the
            // roof's corners are cut, a lip of it out past each, and the
            // computer's players stepped out onto it from a corner to lay
            // a bridge, three quarters of a metre under the planks, and
            // went over, eleven of them in eight games. A body knocked
            // there goes on down past it on the server, as off any edge;
            // no other map has had such a floor. And since later that day
            // it is nothing to people either, the map read here as the
            // game reads it, [`Island::over_the_void`], which leaves no
            // such floor to come to this: kept for a shape read otherwise.)
            if floor < FLOOR_BASE {
                continue;
            }
            let mut named: Option<(f32, Region)> = None;
            for dr in -within..=within {
                for dc in -within..=within {
                    let (c, r) = (column as i32 + dc, row as i32 + dr);
                    if c < 0 || r < 0 || c as usize >= side || r as usize >= side {
                        continue;
                    }
                    let Some((_, region)) = walked[r as usize * side + c as usize] else {
                        continue;
                    };
                    let away = Vec2::new(dc as f32, dr as f32).length() * CELL;
                    if away <= NAMED_WITHIN && named.is_none_or(|(least, _)| away < least) {
                        named = Some((away, region));
                    }
                }
            }
            grid.set(column, row, Some(floor), false, named.map(|(_, region)| region));
        }
    }
    grid
}

/// No grid keeps a floor at the lowest height it keeps one, [`FLOOR_BASE`],
/// nor under it: a floor lower than that is none (since 2026-12-19, the
/// city's middle building's lips; [`bake`]).
#[test]
fn no_grid_keeps_a_floor_as_low_as_it_keeps_one() {
    for arena in ArenaMap::ALL {
        let grid = Grid::arena(arena);
        let (width, height) = grid.size();
        for row in 0..height {
            for column in 0..width {
                let at = grid.centre_of(column, row);
                assert!(grid.height(at).is_none_or(|floor| floor > FLOOR_BASE + 0.005), "{arena:?}: a floor at {:?} at {at}", grid.height(at));
            }
        }
    }
}

#[test]
fn the_grid_built_in_is_the_map_s_as_it_is() {
    for arena in ArenaMap::ALL {
        let fresh = bake(arena);
        let bytes = fresh.encode();
        let name = match arena {
            ArenaMap::Town => "arena.nav",
            ArenaMap::Mars => "mars.nav",
            ArenaMap::Volcano => "volcano.nav",
            ArenaMap::Atoll => "atoll.nav",
            ArenaMap::City => "city.nav",
        };
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("shared/src").join(name);
        if std::env::var_os("RT_BAKE_NAV").is_some() {
            std::fs::write(&file, &bytes).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
            println!("baked {} bytes into {}: build again to have it built in", bytes.len(), file.display());
            continue;
        }
        assert!(
            *Grid::arena(arena) == fresh,
            "{} is not the map shared/src/{name} was baked from: bake it again with \
             `RT_BAKE_NAV=1 cargo test --lib nav_bake`, build, and deploy the server with it",
            island::model(Venue::Arena(arena))
        );
    }
}

#[test]
fn the_map_baked_is_fourteen_lands_a_body_walks_with_a_void_in_the_middle() {
    let layout = &Layout::TOWN;
    let grid = bake(ArenaMap::Town);
    let nav = Nav::new(std::sync::Arc::new(grid.clone()));
    // How much of each land a body walks: the teams' islands, 20.8 m
    // across, less their edges, their stands, slabs and barrels; the
    // smaller islands, 24 m across; the middle, a ring from the void 27.5
    // m out to 72 m, less its benches, planters and lamps and, since
    // Hajun's export of 2026-12-13, the void between the arcs of its path
    // (out to 76 m until then, 15,005 m2; the map of 2026-12-11: its pond
    // and the path round it, in the void now, were walked until then);
    // the island in the void, 14.4 m across since Hajun's export of 23:46
    // on 2026-12-13 (12 until then), less its edge, the four walls round
    // its pad and the black stall; and since his last export that night
    // (23:59) the four stone steps round it, 34.7 m2 each, less their edges.
    let (width, height) = grid.size();
    let mut squares: HashMap<Region, usize> = HashMap::new();
    for row in 0..height {
        for column in 0..width {
            let at = grid.centre_of(column, row);
            if grid.clear(at) {
                *squares.entry(grid.region(at).expect("walked land has a name")).or_default() += 1;
            }
        }
    }
    let area = |region: Region| squares.get(&region).copied().unwrap_or(0) as f32 * CELL * CELL;
    for team in 0..4 {
        let walked = area(Region::Team(team));
        assert!((240.0..335.0).contains(&walked), "team {team}'s island: {walked} m2 walked");
        let smaller = area(Region::Sapphire(team));
        assert!((360.0..450.0).contains(&smaller), "sapphire island {team}: {smaller} m2 walked");
    }
    let middle = area(Region::Middle);
    let core = area(Region::Core);
    println!(
        "walked: the middle {middle} m2, the island in it {core}, the steps {:?}",
        (0..4).map(|island| area(Region::Step(island))).collect::<Vec<_>>()
    );
    assert!((12_000.0..13_500.0).contains(&middle), "the middle: {middle} m2 walked");
    assert!((60.0..140.0).contains(&core), "the island in the middle: {core} m2 walked");
    for island in 0..4 {
        let step = area(Region::Step(island));
        assert!((15.0..35.0).contains(&step), "step {island}: {step} m2 walked");
    }
    assert_eq!(area(Region::Pocket), 0.0, "nothing walked that cannot be walked out of");
    assert_eq!(squares.len(), 14, "{:?}", squares.keys().collect::<Vec<_>>());
    assert_eq!(Region::lands(ArenaMap::Town).len(), 14);
    // In the very middle, the island and its pad, and round it the void
    // to the ring 27.5 m out, where the pond was; and since Hajun's
    // export of 2026-12-13 the ring is four arcs, one toward each team's
    // island, with the void between them on the diagonals from the rim
    // out to the road, 44 m out, and the road all the way round. Since
    // his export of 23:59 that night, on each diagonal a stone step 11.3 m
    // out, level with the island and the path since his export of 00:19
    // (at the road's height until then, which he had not meant), the void
    // either side of it and beyond it out to the road.
    assert_eq!(grid.region(Vec2::ZERO), Some(Region::Core));
    assert!(grid.clear(Vec2::ZERO) && grid.height(Vec2::ZERO) == Some(PAD_TOP));
    for angle in 0..16 {
        let way = Vec2::from_angle(angle as f32 * std::f32::consts::TAU / 16.0);
        let voids: &[f32] = if angle % 4 == 2 { &[7.7, 15.0, 20.0, 25.0, 27.0] } else { &[7.7, 12.0, 20.0, 27.0] };
        for &far in voids {
            assert!(grid.height(way * far).is_none(), "ground {far} m out at {:?}", way * far);
        }
        if angle % 4 == 2 {
            let island = ((angle - 2) / 4) as u8;
            let step = way * 11.3;
            assert!(grid.clear(step) && grid.region(step) == Some(Region::Step(island)), "the step at {step}");
            assert!(
                grid.height(step).is_some_and(|top| (top - island::LAND_TOP_OF_THE_ISLANDS).abs() < 0.03),
                "the step at {step}: {:?}",
                grid.height(step)
            );
            assert_eq!(grid.land(Region::Step(island)), layout.steps[usize::from(island)]);
            for far in [28.5, 33.0, 38.0, 43.0] {
                assert!(grid.height(way * far).is_none(), "ground in the gap {far} m out at {:?}", way * far);
            }
        } else {
            assert_eq!(grid.region(way * 28.5), Some(Region::Middle), "{:?}", way * 28.5);
        }
        assert!(grid.clear(way * 50.0) && grid.region(way * 50.0) == Some(Region::Middle), "the road at {:?}", way * 50.0);
    }
    // No land is joined to any other until something is built, but the
    // island in the void and each stone step round it, a jump apart (since
    // Hajun's last export of 2026-12-13).
    for (n, &a) in Region::LANDS.iter().enumerate() {
        for &b in &Region::LANDS[n + 1..] {
            let hop = matches!((a, b), (Region::Core, Region::Step(_)));
            assert_eq!(nav.joined(a, b), hop, "{a:?} and {b:?}");
            assert!(!nav.walked_between(a, b), "{a:?} and {b:?} are walked between");
        }
        assert_eq!(grid.region(nav.heart(a)), Some(a));
    }
    // A way in over each step: a bridge of 14 m or so from the corner of
    // an arc of the path to the step's point, and a jump of some 2.3 m
    // in from the step's inner edge to the island, which is a way on to
    // its pad, and back.
    assert_eq!(nav.hops().len(), 4, "{:?}", nav.hops());
    for (island, hop) in nav.hops().iter().enumerate() {
        let (step, pad) = (Region::Step(island as u8), layout.amethyst_pads[MIDDLE_PAD]);
        assert_eq!(grid.region(hop.a_in), Some(step));
        assert_eq!(grid.region(hop.b_in), Some(Region::Core));
        assert!((2.0..2.8).contains(&hop.length()), "the jump from step {island}: {} m", hop.length());
        let middle = layout.steps[island];
        let corner = Vec2::from_angle(0.25).rotate(middle.normalize()) * 30.0;
        assert_eq!(grid.region(corner), Some(Region::Middle));
        let span = grid.span_on(Region::Middle, step, corner, middle, 0.0).expect("a span to a step");
        assert!((12.0..16.5).contains(&span.length()), "{} m to step {island}", span.length());
        let mut stepped = nav.clone();
        for index in 0..=span.planks() {
            stepped.hear(4, 0, index as u16, span.rung(index));
        }
        assert!(stepped.joined(Region::Middle, step) && stepped.joined(Region::Middle, Region::Core));
        assert!(!stepped.connected(corner, pad) && stepped.path(corner, pad).is_none());
        let over = stepped.crossing(corner, pad, 6.0).expect("a jump on the way in");
        assert_eq!((over.a_in, over.b_in), (hop.a_in, hop.b_in));
        let back = stepped.crossing(pad, corner, 6.0).expect("and on the way out");
        assert_eq!((back.a_in, back.b_in), (hop.b_in, hop.a_in));
        assert_eq!(stepped.hole(corner, pad, 6.0), None, "nothing to mend");
    }
    // Everywhere the game sends a body, it can walk: where everyone
    // arrives, every pad, and beside every shop.
    for seat in 0..ARENA_SEATS {
        let at = island::arrival(Venue::Arena(ArenaMap::Town), seat).translation.xz();
        assert!(grid.clear(at), "seat {seat} arrives at {at}, which is not walked");
        // The island's top, or the shop's outline painted 2 cm over it.
        let floor = grid.height(at).expect("a floor where a body walks");
        assert!((floor - island::LAND_TOP_OF_THE_ISLANDS).abs() < 0.03, "seat {seat} arrives {floor} m up");
    }
    for (pads, name) in [(&layout.pads[..], "a team's"), (&layout.sapphire_pads[..], "a sapphire"), (&layout.amethyst_pads[..], "an amethyst")] {
        for &pad in pads {
            assert!(grid.clear(pad), "{name} pad at {pad} is not walked");
            assert_eq!(grid.height(pad), Some(PAD_TOP));
        }
    }
    assert_eq!(grid.region(layout.amethyst_pads[MIDDLE_PAD]), Some(Region::Core));
    for team in 0..ARENA_TEAMS {
        assert_eq!(grid.region(layout.amethyst_pads[team]), Some(Region::Middle));
        for shop in [layout.shops[team], layout.upgrade_shops[team]] {
            let stand = grid.nearest_clear(shop, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the shop at {shop}"));
            assert!(stand.distance(shop) < rules::SHOP_SLACK - 1.0, "the shop at {shop} is served from {stand}");
            assert_eq!(grid.region(stand), Some(Region::Team(team as u8)));
            // And from where the team arrives there is a way to it, to
            // the pad, and to beside the anchor.
            let from = island::arrival(Venue::Arena(ArenaMap::Town), team).translation.xz();
            for to in [stand, layout.pads[team]] {
                let way = nav.path(from, to).unwrap_or_else(|| panic!("no way from {from} to {to}"));
                assert_eq!(way.last(), Some(&to));
            }
        }
        let anchor = layout.anchors[team];
        assert!(!grid.clear(anchor), "team {team}'s anchor is walked through");
        let beside = grid.nearest_clear(anchor, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the anchor at {anchor}"));
        assert!(beside.distance(anchor) < rules::REACH + ANCHOR_RADIUS, "the anchor at {anchor} is {} m from {beside}", beside.distance(anchor));
    }
    // What stands on the map is walked round: the stands either side of
    // an island's middle, the lamp on each axis in the middle, a bench
    // and a planter's bushes (its bed, half a metre high, is walked onto
    // since Hajun's export of 2026-12-13), and the walls round the
    // middle island's pad; and its pad is walked to from its shore.
    assert!(!grid.clear(Vec2::new(5.3, 125.0)) && !grid.clear(Vec2::new(-5.3, 125.0)));
    assert!(!grid.clear(Vec2::new(0.0, 43.3)));
    assert!(!grid.clear(Vec2::new(32.5, 8.0)), "a bench");
    assert!(!grid.clear(Vec2::new(33.2, 12.8)), "a planter's bushes");
    for angle in [22.5f32, 112.5, 202.5, 292.5] {
        let wall = Vec2::from_angle(angle.to_radians()) * 4.36;
        assert!(!grid.clear(wall), "the wall at {angle} degrees, {wall}");
    }
    // The star's eight spans: each team's island to the middle, 42.6 m of
    // void and a metre of shore, and each smaller island to it, 41 m and
    // the same (43.6 and 37 until Hajun's export of 2026-12-13, which
    // brought the islands 5 m in and cut the middle back 4); all of a
    // length, by the map's four-fold symmetry. And
    // since 2026-12-11 the four ways in off the ring to the island in the
    // void, one on each team's side: 20.6 m of void and a metre of shore,
    // one buy of bridge (21.5 until Hajun's export of 23:46 on 2026-12-13,
    // which has the island 1.2 m bigger).
    for team in 0..4u8 {
        let span = grid.span(Region::Team(team), Region::Middle, 0.0).expect("a span to the middle");
        assert!((span.length() - 43.6).abs() < 0.6, "team {team}: {} m", span.length());
        assert_eq!(grid.region(span.from), Some(Region::Team(team)));
        assert_eq!(grid.region(span.to), Some(Region::Middle));
        assert!(span.planks() <= 34 && span.length() <= 2.0 * rules::BRIDGE_A_BUY);
        let back = grid.span(Region::Middle, Region::Sapphire(team), 0.0).expect("a span to a smaller island");
        assert!((back.length() - 42.0).abs() < 0.9, "sapphire {team}: {} m", back.length());
        assert!(back.length() <= 2.0 * rules::BRIDGE_A_BUY);
        // To either side of the middle line as well.
        for aside in [-2.5, 2.5] {
            assert!(grid.span(Region::Team(team), Region::Middle, aside).is_some());
        }
        let side = layout.islands[usize::from(team)];
        for aside in [-4.0, 0.0, 4.0] {
            let inward = grid.span_on(Region::Middle, Region::Core, side, Vec2::ZERO, aside).expect("a span to the island in the middle");
            assert_eq!(grid.region(inward.from), Some(Region::Middle));
            assert_eq!(grid.region(inward.to), Some(Region::Core));
            assert!(inward.length() <= rules::BRIDGE_A_BUY, "team {team}, {aside} aside: {} m", inward.length());
            if aside == 0.0 {
                assert!((inward.length() - 21.6).abs() < 0.6, "team {team}: {} m", inward.length());
            }
            let outward = grid.span_on(Region::Core, Region::Middle, Vec2::ZERO, side, aside).expect("a span off the island");
            assert_eq!(grid.region(outward.from), Some(Region::Core));
            assert_eq!(grid.region(outward.to), Some(Region::Middle));
        }
    }
    // The ring and the island in it have one middle: no span between their
    // middles, only from a side.
    assert!(grid.span(Region::Middle, Region::Core, 0.0).is_none());
    // Laid, a span joins its two lands, and the way from the island to a
    // pad in the middle goes over it and round the lamp; and with a span
    // laid in off the ring, on to the pad in the void.
    let mut built = nav.clone();
    let span = grid.span(Region::Team(0), Region::Middle, 0.0).unwrap();
    for index in 0..=span.planks() {
        built.hear(4, 0, index as u16, span.rung(index));
    }
    assert!(built.joined(Region::Team(0), Region::Middle) && !built.joined(Region::Team(1), Region::Middle));
    let from = island::arrival(Venue::Arena(ArenaMap::Town), 0).translation.xz();
    let walk = |nav: &Nav, to: Vec2| -> f32 {
        let way = nav.path(from, to).unwrap_or_else(|| panic!("no way to {to}"));
        let mut at = from;
        let mut walked = 0.0;
        for &point in &way {
            assert!(nav.line(at, point), "{at} to {point}");
            walked += at.distance(point);
            at = point;
        }
        walked
    };
    let walked = walk(&built, layout.amethyst_pads[0]);
    assert!((89.0..99.0).contains(&walked), "{walked} m to the pad, as the crow flies {}", from.distance(layout.amethyst_pads[0]));
    // From the arc of the path toward team 0's island to the next, round
    // the void between them: out over the road at the gap's end, 44 m out
    // and more, where it is no jump, and back in.
    let (arc, next) = (Vec2::new(0.0, rules::TOWN_ZOMBIE_RING), Vec2::new(rules::TOWN_ZOMBIE_RING, 0.0));
    let way = built.path(arc, next).expect("a way round the gap");
    let mut at = arc;
    let mut round = 0.0;
    for &point in &way {
        assert!(built.line(at, point), "{at} to {point}");
        round += at.distance(point);
        at = point;
    }
    let furthest = way.iter().map(|point| point.length()).fold(0.0f32, f32::max);
    assert!(round > 1.3 * arc.distance(next) && furthest > 43.5, "{round} m round, out to {furthest} m");
    assert!(!built.joined(Region::Middle, Region::Core) && built.path(from, layout.amethyst_pads[MIDDLE_PAD]).is_none());
    let inward = grid.span_on(Region::Middle, Region::Core, layout.islands[0], Vec2::ZERO, 0.0).unwrap();
    for index in 0..=inward.planks() {
        built.hear(4, 1, index as u16, inward.rung(index));
    }
    assert!(built.joined(Region::Team(0), Region::Core) && built.joined(Region::Middle, Region::Core));
    let walked = walk(&built, layout.amethyst_pads[MIDDLE_PAD]);
    assert!((119.0..135.0).contains(&walked), "{walked} m to the pad in the void, as the crow flies {}", from.length());
    println!(
        "the grid: {} bytes baked; a team's island {:.0} m2, a smaller one {:.0}, the middle {:.0}, the island in it {:.0}; a span {:.1} m, one in to that island {:.1} m",
        grid.encode().len(),
        area(Region::Team(0)),
        area(Region::Sapphire(0)),
        middle,
        core,
        span.length(),
        inward.length()
    );
}

#[test]
fn mars_is_seventeen_lands_a_body_walks_with_the_void_between_them() {
    // Hajun's second map (since later on 2026-12-11): the four teams'
    // islands on the diagonals, 20 m across, less their edges, their
    // stands, slabs and barrels; the four smaller islands on the axes and
    // the four landings, 15 m across; the middle island, 30 m across since
    // Hajun's export of 2026-12-12 (27 until then), less its edge and the
    // walls round its pad, under its dome; and since that export the four
    // landings with a rock on each, 20 m across, less the rock.
    let layout = &Layout::MARS;
    let grid = bake(ArenaMap::Mars);
    assert_eq!(grid.map(), ArenaMap::Mars);
    let nav = Nav::new(std::sync::Arc::new(grid.clone()));
    let (width, height) = grid.size();
    let mut squares: HashMap<Region, usize> = HashMap::new();
    for row in 0..height {
        for column in 0..width {
            let at = grid.centre_of(column, row);
            if grid.clear(at) {
                *squares.entry(grid.region(at).expect("walked land has a name")).or_default() += 1;
            }
        }
    }
    let area = |region: Region| squares.get(&region).copied().unwrap_or(0) as f32 * CELL * CELL;
    for team in 0..4 {
        let walked = area(Region::Team(team));
        assert!((240.0..300.0).contains(&walked), "team {team}'s island: {walked} m2 walked");
        let smaller = area(Region::Sapphire(team));
        assert!((140.0..175.0).contains(&smaller), "sapphire island {team}: {smaller} m2 walked");
        let landing = area(Region::Landing(team));
        assert!((140.0..175.0).contains(&landing), "team {team}'s landing: {landing} m2 walked");
        let stone = area(Region::Stone(team));
        assert!((180.0..300.0).contains(&stone), "the landing with a rock on it before sapphire island {team}: {stone} m2 walked");
    }
    let middle = area(Region::Middle);
    assert!((480.0..600.0).contains(&middle), "the middle: {middle} m2 walked");
    assert_eq!(area(Region::Pocket), 0.0, "nothing walked that cannot be walked out of");
    assert_eq!(squares.len(), 17, "{:?}", squares.keys().collect::<Vec<_>>());
    assert_eq!(Region::lands(ArenaMap::Mars).len(), 17);
    // No land is joined to any other until something is built.
    for (n, &a) in Region::lands(ArenaMap::Mars).iter().enumerate() {
        for &b in &Region::lands(ArenaMap::Mars)[n + 1..] {
            assert!(!nav.joined(a, b), "{a:?} and {b:?} are one");
        }
        assert_eq!(grid.region(nav.heart(a)), Some(a));
    }
    // Everywhere the game sends a body, it can walk: where everyone
    // arrives, every pad, beside every shop and every anchor.
    for seat in 0..ARENA_SEATS {
        let at = island::arrival(Venue::Arena(ArenaMap::Mars), seat).translation.xz();
        assert!(grid.clear(at), "seat {seat} arrives at {at}, which is not walked");
        let floor = grid.height(at).expect("a floor where a body walks");
        assert!((floor - island::LAND_TOP_OF_THE_ISLANDS).abs() < 0.03, "seat {seat} arrives {floor} m up");
        assert_eq!(grid.region(at), Some(Region::Team(arena_team(seat))));
    }
    for (pads, name) in [(&layout.pads[..], "a team's"), (&layout.sapphire_pads[..], "a sapphire"), (&layout.amethyst_pads[..], "an amethyst")] {
        for &pad in pads {
            assert!(grid.clear(pad), "{name} pad at {pad} is not walked");
            assert_eq!(grid.height(pad), Some(PAD_TOP));
        }
    }
    // The fifth amethyst pad in the middle, under the dome; the other four
    // each on its team's landing.
    assert_eq!(grid.region(layout.amethyst_pads[MIDDLE_PAD]), Some(Region::Middle));
    for team in 0..ARENA_TEAMS {
        assert_eq!(grid.region(layout.amethyst_pads[team]), Some(Region::Landing(team as u8)));
        for shop in [layout.shops[team], layout.upgrade_shops[team]] {
            let stand = grid.nearest_clear(shop, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the shop at {shop}"));
            assert!(stand.distance(shop) < rules::SHOP_SLACK - 1.0, "the shop at {shop} is served from {stand}");
            assert_eq!(grid.region(stand), Some(Region::Team(team as u8)));
            let from = island::arrival(Venue::Arena(ArenaMap::Mars), team).translation.xz();
            for to in [stand, layout.pads[team]] {
                let way = nav.path(from, to).unwrap_or_else(|| panic!("no way from {from} to {to}"));
                assert_eq!(way.last(), Some(&to));
            }
        }
        let anchor = layout.anchors[team];
        assert!(!grid.clear(anchor), "team {team}'s anchor is walked through");
        let beside = grid.nearest_clear(anchor, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the anchor at {anchor}"));
        assert!(beside.distance(anchor) < rules::REACH + ANCHOR_RADIUS, "the anchor at {anchor} is {} m from {beside}", beside.distance(anchor));
    }
    // The walls round the middle pad are walked round, with ways in
    // between them, and the dome over it is no floor.
    let ring: Vec<bool> = (0..72)
        .map(|k| grid.clear(Vec2::from_angle(k as f32 * std::f32::consts::TAU / 72.0) * 9.25))
        .collect();
    let (walls, ways) = (ring.iter().filter(|clear| !**clear).count(), ring.iter().filter(|clear| **clear).count());
    assert!(walls > 20 && ways > 10, "{walls} of 72 points round the pad in a wall, {ways} not");
    for k in 0..16 {
        let at = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.0) * 5.0;
        assert_eq!(grid.height(at), Some(island::LAND_TOP_OF_THE_ISLANDS), "the dome taken for floor at {at}");
    }
    // Each rock stands on its landing's middle, walked round: nothing of
    // it walked, and its landing walked all round it.
    for (island, &stone) in layout.stones.iter().enumerate() {
        assert!(!grid.clear(stone), "the rock before sapphire island {island} is walked through at {stone}");
        for k in 0..8 {
            let at = stone + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 8.0) * 5.5;
            let near = grid.nearest_clear(at, 1.5).unwrap_or_else(|| panic!("nowhere to walk round the rock at {at}"));
            assert_eq!(grid.region(near), Some(Region::Stone(island as u8)), "round the rock at {at}");
        }
    }
    // The spans a team builds: to its landing, and on in to the middle;
    // to a smaller island, and from it to a landing; from the middle to
    // a landing with a rock on it, and on from there to its smaller
    // island.
    let mut lengths = Vec::new();
    let mut stepping = Vec::new();
    for team in 0..4u8 {
        let out = grid.span(Region::Team(team), Region::Landing(team), 0.0).expect("a span to its landing");
        assert_eq!(grid.region(out.from), Some(Region::Team(team)));
        assert_eq!(grid.region(out.to), Some(Region::Landing(team)));
        assert!(out.length() <= 2.0 * rules::BRIDGE_A_BUY, "team {team}: {} m to its landing", out.length());
        let on = grid.span(Region::Landing(team), Region::Middle, 0.0).expect("a span from the landing to the middle");
        assert_eq!(grid.region(on.to), Some(Region::Middle));
        assert!(on.length() <= rules::BRIDGE_A_BUY, "team {team}: {} m from its landing to the middle", on.length());
        // (Over two buys since Hajun's export of 2026-12-12, 49 m of void
        // and the ends on land: 39 until then.)
        let smaller = grid.span(Region::Team(team), Region::Sapphire(team), 0.0).expect("a span to a smaller island");
        assert!(smaller.length() <= 3.0 * rules::BRIDGE_A_BUY, "team {team}: {} m to sapphire {team}", smaller.length());
        let aside = grid.span(Region::Sapphire(team), Region::Landing(team), 0.0).expect("a span from a smaller island to a landing");
        lengths.push((out.length(), on.length(), smaller.length(), aside.length()));
        let step = grid.span(Region::Middle, Region::Stone(team), 0.0).expect("a span from the middle to a landing with a rock");
        assert!(step.length() <= 6.0, "{} m from the middle to the landing before sapphire island {team}", step.length());
        let onward = grid.span(Region::Stone(team), Region::Sapphire(team), 0.0).expect("a span from a landing with a rock to its smaller island");
        assert_eq!(grid.region(onward.from), Some(Region::Stone(team)));
        assert_eq!(grid.region(onward.to), Some(Region::Sapphire(team)));
        assert!(onward.length() <= 2.0 * rules::BRIDGE_A_BUY, "{} m from the landing to sapphire island {team}", onward.length());
        let beside = grid.span(Region::Landing(team), Region::Stone(team), 0.0).expect("a span from a landing to a landing with a rock");
        stepping.push((step.length(), onward.length(), beside.length()));
    }
    // Laid, the way from the island over its landing to the pad in the
    // middle goes over both.
    let mut built = nav.clone();
    let out = grid.span(Region::Team(0), Region::Landing(0), 0.0).unwrap();
    for index in 0..=out.planks() {
        built.hear(4, 0, index as u16, out.rung(index));
    }
    assert!(built.joined(Region::Team(0), Region::Landing(0)) && !built.joined(Region::Team(0), Region::Middle));
    let on = grid.span(Region::Landing(0), Region::Middle, 0.0).unwrap();
    for index in 0..=on.planks() {
        built.hear(4, 1, index as u16, on.rung(index));
    }
    assert!(built.joined(Region::Team(0), Region::Middle));
    let from = island::arrival(Venue::Arena(ArenaMap::Mars), 0).translation.xz();
    let way = built.path(from, layout.amethyst_pads[MIDDLE_PAD]).expect("a way to the middle pad");
    let walked: f32 = std::iter::once(from).chain(way.iter().copied()).collect::<Vec<_>>().windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    println!(
        "Mars: {} bytes baked; a team's island {:.0} m2, a smaller one {:.0}, a landing {:.0}, one with a rock {:.0}, the middle {:.0}; {walls} of 72 in the walls; spans (out, on, smaller, aside) {lengths:.1?}, (middle to a rock's landing, on to its smaller island, a landing to it) {stepping:.1?}; {walked:.1} m walked to the middle pad",
        grid.encode().len(),
        area(Region::Team(0)),
        area(Region::Sapphire(0)),
        area(Region::Landing(0)),
        area(Region::Stone(0)),
        middle,
    );
}

#[test]
fn the_volcano_is_thirty_four_lands_with_lava_in_its_crater() {
    // Hajun's third map (since later on 2026-12-14): the four teams'
    // islands on the axes, 20 m across, less their edges, their stands,
    // slabs and barrels; each one's smaller island, 11 to 12 m across;
    // the island half way from each to the middle, 9 m; the land round
    // the crater, from 17.3 to 30 m out, in eight pieces, a channel of
    // lava between each two; the island in the lava, 12.5 m, less the
    // stall and the walls round its pad; eight pillars, 2.3 to 3.1 m;
    // and twelve small islands, 6.6 to 8.2 m.
    let layout = &Layout::VOLCANO;
    let grid = bake(ArenaMap::Volcano);
    assert_eq!(grid.map(), ArenaMap::Volcano);
    let nav = Nav::new(std::sync::Arc::new(grid.clone()));
    let (width, height) = grid.size();
    let mut squares: HashMap<Region, usize> = HashMap::new();
    for row in 0..height {
        for column in 0..width {
            let at = grid.centre_of(column, row);
            if grid.clear(at) {
                *squares.entry(grid.region(at).expect("walked land has a name")).or_default() += 1;
            }
        }
    }
    let area = |region: Region| squares.get(&region).copied().unwrap_or(0) as f32 * CELL * CELL;
    let lands = Region::lands(ArenaMap::Volcano);
    println!("walked: {:?}", lands.iter().map(|&land| (land, area(land))).collect::<Vec<_>>());
    for team in 0..4 {
        let walked = area(Region::Team(team));
        assert!((240.0..335.0).contains(&walked), "team {team}'s island: {walked} m2 walked");
        let smaller = area(Region::Sapphire(team));
        assert!((60.0..110.0).contains(&smaller), "sapphire island {team}: {smaller} m2 walked");
        let halfway = area(Region::Landing(team));
        assert!((35.0..70.0).contains(&halfway), "the island half way to team {team}'s: {halfway} m2 walked");
    }
    for step in 0..8 {
        let walked = area(Region::Step(step));
        assert!((1.0..8.0).contains(&walked), "pillar {step}: {walked} m2 walked");
    }
    for place in 0..12 {
        let walked = area(Region::Chain(place));
        assert!((15.0..55.0).contains(&walked), "small island {place}: {walked} m2 walked");
    }
    let (middle, core) = (area(Region::Middle), area(Region::Core));
    println!("the middle {middle} m2, the island in the lava {core}");
    assert!((1000.0..1900.0).contains(&middle), "the middle: {middle} m2 walked");
    assert!((60.0..125.0).contains(&core), "the island in the lava: {core} m2 walked");
    assert_eq!(area(Region::Pocket), 0.0, "nothing walked that cannot be walked out of");
    assert_eq!(squares.len(), 34, "{:?}", squares.keys().collect::<Vec<_>>());
    assert_eq!(lands.len(), 34);
    for &land in lands {
        assert_eq!(nav.pieces_of(land), if land == Region::Middle { 8 } else { 1 }, "{land:?}");
        assert_eq!(grid.region(nav.heart(land)), Some(land));
        assert!(grid.land(land).distance(land.centre(layout)) < 1e-3, "{land:?} kept at {}", grid.land(land));
    }
    // The lava is no floor: nothing between the ring and the island in it
    // but the pillars, and nothing under the lava's own top anywhere.
    let lava = layout.lava.expect("the volcano has lava");
    let mut bare = 0;
    for row in 0..height {
        for column in 0..width {
            let at = grid.centre_of(column, row);
            if let Some(floor) = grid.height(at) {
                assert!(floor > lava.top + 1.0, "a floor {floor} m up at {at}, in the lava");
            } else if at.length() < lava.radius {
                bare += 1;
                assert_eq!(rules::lava_under(layout, at), Some(lava.top - rules::LAVA_DEEP));
            }
        }
    }
    assert!(bare as f32 * CELL * CELL > 700.0, "{bare} squares of lava");
    assert_eq!(rules::lava_under(layout, layout.islands[0]), None);
    assert_eq!(rules::lava_under(&Layout::TOWN, Vec2::new(10.0, 0.0)), None);
    assert!(rules::dead_under(layout, Vec2::new(10.0, 0.0), -29.75) > -7.0 && rules::dead_under(layout, Vec2::new(60.0, 0.0), -29.75) == -29.75);
    // The land round the crater is eight pieces, one toward each team's
    // island and one between each two of those, with an amethyst pad on
    // it: none walked to from another, and each a jump from the next, over
    // a channel of lava no wider than 4.2 m.
    let round: Vec<Vec2> = (0..8).map(|piece| Vec2::from_angle(piece as f32 * std::f32::consts::TAU / 8.0) * rules::VOLCANO_ZOMBIE_RING).collect();
    for (piece, &here) in round.iter().enumerate() {
        assert!(grid.clear(here) && grid.region(here) == Some(Region::Middle), "piece {piece} at {here}");
        for &other in &round[piece + 1..] {
            assert!(!nav.connected(here, other) && nav.path(here, other).is_none(), "{here} and {other} are walked between");
        }
        let next = round[(piece + 1) % 8];
        let over = nav.crossing(here, next, 4.2).unwrap_or_else(|| panic!("no jump from piece {piece} to the next"));
        assert!(nav.connected(here, over.a_in) && nav.connected(over.b_in, next) && (2.0..=4.2).contains(&over.length()), "{over:?}");
        // (A channel is crossed in two places or three.)
        let places = nav.hops().iter().filter(|hop| [(hop.a_in, hop.b_in), (hop.b_in, hop.a_in)].into_iter().any(|(a, b)| nav.connected(a, here) && nav.connected(b, next))).count();
        assert!((2..=3).contains(&places), "piece {piece} to the next in {places} places");
    }
    for team in 0..ARENA_TEAMS {
        // (Each pad of the middle on the piece between two teams' ways
        // in, its own team's a quarter way round from it.)
        let pad = layout.amethyst_pads[team];
        assert!(round.iter().step_by(2).all(|&arm| !nav.connected(pad, arm)));
        assert_eq!(round.iter().skip(1).step_by(2).filter(|&&wedge| nav.connected(pad, wedge)).count(), 1);
    }
    // The map's own jumps: those, from the land round the crater to its
    // pillars, and from the nearer pillars on to the island in the lava;
    // so the middle, the island and every pillar are joined as the map
    // stands, and nothing else is, and nothing at all by what can be
    // walked.
    let hops = nav.hops();
    println!("hops: {:?}", hops.iter().map(|hop| (grid.region(hop.a_in), grid.region(hop.b_in), hop.length())).collect::<Vec<_>>());
    let jumped = |region: Region| matches!(region, Region::Middle | Region::Core | Region::Step(_));
    for (n, &a) in lands.iter().enumerate() {
        for &b in &lands[n + 1..] {
            assert_eq!(nav.joined(a, b), jumped(a) && jumped(b), "{a:?} and {b:?}");
            assert!(!nav.walked_between(a, b), "{a:?} and {b:?} are walked between");
        }
    }
    for hop in hops {
        let (from, to) = (grid.region(hop.a_in).expect("a jump from land"), grid.region(hop.b_in).expect("a jump to land"));
        assert!(jumped(from) && jumped(to) && !nav.connected(hop.a_in, hop.b_in), "{hop:?}");
        assert!((2.0..=5.1).contains(&hop.length()), "{from:?} to {to:?}: {} m", hop.length());
        // (No further from where it is run from to where it is come
        // down on than a body at a run goes in the air.)
        assert!(hop.a_in.distance(hop.b_in) < 6.95, "{from:?} to {to:?}: {} m from run to landing", hop.a_in.distance(hop.b_in));
    }
    assert!((36..=48).contains(&hops.len()), "{} jumps", hops.len());
    let to_the_island: Vec<u8> = hops
        .iter()
        .filter_map(|hop| match (grid.region(hop.a_in), grid.region(hop.b_in)) {
            (Some(Region::Step(step)), Some(Region::Core)) | (Some(Region::Core), Some(Region::Step(step))) => Some(step),
            _ => None,
        })
        .collect();
    assert!(to_the_island.len() == 4 && (0..4).all(|step| to_the_island.contains(&step)), "{to_the_island:?}");
    // A way from each pad of the middle to the pad on the island in the
    // lava: jumps one after another, by one of the nearer pillars at the
    // last, each no longer than a body at a run clears; and back.
    let pad = layout.amethyst_pads[MIDDLE_PAD];
    for team in 0..ARENA_TEAMS {
        let from = layout.amethyst_pads[team];
        assert!(nav.path(from, pad).is_none() && !nav.connected(from, pad));
        for (start, goal) in [(from, pad), (pad, from)] {
            let mut here = start;
            let mut jumps = Vec::new();
            while !nav.connected(here, goal) {
                let gap = nav.crossing(here, goal, 6.1).unwrap_or_else(|| panic!("no jump on the way from {here} to {goal}, after {jumps:?}"));
                assert!(nav.connected(here, gap.a_in) && gap.length() <= 6.1, "{gap:?}");
                jumps.push((grid.region(gap.a_in).expect("land"), grid.region(gap.b_in).expect("land")));
                here = gap.b_in;
                assert!(jumps.len() <= 5, "{start} to {goal}: {jumps:?}");
            }
            println!("{start} to {goal}: {jumps:?}");
            assert!(jumps.len() >= 2, "{jumps:?}");
            let (first, last) = (jumps[0], jumps[jumps.len() - 1]);
            if goal == pad {
                assert!(matches!(last, (Region::Step(step), Region::Core) if step < 4), "{jumps:?}");
            } else {
                assert!(matches!(first, (Region::Core, Region::Step(step)) if step < 4), "{jumps:?}");
            }
        }
        // (And none for one that jumps no further than 3 m.)
        assert_eq!(nav.crossing(from, pad, 3.0), None);
    }
    // Where the middle's zombies come up, each round's place round from
    // each team's side: on land a body walks, clear of the lava and of
    // the amethyst pads.
    for team in 0..ARENA_TEAMS {
        for round in 0..rules::VOLCANO_ARC_SPOTS.len() {
            let angle = team as f32 * std::f32::consts::TAU / 4.0 + rules::VOLCANO_ARC_SPOTS[round];
            let at = Vec2::from_angle(angle) * rules::VOLCANO_ZOMBIE_RING;
            assert!(grid.clear(at) && grid.region(at) == Some(Region::Middle), "a zombie at {at}");
            for far in [1.5f32, 2.5] {
                for turn in 0..8 {
                    let beside = at + Vec2::from_angle(turn as f32 * std::f32::consts::TAU / 8.0) * far;
                    assert!(grid.height(beside).is_some(), "a zombie at {at} is {far} m from the lava, at {beside}");
                }
            }
            assert!(layout.amethyst_pads.iter().all(|pad| pad.distance(at) > 4.0), "a zombie at {at}, by a pad");
        }
    }
    // Everywhere the game sends a body, it can walk: where everyone
    // arrives, every pad, beside every shop and every anchor.
    for seat in 0..ARENA_SEATS {
        let at = island::arrival(Venue::Arena(ArenaMap::Volcano), seat).translation.xz();
        assert!(grid.clear(at), "seat {seat} arrives at {at}, which is not walked");
        let floor = grid.height(at).expect("a floor where a body walks");
        assert!((floor - island::LAND_TOP_OF_THE_ISLANDS).abs() < 0.03, "seat {seat} arrives {floor} m up");
        assert_eq!(grid.region(at), Some(Region::Team(arena_team(seat))));
    }
    for (pads, name) in [(&layout.pads[..], "a team's"), (&layout.sapphire_pads[..], "a sapphire"), (&layout.amethyst_pads[..], "an amethyst")] {
        for &pad in pads {
            assert!(grid.clear(pad), "{name} pad at {pad} is not walked");
            assert_eq!(grid.height(pad), Some(PAD_TOP));
        }
    }
    assert_eq!(grid.region(layout.amethyst_pads[MIDDLE_PAD]), Some(Region::Core));
    for team in 0..ARENA_TEAMS {
        assert_eq!(grid.region(layout.amethyst_pads[team]), Some(Region::Middle));
        assert_eq!(grid.region(layout.sapphire_pads[team]), Some(Region::Sapphire(team as u8)));
        assert_eq!(layout.landing(team), Some(layout.halfway[team]));
        for shop in [layout.shops[team], layout.upgrade_shops[team]] {
            let stand = grid.nearest_clear(shop, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the shop at {shop}"));
            assert!(stand.distance(shop) < rules::SHOP_SLACK - 1.0, "the shop at {shop} is served from {stand}");
            assert_eq!(grid.region(stand), Some(Region::Team(team as u8)));
            let from = island::arrival(Venue::Arena(ArenaMap::Volcano), team).translation.xz();
            for to in [stand, layout.pads[team]] {
                let way = nav.path(from, to).unwrap_or_else(|| panic!("no way from {from} to {to}"));
                assert_eq!(way.last(), Some(&to));
            }
        }
        let anchor = layout.anchors[team];
        assert!(!grid.clear(anchor), "team {team}'s anchor is walked through");
        let beside = grid.nearest_clear(anchor, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the anchor at {anchor}"));
        assert!(beside.distance(anchor) < rules::REACH + ANCHOR_RADIUS, "the anchor at {anchor} is {} m from {beside}", beside.distance(anchor));
    }
    // The black stall is served from the island in the lava.
    let stall = grid.nearest_clear(layout.black_market, 3.0).expect("somewhere to stand by the black stall");
    assert!(stall.distance(layout.black_market) < rules::SHOP_SLACK - 1.0 && grid.region(stall) == Some(Region::Core), "served from {stall}");
    // The spans a team builds: straight in over the island half way, 29.7
    // m of void and 15.7; to its smaller island, 25.3; and from that in
    // over the row of three small islands, 10.6, 10.3, 9.2 and 10.1; each
    // with its ends on land, and none of the short ones over a buy.
    let mut lengths = Vec::new();
    for team in 0..4u8 {
        let out = grid.span(Region::Team(team), Region::Landing(team), 0.0).expect("a span to the island half way");
        assert_eq!((grid.region(out.from), grid.region(out.to)), (Some(Region::Team(team)), Some(Region::Landing(team))));
        assert!((29.0..33.5).contains(&out.length()), "team {team}: {} m to the island half way", out.length());
        let on = grid.span(Region::Landing(team), Region::Middle, 0.0).expect("a span from the island half way to the ring");
        assert_eq!(grid.region(on.to), Some(Region::Middle));
        assert!((15.0..19.5).contains(&on.length()), "team {team}: {} m from the island half way to the ring", on.length());
        let smaller = grid.span(Region::Team(team), Region::Sapphire(team), 0.0).expect("a span to its smaller island");
        assert!((24.5..29.5).contains(&smaller.length()), "team {team}: {} m to its smaller island", smaller.length());
        let mut row = vec![Region::Sapphire(team)];
        row.extend((0..3).map(|place| Region::Chain(team * 3 + place)));
        row.push(Region::Middle);
        let links: Vec<f32> = row
            .windows(2)
            .map(|pair| {
                let span = grid.span(pair[0], pair[1], 0.0).unwrap_or_else(|| panic!("no span from {:?} to {:?}", pair[0], pair[1]));
                assert_eq!((grid.region(span.from), grid.region(span.to)), (Some(pair[0]), Some(pair[1])));
                assert!((8.5..14.5).contains(&span.length()) && span.length() <= rules::BRIDGE_A_BUY, "{:?} to {:?}: {} m", pair[0], pair[1], span.length());
                span.length()
            })
            .collect();
        // In off the ring to the island in the lava, on the team's side.
        let side = layout.islands[usize::from(team)];
        let inward = grid.span_on(Region::Middle, Region::Core, side, Vec2::ZERO, 0.0).expect("a span to the island in the lava");
        assert_eq!((grid.region(inward.from), grid.region(inward.to)), (Some(Region::Middle), Some(Region::Core)));
        assert!((10.5..14.5).contains(&inward.length()), "team {team}: {} m in to the island", inward.length());
        lengths.push((out.length(), on.length(), smaller.length(), links, inward.length()));
    }
    // Laid, the way from a team's island over the island half way joins
    // it to the piece of the middle on its side, and so by the map's own
    // jumps to the rest of the middle and to the island in the lava; and
    // a bridge in from there is a way that is walked.
    let mut built = nav.clone();
    let out = grid.span(Region::Team(0), Region::Landing(0), 0.0).unwrap();
    for index in 0..=out.planks() {
        built.hear(4, 0, index as u16, out.rung(index));
    }
    assert!(built.joined(Region::Team(0), Region::Landing(0)) && !built.joined(Region::Team(0), Region::Middle));
    let on = grid.span(Region::Landing(0), Region::Middle, 0.0).unwrap();
    for index in 0..=on.planks() {
        built.hear(4, 1, index as u16, on.rung(index));
    }
    assert!(built.joined(Region::Team(0), Region::Middle) && built.joined(Region::Team(0), Region::Core));
    assert!(built.walked_between(Region::Team(0), Region::Middle) && !built.walked_between(Region::Team(0), Region::Core));
    let from = island::arrival(Venue::Arena(ArenaMap::Volcano), 0).translation.xz();
    assert!(built.path(from, pad).is_none());
    let first = built.crossing(from, pad, 6.1).expect("a jump on the way from home to the island in the lava");
    assert_eq!(grid.region(first.a_in), Some(Region::Middle));
    // (And to the amethyst pad a quarter way round, its team's: one
    // jump, over the channel of lava between.)
    let over = built.crossing(from, layout.amethyst_pads[0], 4.2).expect("a jump on the way to its amethyst pad");
    assert!(built.connected(from, over.a_in) && built.connected(over.b_in, layout.amethyst_pads[0]));
    let inward = grid.span_on(Region::Middle, Region::Core, layout.islands[0], Vec2::ZERO, 0.0).unwrap();
    for index in 0..=inward.planks() {
        built.hear(4, 2, index as u16, inward.rung(index));
    }
    assert!(built.walked_between(Region::Team(0), Region::Core));
    let way = built.path(from, pad).expect("a way to the pad in the lava");
    let walked: f32 = std::iter::once(from).chain(way.iter().copied()).collect::<Vec<_>>().windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    assert!((88.0..110.0).contains(&walked), "{walked} m from home to the pad in the lava");
    println!(
        "the volcano: {} bytes baked; a team's island {:.0} m2, its smaller one {:.0}, the island half way {:.0}, the middle {middle:.0}, the island in the lava {core:.0}, {bare} squares of lava; spans (out, on, smaller, the row, in) {lengths:?}; {walked:.0} m from home to the pad in the lava",
        grid.encode().len(),
        area(Region::Team(0)),
        area(Region::Sapphire(0)),
        area(Region::Landing(0)),
    );
}

#[test]
fn the_atoll_is_twenty_five_lands_round_a_void_with_its_islets_a_jump_off() {
    // Hajun's fourth map (since 2026-12-17): the four teams' islands on the
    // axes, 20 m across, less their edges, their stands, slabs and
    // barrels, as the volcano's; a smaller island on each diagonal, 19 by
    // 20 m, 306 m2; the two sandbars beside each team's island, 30 m by
    // 14, 407; the island with an amethyst pad in from each smaller
    // island, 16 m across, 182; the island in the middle, 24 m, less its
    // palm and the stall; and the stepping stone off it toward each team,
    // 3.9 m, 11. (Their edges are walked to: nothing stands on them.)
    let layout = &Layout::ATOLL;
    let grid = bake(ArenaMap::Atoll);
    assert_eq!(grid.map(), ArenaMap::Atoll);
    let nav = Nav::new(std::sync::Arc::new(grid.clone()));
    let (width, height) = grid.size();
    let mut squares: HashMap<Region, usize> = HashMap::new();
    for row in 0..height {
        for column in 0..width {
            let at = grid.centre_of(column, row);
            if grid.clear(at) {
                *squares.entry(grid.region(at).expect("walked land has a name")).or_default() += 1;
            }
        }
    }
    let area = |region: Region| squares.get(&region).copied().unwrap_or(0) as f32 * CELL * CELL;
    let lands = Region::lands(ArenaMap::Atoll);
    println!("walked: {:?}", lands.iter().map(|&land| (land, area(land))).collect::<Vec<_>>());
    println!("pieces: {:?}", lands.iter().map(|&land| (land, nav.pieces_of(land))).collect::<Vec<_>>());
    for team in 0..4 {
        let walked = area(Region::Team(team));
        assert!((240.0..335.0).contains(&walked), "team {team}'s island: {walked} m2 walked");
        let smaller = area(Region::Sapphire(team));
        assert!((280.0..340.0).contains(&smaller), "sapphire island {team}: {smaller} m2 walked");
        let stone = area(Region::Stone(team));
        assert!((160.0..200.0).contains(&stone), "the island with an amethyst pad {team}: {stone} m2 walked");
        let step = area(Region::Landing(team));
        assert!((5.0..12.0).contains(&step), "the stepping stone toward team {team}: {step} m2 walked");
    }
    // (A sandbar's islets with a palm on them, each 3 m across the
    // ground, are pieces of it as big as a piece is to be counted; the
    // rest smaller: [`Nav::pieces_of`].)
    for bar in 0..8 {
        let walked = area(Region::Bar(bar));
        assert!((370.0..450.0).contains(&walked), "sandbar {bar}: {walked} m2 walked");
    }
    for &land in lands {
        assert_eq!(nav.pieces_of(land), if matches!(land, Region::Bar(_)) { 3 } else { 1 }, "{land:?}");
    }
    let middle = area(Region::Middle);
    assert!((360.0..450.0).contains(&middle), "the middle: {middle} m2 walked");
    assert_eq!(area(Region::Pocket), 0.0, "nothing walked that cannot be walked out of");
    assert_eq!(squares.len(), 25, "{:?}", squares.keys().collect::<Vec<_>>());
    assert_eq!(lands.len(), 25);
    for &land in lands {
        assert_eq!(grid.region(nav.heart(land)), Some(land));
        assert!(grid.land(land).distance(land.centre(layout)) < 1e-3, "{land:?} kept at {}", grid.land(land));
        // (Its heart on the land itself, not an islet of it.)
        assert!(nav.heart(land).distance(land.centre(layout)) < 12.0, "{land:?}'s heart at {}", nav.heart(land));
    }
    // Every islet is walked, a piece of the land beside it, and a jump
    // from it: by the sandbars, the smaller islands and the islands with
    // an amethyst pad, 2.4 to 5.6 m of void off, and further from
    // everything else than a jump.
    let islets = islets(ArenaMap::Atoll);
    let found: Vec<(Vec2, f32)> = islets.iter().copied().filter(|(at, _)| at.length() > 20.0).collect();
    assert_eq!(found.len(), 72, "{} islets", found.len());
    for &(at, reach) in &found {
        let walked = grid.nearest_clear(at, reach).unwrap_or_else(|| panic!("the islet at {at} is not walked"));
        let land = grid.region(walked).expect("named");
        assert!(matches!(land, Region::Bar(_) | Region::Sapphire(_) | Region::Stone(_)), "the islet at {at} is {land:?}");
        assert!(!nav.connected(walked, nav.heart(land)), "the islet at {at} is walked to from {land:?}");
        assert!(nav.joined(land, land));
        let back = nav.crossing(walked, nav.heart(land), 6.1).unwrap_or_else(|| panic!("no jump from the islet at {at} back to {land:?}"));
        assert!(back.length() <= 5.0, "{back:?}");
    }
    // The map's own jumps: from each stepping stone to the middle, and
    // between each islet and its land and the islets beside it; so the
    // middle and its stepping stones are joined as the map stands, and
    // nothing else is, and nothing at all by what can be walked.
    let hops = nav.hops();
    let stepping = hops
        .iter()
        .filter(|hop| matches!((grid.region(hop.a_in), grid.region(hop.b_in)), (Some(Region::Landing(_)), Some(Region::Middle)) | (Some(Region::Middle), Some(Region::Landing(_)))))
        .count();
    println!("{} jumps, {stepping} of them between the middle and a stepping stone", hops.len());
    assert!((4..=12).contains(&stepping), "{stepping} jumps between the middle and its stepping stones");
    let jumped = |region: Region| matches!(region, Region::Middle | Region::Landing(_));
    for (n, &a) in lands.iter().enumerate() {
        for &b in &lands[n + 1..] {
            assert_eq!(nav.joined(a, b), jumped(a) && jumped(b), "{a:?} and {b:?}");
            assert!(!nav.walked_between(a, b), "{a:?} and {b:?} are walked between");
        }
    }
    for hop in hops {
        let (from, to) = (grid.region(hop.a_in).expect("a jump from land"), grid.region(hop.b_in).expect("a jump to land"));
        assert!(!nav.connected(hop.a_in, hop.b_in), "{hop:?}");
        assert!(from == to || (jumped(from) && jumped(to)), "a jump from {from:?} to {to:?}");
        assert!((1.0..=5.0).contains(&hop.length()), "{from:?} to {to:?}: {} m", hop.length());
        assert!(hop.a_in.distance(hop.b_in) < 6.95, "{from:?} to {to:?}: {} m from run to landing", hop.a_in.distance(hop.b_in));
    }
    // Where the middle's zombies come up, each round's place round from
    // each team's side: on the middle's land, clear of its edge, its pad,
    // its palm and the stall.
    for team in 0..ARENA_TEAMS {
        for round in 0..rules::ATOLL_ARC_SPOTS.len() {
            let angle = team as f32 * std::f32::consts::TAU / 4.0 + rules::ATOLL_ARC_SPOTS[round];
            let at = Vec2::from_angle(angle) * rules::ATOLL_ZOMBIE_RING;
            assert!(grid.clear(at) && grid.region(at) == Some(Region::Middle), "a zombie at {at}");
            for far in [1.5f32, 2.5] {
                for turn in 0..8 {
                    let beside = at + Vec2::from_angle(turn as f32 * std::f32::consts::TAU / 8.0) * far;
                    assert!(grid.height(beside).is_some(), "a zombie at {at} is {far} m from the void, at {beside}");
                }
            }
            assert!(layout.amethyst_pads.iter().all(|pad| pad.distance(at) > 4.0), "a zombie at {at}, by a pad");
            assert!(layout.black_market.distance(at) > 3.0, "a zombie at {at}, by the stall");
        }
    }
    // And every zombie of the fifty comes up on land a body walks.
    for index in 0..rules::ZOMBIES {
        let spot = rules::zombie_spot(layout, index);
        assert!(spot.is_finite() && grid.clear(spot), "zombie {index} at {spot}");
    }
    // Everywhere the game sends a body, it can walk: where everyone
    // arrives, every pad, beside every shop and every anchor.
    for seat in 0..ARENA_SEATS {
        let at = island::arrival(Venue::Arena(ArenaMap::Atoll), seat).translation.xz();
        assert!(grid.clear(at), "seat {seat} arrives at {at}, which is not walked");
        let floor = grid.height(at).expect("a floor where a body walks");
        assert!((floor - island::LAND_TOP_OF_THE_ISLANDS).abs() < 0.03, "seat {seat} arrives {floor} m up");
        assert_eq!(grid.region(at), Some(Region::Team(arena_team(seat))));
    }
    for (pads, name) in [(&layout.pads[..], "a team's"), (&layout.sapphire_pads[..], "a sapphire"), (&layout.amethyst_pads[..], "an amethyst")] {
        for &pad in pads {
            assert!(grid.clear(pad), "{name} pad at {pad} is not walked");
            assert_eq!(grid.height(pad), Some(PAD_TOP));
        }
    }
    assert_eq!(grid.region(layout.amethyst_pads[MIDDLE_PAD]), Some(Region::Middle));
    for island in 0..4 {
        assert_eq!(grid.region(layout.amethyst_pads[island]), Some(Region::Stone(island as u8)));
        assert_eq!(grid.region(layout.sapphire_pads[island]), Some(Region::Sapphire(island as u8)));
    }
    for team in 0..ARENA_TEAMS {
        assert_eq!(layout.landing(team), Some(layout.halfway[team]));
        assert_eq!(grid.region(layout.halfway[team]), Some(Region::Landing(team as u8)));
        for side in 0..2 {
            let bar = 2 * team + side;
            let (of, island) = layout.bar_ends(bar as u8);
            assert_eq!((of, layout.bar_between(team, island)), (team, Some(bar as u8)));
            assert_eq!(grid.region(layout.bars[bar]), Some(Region::Bar(bar as u8)));
            // Between the team's island and that smaller island, nearer
            // either than anything else is.
            let middle = layout.bars[bar];
            assert!(middle.distance(layout.islands[team]) < 40.0 && middle.distance(layout.sapphire_pads[island]) < 40.0, "sandbar {bar}");
        }
        for shop in [layout.shops[team], layout.upgrade_shops[team]] {
            let stand = grid.nearest_clear(shop, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the shop at {shop}"));
            assert!(stand.distance(shop) < rules::SHOP_SLACK - 1.0, "the shop at {shop} is served from {stand}");
            assert_eq!(grid.region(stand), Some(Region::Team(team as u8)));
            let from = island::arrival(Venue::Arena(ArenaMap::Atoll), team).translation.xz();
            for to in [stand, layout.pads[team]] {
                let way = nav.path(from, to).unwrap_or_else(|| panic!("no way from {from} to {to}"));
                assert_eq!(way.last(), Some(&to));
            }
        }
        let anchor = layout.anchors[team];
        assert!(!grid.clear(anchor), "team {team}'s anchor is walked through");
        let beside = grid.nearest_clear(anchor, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the anchor at {anchor}"));
        assert!(beside.distance(anchor) < rules::REACH + ANCHOR_RADIUS, "the anchor at {anchor} is {} m from {beside}", beside.distance(anchor));
    }
    // The black stall is served from the island in the middle.
    let stall = grid.nearest_clear(layout.black_market, 3.0).expect("somewhere to stand by the black stall");
    assert!(stall.distance(layout.black_market) < rules::SHOP_SLACK - 1.0 && grid.region(stall) == Some(Region::Middle), "served from {stall}");
    // The spans a team builds: to a sandbar beside its island and on to
    // the smaller island, 10 to 12 m each; from that in to the island
    // with an amethyst pad, 14; from that to the middle, 40; and straight
    // in to the stepping stone toward it, 67. Each with its ends on land,
    // and the short ones each within a buy.
    let mut lengths = Vec::new();
    for team in 0..4u8 {
        for island in [team, (team + 1) % 4] {
            let bar = Region::Bar(layout.bar_between(usize::from(team), usize::from(island)).expect("a sandbar"));
            let mut row = vec![Region::Team(team), bar, Region::Sapphire(island), Region::Stone(island), Region::Middle];
            let links: Vec<f32> = row
                .windows(2)
                .map(|pair| {
                    let span = grid.span(pair[0], pair[1], 0.0).unwrap_or_else(|| panic!("no span from {:?} to {:?}", pair[0], pair[1]));
                    assert_eq!((grid.region(span.from), grid.region(span.to)), (Some(pair[0]), Some(pair[1])));
                    span.length()
                })
                .collect();
            for (pair, length) in row.windows(2).zip(&links) {
                let most = if pair[1] == Region::Middle { 44.0 } else { rules::BRIDGE_A_BUY };
                assert!((9.0..=most).contains(length), "{:?} to {:?}: {length} m", pair[0], pair[1]);
            }
            row.clear();
            lengths.push(links);
        }
        let straight = grid.span(Region::Team(team), Region::Landing(team), 0.0).expect("a span to the stepping stone");
        assert_eq!((grid.region(straight.from), grid.region(straight.to)), (Some(Region::Team(team)), Some(Region::Landing(team))));
        assert!((65.0..70.0).contains(&straight.length()), "team {team}: {} m to the stepping stone", straight.length());
    }
    // Laid, a team's way to a smaller island joins it to that and to
    // nothing more; on in to the island with an amethyst pad and the
    // middle, to the middle and its stepping stones, and by the stepping
    // stone toward the next team, to the island in the middle's stall.
    let mut built = nav.clone();
    let mut chain = 0;
    let mut lay = |built: &mut Nav, from: Region, to: Region| {
        let span = grid.span(from, to, 0.0).unwrap();
        for index in 0..=span.planks() {
            built.hear(4, chain, index as u16, span.rung(index));
        }
        chain += 1;
    };
    lay(&mut built, Region::Team(0), Region::Bar(0));
    assert!(built.joined(Region::Team(0), Region::Bar(0)) && !built.joined(Region::Team(0), Region::Sapphire(0)));
    lay(&mut built, Region::Bar(0), Region::Sapphire(0));
    assert!(built.walked_between(Region::Team(0), Region::Sapphire(0)) && !built.joined(Region::Team(0), Region::Middle));
    lay(&mut built, Region::Sapphire(0), Region::Stone(0));
    lay(&mut built, Region::Stone(0), Region::Middle);
    assert!(built.walked_between(Region::Team(0), Region::Middle) && built.joined(Region::Team(0), Region::Landing(2)));
    assert!(!built.joined(Region::Team(0), Region::Team(3)) && !built.joined(Region::Team(0), Region::Bar(7)));
    let from = island::arrival(Venue::Arena(ArenaMap::Atoll), 0).translation.xz();
    let pad = layout.amethyst_pads[MIDDLE_PAD];
    let way = built.path(from, pad).expect("a way to the pad in the middle");
    let walked: f32 = std::iter::once(from).chain(way.iter().copied()).collect::<Vec<_>>().windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    assert!((120.0..175.0).contains(&walked), "{walked} m from home to the pad in the middle");
    // The next team's side door, over the sandbar on the far side of the
    // smaller island the two share.
    lay(&mut built, Region::Sapphire(0), Region::Bar(7));
    lay(&mut built, Region::Bar(7), Region::Team(3));
    assert!(built.walked_between(Region::Team(0), Region::Team(3)));
    println!(
        "the atoll: {} bytes baked; a team's island {:.0} m2, a smaller one {:.0}, a sandbar {:.0}, an island with an amethyst pad {:.0}, a stepping stone {:.0}, the middle {middle:.0}; spans (to the sandbar, the smaller island, the amethyst, the middle) {lengths:?}; {walked:.0} m from home to the pad in the middle",
        grid.encode().len(),
        area(Region::Team(0)),
        area(Region::Sapphire(0)),
        area(Region::Bar(0)),
        area(Region::Stone(0)),
        area(Region::Landing(0)),
    );
}

#[test]
fn the_city_is_twenty_five_roofs_a_body_walks_with_the_void_between_them() {
    // Hajun's fifth map (since 2026-12-18): a grid of roofs five by five,
    // 35 m apart, 20 m across with their corners cut, each flat to its
    // edge (since his export of 2026-12-19; with a rim a metre or two wide
    // half a metre over the roof inside it until then); the four
    // teams' roofs round, 20 m across, where Mars's islands are; a roof
    // with a sapphire pad on each axis, between two teams; the two bare
    // roofs beside each team's (`Region::Bar`, numbered as the atoll's
    // sandbars); a roof with an amethyst pad in from each team's
    // (`Region::Landing`); a bare red roof between the middle and each roof
    // with a sapphire pad (`Region::Stone`); and the middle, with the
    // fifth pad and the black stall. A roof is one land to its edge, from
    // which a bridge is laid ([`step_of`]).
    let layout = &Layout::CITY;
    let grid = bake(ArenaMap::City);
    assert_eq!(grid.map(), ArenaMap::City);
    let nav = Nav::new(std::sync::Arc::new(grid.clone()));
    let (width, height) = grid.size();
    let mut squares: HashMap<Region, usize> = HashMap::new();
    for row in 0..height {
        for column in 0..width {
            let at = grid.centre_of(column, row);
            if grid.clear(at) {
                *squares.entry(grid.region(at).expect("walked land has a name")).or_default() += 1;
            }
        }
    }
    let area = |region: Region| squares.get(&region).copied().unwrap_or(0) as f32 * CELL * CELL;
    let lands = Region::lands(ArenaMap::City);
    println!("walked: {:?}", lands.iter().map(|&land| (land, area(land))).collect::<Vec<_>>());
    for team in 0..4 {
        let walked = area(Region::Team(team));
        assert!((250.0..290.0).contains(&walked), "team {team}'s roof: {walked} m2 walked");
        let smaller = area(Region::Sapphire(team));
        assert!((340.0..375.0).contains(&smaller), "sapphire roof {team}: {smaller} m2 walked");
        let landing = area(Region::Landing(team));
        assert!((340.0..375.0).contains(&landing), "the roof with an amethyst pad by team {team}: {landing} m2 walked");
        let stone = area(Region::Stone(team));
        assert!((330.0..370.0).contains(&stone), "the bare red roof before sapphire roof {team}: {stone} m2 walked");
    }
    for bar in 0..8 {
        let walked = area(Region::Bar(bar));
        assert!((330.0..375.0).contains(&walked), "bare roof {bar}: {walked} m2 walked");
    }
    let middle = area(Region::Middle);
    assert!((330.0..370.0).contains(&middle), "the middle: {middle} m2 walked");
    assert_eq!(area(Region::Pocket), 0.0, "nothing walked that cannot be walked out of");
    assert_eq!(squares.len(), 25, "{:?}", squares.keys().collect::<Vec<_>>());
    assert_eq!(lands.len(), 25);
    // No roof is joined to any other until something is built, nor has
    // the map a jump of its own: every gap is 8 m of void at the least.
    assert!(nav.hops().is_empty(), "{:?}", nav.hops());
    for (n, &a) in lands.iter().enumerate() {
        for &b in &lands[n + 1..] {
            assert!(!nav.joined(a, b), "{a:?} and {b:?} are one");
        }
        assert_eq!(nav.pieces_of(a), 1, "{a:?}");
        assert_eq!(grid.region(nav.heart(a)), Some(a));
        assert!(grid.land(a).distance(a.centre(layout)) < 1e-3, "{a:?} kept at {}", grid.land(a));
    }
    // A roof is flat to its edge, at the land's top (since Hajun's export
    // of 2026-12-19; its rim half a metre over it until then): walked from
    // inside where the rim was to where it was, the middle's a metre wide,
    // a sapphire roof's a metre and a half (each walked but for its outer
    // 0.3 m, [`FOOTING`], here at the middles of the squares of the grid).
    assert_eq!(layout.floor(), Layout::LAND_TOP);
    for (deck, rim) in [(Vec2::new(0.25, 8.25), Vec2::new(0.25, 9.25)), (Vec2::new(-76.75, 0.25), Vec2::new(-79.25, 0.25))] {
        assert!(grid.clear(deck) && grid.clear(rim), "the roof at {deck} and its edge at {rim}");
        assert_eq!((grid.height(deck), grid.height(rim)), (Some(Layout::LAND_TOP), Some(Layout::LAND_TOP)));
        assert!(nav.connected(deck, rim), "the edge at {rim} is not walked to from {deck}");
    }
    // Everywhere the game sends a body, it can walk: where everyone
    // arrives, every pad, beside every shop and every anchor.
    for seat in 0..ARENA_SEATS {
        let at = island::arrival(Venue::Arena(ArenaMap::City), seat).translation.xz();
        assert!(grid.clear(at), "seat {seat} arrives at {at}, which is not walked");
        let floor = grid.height(at).expect("a floor where a body walks");
        assert!((floor - layout.floor()).abs() < 0.03, "seat {seat} arrives {floor} m up");
        assert_eq!(grid.region(at), Some(Region::Team(arena_team(seat))));
    }
    for (pads, name) in [(&layout.pads[..], "a team's"), (&layout.sapphire_pads[..], "a sapphire"), (&layout.amethyst_pads[..], "an amethyst")] {
        for &pad in pads {
            assert!(grid.clear(pad), "{name} pad at {pad} is not walked");
            assert_eq!(grid.height(pad), Some(layout.pad_top()), "{name} pad at {pad}: the map's floor there {:?}", map(ArenaMap::City).floor(pad, 3.0));
        }
    }
    assert_eq!(grid.region(layout.amethyst_pads[MIDDLE_PAD]), Some(Region::Middle));
    // Past each of the middle roof's cut corners (|x| + |z| over 17 m) is a
    // lip of the building under it, two metres under the roof since
    // Hajun's export of 2026-12-19, which is no floor to the computer's
    // players ([`FLOOR_BASE`]): the corner is the roof's edge.
    for corner in [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)] {
        // (The square at (8.75, 8.75) and its kin: the lip, out to 18 m.)
        let past = corner * 8.75;
        assert_eq!(grid.height(past), None, "past the corner at {past}");
        assert_eq!(grid.height(corner * 8.25), Some(Layout::LAND_TOP), "inside the corner at {}", corner * 8.25);
    }
    for island in 0..4 {
        assert_eq!(grid.region(layout.amethyst_pads[island]), Some(Region::Landing(island as u8)));
        assert_eq!(grid.region(layout.sapphire_pads[island]), Some(Region::Sapphire(island as u8)));
        assert!(grid.clear(layout.stones[island]), "the bare red roof at {}", layout.stones[island]);
        assert_eq!(grid.region(layout.stones[island]), Some(Region::Stone(island as u8)));
    }
    for team in 0..ARENA_TEAMS {
        assert_eq!(layout.landing(team), Some(layout.amethyst_pads[team]));
        for side in 0..2 {
            let bar = 2 * team + side;
            let (of, island) = layout.bar_ends(bar as u8);
            assert_eq!((of, layout.bar_between(team, island)), (team, Some(bar as u8)));
            assert_eq!(grid.region(layout.bars[bar]), Some(Region::Bar(bar as u8)));
            // Between the team's roof and that sapphire roof, nearer
            // either than anything else is.
            let middle = layout.bars[bar];
            assert!(middle.distance(layout.islands[team]) < 40.0 && middle.distance(layout.sapphire_pads[island]) < 40.0, "bare roof {bar}");
        }
        for shop in [layout.shops[team], layout.upgrade_shops[team]] {
            let stand = grid.nearest_clear(shop, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the shop at {shop}"));
            assert!(stand.distance(shop) < rules::SHOP_SLACK - 1.0, "the shop at {shop} is served from {stand}");
            assert_eq!(grid.region(stand), Some(Region::Team(team as u8)));
            let from = island::arrival(Venue::Arena(ArenaMap::City), team).translation.xz();
            for to in [stand, layout.pads[team]] {
                let way = nav.path(from, to).unwrap_or_else(|| panic!("no way from {from} to {to}"));
                assert_eq!(way.last(), Some(&to));
            }
        }
        let anchor = layout.anchors[team];
        assert!(!grid.clear(anchor), "team {team}'s anchor is walked through");
        let beside = grid.nearest_clear(anchor, 3.0).unwrap_or_else(|| panic!("nowhere to stand by the anchor at {anchor}"));
        assert!(beside.distance(anchor) < rules::REACH + ANCHOR_RADIUS, "the anchor at {anchor} is {} m from {beside}", beside.distance(anchor));
    }
    // The black stall is served from the middle.
    let stall = grid.nearest_clear(layout.black_market, 3.0).expect("somewhere to stand by the black stall");
    assert!(stall.distance(layout.black_market) < rules::SHOP_SLACK - 1.0 && grid.region(stall) == Some(Region::Middle), "served from {stall}");
    // And every zombie of the fifty comes up where a body walks.
    for index in 0..rules::ZOMBIES {
        let spot = rules::zombie_spot(layout, index);
        assert!(spot.is_finite() && grid.clear(spot), "zombie {index} at {spot}");
    }
    // The spans a team builds, each from a rim to a rim: out to a bare
    // roof beside its own and on to the sapphire roof, in from that to the
    // bare red roof and the middle; straight in to the roof with its
    // amethyst pad, and on from that to the middle. Each within a buy,
    // but the last (24 m of void corner to corner), within two.
    let mut lengths = Vec::new();
    for team in 0..4u8 {
        for island in [team, (team + 1) % 4] {
            let bar = Region::Bar(layout.bar_between(usize::from(team), usize::from(island)).expect("a bare roof"));
            let row = [Region::Team(team), bar, Region::Sapphire(island), Region::Stone(island), Region::Middle];
            let links: Vec<f32> = row
                .windows(2)
                .map(|pair| {
                    let span = grid.span(pair[0], pair[1], 0.0).unwrap_or_else(|| panic!("no span from {:?} to {:?}", pair[0], pair[1]));
                    assert_eq!((grid.region(span.from), grid.region(span.to)), (Some(pair[0]), Some(pair[1])));
                    assert_eq!((grid.height(span.from), grid.height(span.to)), (Some(Layout::LAND_TOP), Some(Layout::LAND_TOP)), "{:?} to {:?}: not rim to rim", pair[0], pair[1]);
                    assert!((9.0..=rules::BRIDGE_A_BUY).contains(&span.length()), "{:?} to {:?}: {} m", pair[0], pair[1], span.length());
                    span.length()
                })
                .collect();
            lengths.push(links);
        }
        let straight = grid.span(Region::Team(team), Region::Landing(team), 0.0).expect("a span to the roof with an amethyst pad");
        assert_eq!((grid.region(straight.from), grid.region(straight.to)), (Some(Region::Team(team)), Some(Region::Landing(team))));
        assert!((15.0..=rules::BRIDGE_A_BUY).contains(&straight.length()), "team {team}: {} m to its amethyst roof", straight.length());
        let on = grid.span(Region::Landing(team), Region::Middle, 0.0).expect("a span from the amethyst roof to the middle");
        assert!((15.0..=2.0 * rules::BRIDGE_A_BUY).contains(&on.length()), "team {team}: {} m from its amethyst roof to the middle", on.length());
        lengths.push(vec![straight.length(), on.length()]);
    }
    // Laid, a team's way out to a sapphire roof joins it to that and to
    // nothing more; straight in over its amethyst roof, to the middle.
    let mut built = nav.clone();
    let mut chain = 0;
    let mut lay = |built: &mut Nav, from: Region, to: Region| {
        let span = grid.span(from, to, 0.0).unwrap();
        for index in 0..=span.planks() {
            built.hear(4, chain, index as u16, span.rung(index));
        }
        chain += 1;
    };
    lay(&mut built, Region::Team(0), Region::Bar(0));
    assert!(built.joined(Region::Team(0), Region::Bar(0)) && !built.joined(Region::Team(0), Region::Sapphire(0)));
    lay(&mut built, Region::Bar(0), Region::Sapphire(0));
    assert!(built.walked_between(Region::Team(0), Region::Sapphire(0)) && !built.joined(Region::Team(0), Region::Middle));
    lay(&mut built, Region::Team(0), Region::Landing(0));
    lay(&mut built, Region::Landing(0), Region::Middle);
    assert!(built.walked_between(Region::Team(0), Region::Middle));
    assert!(!built.joined(Region::Team(0), Region::Team(3)) && !built.joined(Region::Team(0), Region::Bar(7)));
    let from = island::arrival(Venue::Arena(ArenaMap::City), 0).translation.xz();
    let pad = layout.amethyst_pads[MIDDLE_PAD];
    let way = built.path(from, pad).expect("a way to the pad in the middle");
    let walked: f32 = std::iter::once(from).chain(way.iter().copied()).collect::<Vec<_>>().windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    assert!((80.0..130.0).contains(&walked), "{walked} m from home to the pad in the middle");
    // The next team's side door, over the bare roof on the far side of the
    // sapphire roof the two share.
    lay(&mut built, Region::Sapphire(0), Region::Bar(7));
    lay(&mut built, Region::Bar(7), Region::Team(3));
    assert!(built.walked_between(Region::Team(0), Region::Team(3)));
    println!(
        "the city: {} bytes baked; a team's roof {:.0} m2, a sapphire roof {:.0}, a bare roof {:.0}, a roof with an amethyst pad {:.0}, a bare red one {:.0}, the middle {middle:.0}; spans (to the bare roof, the sapphire roof, the red, the middle; straight in, on to the middle) {lengths:.1?}; {walked:.0} m from home to the pad in the middle",
        grid.encode().len(),
        area(Region::Team(0)),
        area(Region::Sapphire(0)),
        area(Region::Bar(0)),
        area(Region::Landing(0)),
        area(Region::Stone(0)),
    );
}
