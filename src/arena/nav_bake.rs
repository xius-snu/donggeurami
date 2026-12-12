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
//! **After Hajun exports either map again**, `cargo test --lib` fails here
//! until its grid is baked again: `RT_BAKE_NAV=1 cargo test --lib nav_bake`
//! writes `shared/src/arena.nav` and `mars.nav`, the next build has them
//! built in, and the server has to be deployed with them, as with any other
//! of the maps' numbers it goes by.

use std::collections::{HashMap, VecDeque};

use roundtown_net::nav::{CELL, Grid, Nav, Region};
use roundtown_net::{ArenaMap, Layout, MIDDLE_PAD};

use super::*;
use crate::LAND_STEP_UP;
use crate::island::{LATTICE, WATER_MATERIAL, glb};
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

/// The shape of the map `arena` as the game has it, stood as high as the
/// game stands it: every mesh of it but the water, which a body goes
/// through, and the skinned, which are bodies.
fn map(arena: ArenaMap) -> Island {
    let parts = glb::read_venue(Venue::Arena(arena));
    let corners: Vec<[Vec3; 3]> = parts
        .iter()
        .filter(|part| !part.skinned)
        .filter(|part| !part.material.as_deref().is_some_and(|material| is_material(material, WATER_MATERIAL)))
        .flat_map(|part| part.triangles.iter().copied())
        .collect();
    Island::new(&corners)
}

/// The grid of the map `arena` as it is now, as far out from its middle as
/// its layout's `reach`.
fn bake(arena: ArenaMap) -> Grid {
    let map = map(arena);
    let layout = arena.layout();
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
                    .or_insert_with(|| map.blocked(low + LATTICE * 0.5, floor + LAND_STEP_UP, floor + PLAYER_HEIGHT));
                if full {
                    return false;
                }
            }
        }
        true
    };
    let footed = |at: Vec2, floor: f32| -> bool {
        [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].into_iter().all(|way| {
            map.floor(at + way * FOOTING, floor + LAND_STEP_UP)
                .is_some_and(|beside| (floor - beside).abs() <= LAND_STEP_UP)
        })
    };

    // Where the walking begins: where everyone arrives, the smaller
    // islands' open ground, and on the town's map the path round the void
    // in the middle and the island in the void, by its pad (the pond's
    // floor, until the map of 2026-12-11: a pocket nobody walked into or
    // out of); on Mars, each landing by its pad, the middle island by its
    // own, under its dome, and each landing with a rock on it 6 m in from
    // its middle toward the middle of the map, between the rock and the
    // dome (since Hajun's export of 2026-12-12; its middle is the rock's).
    let mut seeds: Vec<(Vec2, Region)> = Vec::new();
    for seat in 0..ARENA_SEATS {
        let at = island::arrival(Venue::Arena(arena), seat).translation.xz();
        seeds.push((at, Region::Team(arena_team(seat))));
    }
    // (Each of the smaller islands 4 m from its pad toward the middle of
    // the map, and the path round the pond between the roads out: where
    // the zombies numbered 4 to 11 came up until the night of 2026-11-16,
    // which is what these were read off until then.)
    for island in 0..4 {
        let pad = layout.sapphire_pads[island];
        seeds.push((pad - pad.normalize() * 4.0, Region::Sapphire(island as u8)));
        match arena {
            ArenaMap::Town => {
                let angle = island as f32 * std::f32::consts::TAU / 4.0 + std::f32::consts::TAU / 8.0;
                seeds.push((Vec2::from_angle(angle) * roundtown_net::TOWN_ARRIVAL_RADIUS, Region::Middle));
            }
            ArenaMap::Mars => {
                seeds.push((layout.amethyst_pads[island], Region::Landing(island as u8)));
                let stone = layout.stones[island];
                seeds.push((stone - stone.normalize() * 6.0, Region::Stone(island as u8)));
            }
        }
    }
    seeds.push((
        layout.amethyst_pads[MIDDLE_PAD],
        if arena == ArenaMap::Town { Region::Core } else { Region::Middle },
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
            let Some(there) = map.floor(at, floor + LAND_STEP_UP) else {
                continue;
            };
            if floor - there > LAND_STEP_UP || !fits(at, there) || !footed(at, there) {
                continue;
            }
            walked[next] = Some((there, region));
            waiting.push_back(next);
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

#[test]
fn the_grid_built_in_is_the_map_s_as_it_is() {
    for arena in ArenaMap::ALL {
        let fresh = bake(arena);
        let bytes = fresh.encode();
        let name = match arena {
            ArenaMap::Town => "arena.nav",
            ArenaMap::Mars => "mars.nav",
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
fn the_map_baked_is_ten_lands_a_body_walks_with_a_void_in_the_middle() {
    let layout = &Layout::TOWN;
    let grid = bake(ArenaMap::Town);
    let nav = Nav::new(std::sync::Arc::new(grid.clone()));
    // How much of each land a body walks: the teams' islands, 20.8 m
    // across, less their edges, their stands, slabs and barrels; the
    // smaller islands, 24 m across; the middle, a ring from the void 27.5
    // m out to 76 m, less its benches, planters and lamps (the map of
    // 2026-12-11; its pond and the path round it, in the void now, were
    // walked until then); and the island in the void, 12 m across, less
    // its edge and the four walls round its pad.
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
    assert!((13_500.0..15_600.0).contains(&middle), "the middle: {middle} m2 walked");
    let core = area(Region::Core);
    assert!((25.0..80.0).contains(&core), "the island in the middle: {core} m2 walked");
    assert_eq!(area(Region::Pocket), 0.0, "nothing walked that cannot be walked out of");
    assert_eq!(squares.len(), 10, "{:?}", squares.keys().collect::<Vec<_>>());
    // In the very middle, the island and its pad, and round it the void
    // to the ring 27.5 m out, where the pond was.
    assert_eq!(grid.region(Vec2::ZERO), Some(Region::Core));
    assert!(grid.clear(Vec2::ZERO) && grid.height(Vec2::ZERO) == Some(PAD_TOP));
    for angle in 0..16 {
        let way = Vec2::from_angle(angle as f32 * std::f32::consts::TAU / 16.0);
        for far in [7.0, 12.0, 20.0, 27.0] {
            assert!(grid.height(way * far).is_none(), "ground {far} m out at {:?}", way * far);
        }
        assert_eq!(grid.region(way * 28.5), Some(Region::Middle), "{:?}", way * 28.5);
    }
    // No land is joined to any other until something is built.
    for (n, &a) in Region::LANDS.iter().enumerate() {
        for &b in &Region::LANDS[n + 1..] {
            assert!(!nav.joined(a, b), "{a:?} and {b:?} are one");
        }
        assert_eq!(grid.region(nav.heart(a)), Some(a));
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
    // and a planter of the map of 2026-12-11, and the walls round the
    // middle island's pad; and its pad is walked to from its shore.
    assert!(!grid.clear(Vec2::new(5.3, 130.0)) && !grid.clear(Vec2::new(-5.3, 130.0)));
    assert!(!grid.clear(Vec2::new(0.0, 43.3)));
    assert!(!grid.clear(Vec2::new(32.5, 6.3)), "a bench");
    assert!(!grid.clear(Vec2::new(35.2, 6.3)), "a planter");
    for angle in [22.5f32, 112.5, 202.5, 292.5] {
        let wall = Vec2::from_angle(angle.to_radians()) * 4.36;
        assert!(!grid.clear(wall), "the wall at {angle} degrees, {wall}");
    }
    // The star's eight spans: each team's island to the middle, 43.6 m of
    // void and a metre of shore, and each smaller island to it, 37 m and
    // the same; all of a length, by the map's four-fold symmetry. And
    // since 2026-12-11 the four ways in off the ring to the island in the
    // void, one on each team's side: 21.5 m of void and a metre of shore,
    // one buy of bridge.
    for team in 0..4u8 {
        let span = grid.span(Region::Team(team), Region::Middle, 0.0).expect("a span to the middle");
        assert!((span.length() - 44.6).abs() < 0.6, "team {team}: {} m", span.length());
        assert_eq!(grid.region(span.from), Some(Region::Team(team)));
        assert_eq!(grid.region(span.to), Some(Region::Middle));
        assert!(span.planks() <= 34 && span.length() <= 2.0 * rules::BRIDGE_A_BUY);
        let back = grid.span(Region::Middle, Region::Sapphire(team), 0.0).expect("a span to a smaller island");
        assert!((back.length() - 38.0).abs() < 0.9, "sapphire {team}: {} m", back.length());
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
                assert!((inward.length() - 22.5).abs() < 0.6, "team {team}: {} m", inward.length());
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
    assert!((94.0..104.0).contains(&walked), "{walked} m to the pad, as the crow flies {}", from.distance(layout.amethyst_pads[0]));
    assert!(!built.joined(Region::Middle, Region::Core) && built.path(from, layout.amethyst_pads[MIDDLE_PAD]).is_none());
    let inward = grid.span_on(Region::Middle, Region::Core, layout.islands[0], Vec2::ZERO, 0.0).unwrap();
    for index in 0..=inward.planks() {
        built.hear(4, 1, index as u16, inward.rung(index));
    }
    assert!(built.joined(Region::Team(0), Region::Core) && built.joined(Region::Middle, Region::Core));
    let walked = walk(&built, layout.amethyst_pads[MIDDLE_PAD]);
    assert!((124.0..140.0).contains(&walked), "{walked} m to the pad in the void, as the crow flies {}", from.length());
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
