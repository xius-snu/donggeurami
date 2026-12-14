//! The tests of `centre` (Hajun's asks of 2026-12-14 about the computer's
//! players: the middle of the map and its amethyst: how much they go for it, where they stand about there, and the way a raid takes).

#[allow(unused_imports)]
use super::*;

use super::super::centre::{ROAD_IN, about_the_ring, in_a_lane};
use crate::bridge_wars::Bus;

/// `map`'s grid with bridges laid (by seat 7) between each pair of lands
/// in `ways`, a little to one side of the straight line.
fn laid(map: ArenaMap, ways: &[(Region, Region)]) -> Nav {
    let mut nav = Nav::arena(map);
    for (chain, &(from, to)) in ways.iter().enumerate() {
        let span = span_between(nav.grid(), 0, from, to, 0.0).expect("a span between them");
        for index in 0..=span.planks() {
            nav.hear(7, chain as u16, index as u16, span.rung(index));
        }
    }
    nav
}

/// Everyone at home on `map`, standing, nobody of the people.
fn at_home(map: ArenaMap) -> Vec<Seen> {
    let layout = map.layout();
    (0..ARENA_SEATS)
        .map(|seat| {
            let home = layout.islands[seat % ARENA_TEAMS];
            Seen {
                at: Vec3::new(home.x, 0.25, home.y),
                alive: true,
                in_play: true,
                health: 1.0,
                ..Seen::default()
            }
        })
        .collect()
}

/// A squad on `map` thrown from `seed`, with the computer in `seat` as
/// `who`, standing at `at`, and the bot taken out of it to be asked
/// things of (put it back with `squad.bots[seat] = Some(bot)`).
fn one(map: ArenaMap, seed: u64, seat: usize, who: &str, nav: &Nav, at: Vec2) -> (Squad, Bot) {
    let mut squad = Squad::new(seed, Skill::MODERATE, map);
    let ground = nav.ground(at).unwrap_or(0.25);
    squad.seat(seat, Vec3::new(at.x, ground, at.y), 0.0);
    assert!(squad.cast(seat, who));
    let bot = squad.bots[seat].take().expect("seated");
    (squad, bot)
}

/// What everything else a view holds is, for these tests: nothing lying,
/// nothing bought, nobody's purse.
struct Rest {
    outfits: Outfits,
    mint: Mint,
    purses: [[u16; 4]; ARENA_SEATS],
}

impl Rest {
    fn new(map: ArenaMap) -> Self {
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        Self { outfits, mint: Mint::new(map, 0.0, &mut || 0.5), purses: [[0; 4]; ARENA_SEATS] }
    }

    fn view<'a>(&'a self, nav: &'a Nav, seats: &'a [Seen], now: f32) -> View<'a> {
        View {
            elapsed: now,
            nav,
            seats,
            purses: &self.purses,
            outfits: &self.outfits,
            mint: &self.mint,
            anchors: [120.0; ARENA_TEAMS],
            sticks: &[],
            traffic: None,
            snares: &[],
            sentries: &[],
            stock: None,
            units: &[],
            pulses: &[],
        }
    }
}

#[test]
fn a_raid_on_the_town_s_map_goes_by_the_centre_by_a_place_thrown_for_it_and_some_go_straight() {
    // Hajun's map, team 0's island and team 1's each joined to the middle;
    // one of team 0's on the middle at the end of its own bridge, setting
    // out on a raid on team 1, two hundred times over, each a game of its
    // own: the same moment, the same kind of player.
    let nav = laid(ArenaMap::Town, &[(Region::Team(0), Region::Middle), (Region::Team(1), Region::Middle)]);
    let from = nav.nearest_walkable(Vec2::new(0.0, 66.0)).expect("the middle at team 0's way");
    let rest = Rest::new(ArenaMap::Town);
    let seen = at_home(ArenaMap::Town);
    let view = rest.view(&nav, &seen, 300.0);
    let (own, theirs) = (Layout::TOWN.islands[0].normalize(), Layout::TOWN.islands[1].normalize());
    let (mut straight, mut both, mut own_side, mut their_side) = (0, 0, 0, 0);
    let mut places: Vec<Vec2> = Vec::new();
    for seed in 0..200 {
        let (mut squad, mut bot) = one(ArenaMap::Town, seed, 4, "ESTP", &nav, from);
        bot.goal = Goal::Raid(1);
        bot.goal_since = 299.0;
        let first = squad.raid_way(&mut bot, &view, 1);
        let via = bot.centre.via.expect("thrown");
        assert_eq!(usize::from(via.victim), 1);
        let legs: Vec<Vec2> = via.legs.iter().flatten().copied().collect();
        assert_eq!(first, legs.first().copied(), "seed {seed}: it makes for the first place first");
        // Every place in the ring: inside the road, and where no bus sweeps
        // (a never).
        for at in &legs {
            assert!(at.length() < ROAD_IN && !in_a_lane(&Layout::TOWN, *at), "seed {seed}: by {at}, {} m out", at.length());
            assert!(about_the_ring(&nav, *at), "seed {seed}: {at} is in the ring");
        }
        match (via.legs[0], via.legs[1]) {
            (None, None) => straight += 1,
            (Some(a), Some(b)) => {
                both += 1;
                assert!(a.normalize().dot(own) > 0.8 && b.normalize().dot(theirs) > 0.8, "seed {seed}: its own side and then theirs, {a} and {b}");
            }
            (Some(a), None) => {
                own_side += 1;
                assert!(a.normalize().dot(own) > 0.8);
            }
            (None, Some(b)) => {
                their_side += 1;
                assert!(b.normalize().dot(theirs) > 0.8);
            }
        }
        places.extend(legs);
        // Asked again in the same raid, the same way; and in another raid
        // (another goal's time), thrown again.
        let again = squad.raid_way(&mut bot, &view, 1);
        assert_eq!(again, first, "seed {seed}: kept to for the raid");
    }
    // Mostly by the centre, and some straight: nothing is a definite
    // if-then. And the place is not the same twice.
    assert!(straight >= 10 && straight <= 110, "straight {straight} of 200");
    assert!(both >= 20 && own_side >= 10 && their_side >= 10, "both sides {both}, its own {own_side}, theirs {their_side}");
    places.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    places.dedup_by(|a, b| a.distance(*b) < 0.5);
    assert!(places.len() >= 50, "{} places", places.len());
    let outs: Vec<f32> = places.iter().map(|at| at.length()).collect();
    let (nearest, furthest) = outs.iter().fold((f32::MAX, 0.0f32), |(a, b), out| (a.min(*out), b.max(*out)));
    assert!(furthest - nearest > 6.0, "how near the middle is thrown: from {nearest} to {furthest} m");
}

#[test]
fn a_raid_goes_by_the_place_and_on_and_on_mars_goes_straight_as_it_did() {
    // Come within so near of the first place inside the road, it is on to
    // the next, and then straight.
    let nav = laid(ArenaMap::Town, &[(Region::Team(0), Region::Middle), (Region::Team(1), Region::Middle)]);
    let from = nav.nearest_walkable(Vec2::new(0.0, 66.0)).expect("the middle");
    let rest = Rest::new(ArenaMap::Town);
    let seen = at_home(ArenaMap::Town);
    let view = rest.view(&nav, &seen, 300.0);
    let mut went = 0;
    for seed in 0..60 {
        let (mut squad, mut bot) = one(ArenaMap::Town, seed, 4, "ESTP", &nav, from);
        bot.goal = Goal::Raid(1);
        bot.goal_since = 299.0;
        let Some(first) = squad.raid_way(&mut bot, &view, 1) else {
            continue;
        };
        went += 1;
        bot.body.at = Vec3::new(first.x, 0.25, first.y);
        let next = squad.raid_way(&mut bot, &view, 1);
        assert_ne!(next, Some(first), "seed {seed}: on from {first}");
        if let Some(next) = next {
            bot.body.at = Vec3::new(next.x, 0.25, next.y);
            assert_eq!(squad.raid_way(&mut bot, &view, 1), None, "seed {seed}: straight on");
        }
    }
    assert!(went > 20);
    // On Mars every way to another team's island runs by its middle
    // already: no raid is sent round by it.
    let nav = Nav::arena(ArenaMap::Mars);
    let from = Layout::MARS.islands[0];
    let rest = Rest::new(ArenaMap::Mars);
    let seen = at_home(ArenaMap::Mars);
    let view = rest.view(&nav, &seen, 300.0);
    for seed in 0..60 {
        let (mut squad, mut bot) = one(ArenaMap::Mars, seed, 4, "ESTP", &nav, from);
        bot.goal = Goal::Raid(1);
        assert_eq!(squad.raid_way(&mut bot, &view, 1), None);
    }
}

#[test]
fn nobody_is_sent_to_look_about_or_to_wait_where_a_bus_sweeps() {
    // A never, over many seeds and from many places: every place to look
    // about from and every pad waited by on the town's map is clear of the
    // buses' lanes.
    let nav = laid(
        ArenaMap::Town,
        &[(Region::Team(0), Region::Middle), (Region::Team(1), Region::Middle), (Region::Middle, Region::Core), (Region::Middle, Region::Sapphire(0))],
    );
    let rest = Rest::new(ArenaMap::Town);
    let seen = at_home(ArenaMap::Town);
    let mut looked = 0;
    for pad in Layout::TOWN.amethyst_pads {
        assert!(!in_a_lane(&Layout::TOWN, pad));
    }
    for seed in 0..60 {
        for (which, from) in [Vec2::new(0.0, 120.0), Vec2::new(0.0, 66.0), Vec2::new(-60.0, 10.0), Vec2::new(0.0, 36.0)].into_iter().enumerate() {
            let from = nav.nearest_walkable(from).expect("land");
            let view = rest.view(&nav, &seen, 200.0 + which as f32);
            let (mut squad, mut bot) = one(ArenaMap::Town, seed, 4, ["ENFP", "ESTP", "ISFJ", "INTJ"][which], &nav, from);
            for _ in 0..6 {
                if let Some(to) = squad.lookout(&bot, &view) {
                    looked += 1;
                    assert!(Bus::sweeps(to, BODY).is_none(), "seed {seed}: sent to look about from {to}, {} m out", to.length());
                }
            }
            let mut offers = Vec::new();
            bot.out = true;
            squad.ring_offers(&mut bot, &view, true, &|a, b| nav.connected(a, b), &mut offers);
            for (_, goal) in offers {
                let Goal::Fetch(at, _) = goal else { panic!("a wait is a fetch") };
                assert!(Bus::sweeps(at, BODY).is_none(), "seed {seed}: sent to wait at {at}");
            }
        }
    }
    assert!(looked > 600);
}

#[test]
fn whoever_looks_about_on_the_town_s_map_looks_about_the_ring_more_than_anywhere() {
    let nav = laid(ArenaMap::Town, &[(Region::Team(0), Region::Middle), (Region::Middle, Region::Core), (Region::Middle, Region::Sapphire(0))]);
    let rest = Rest::new(ArenaMap::Town);
    let seen = at_home(ArenaMap::Town);
    let view = rest.view(&nav, &seen, 200.0);
    let from = nav.nearest_walkable(Vec2::new(0.0, 120.0)).expect("home");
    let (mut ring, mut core, mut all) = (0, 0, 0);
    for seed in 0..100 {
        let (mut squad, bot) = one(ArenaMap::Town, seed, 4, "ENFP", &nav, from);
        if let Some(to) = squad.lookout(&bot, &view) {
            all += 1;
            ring += usize::from(about_the_ring(&nav, to));
            core += usize::from(nav.grid().region(to) == Some(Region::Core));
        }
    }
    assert!(ring * 10 >= all * 6 && core > 5 && ring < all, "in the ring {ring} of {all}, on the island in the void {core}");
}

#[test]
fn one_out_waits_by_a_pad_as_who_it_is_has_it_and_not_the_same_way_every_time() {
    // Hajun's map, team 0's way to the middle and the middle's to the island
    // in the void laid; one of team 0's, in the mood to be out, at the end
    // of its bridge, thinking of a wait by a pad: whether it goes, which
    // pad, for how long, over many seeds, for a roamer and a homebody.
    let nav = laid(ArenaMap::Town, &[(Region::Team(0), Region::Middle), (Region::Middle, Region::Core)]);
    let from = nav.nearest_walkable(Vec2::new(0.0, 66.0)).expect("the middle");
    let rest = Rest::new(ArenaMap::Town);
    let seen = at_home(ArenaMap::Town);
    // Late enough for the other teams' pads to be fair to most.
    let view = rest.view(&nav, &seen, 400.0);
    let waits = |who: &str| {
        let (mut went, mut pads, mut scores) = (0, [0u32; 5], Vec::new());
        for seed in 0..200 {
            let (mut squad, mut bot) = one(ArenaMap::Town, seed, 4, who, &nav, from);
            bot.out = true;
            let mut offers = Vec::new();
            squad.ring_offers(&mut bot, &view, true, &|a, b| nav.connected(a, b), &mut offers);
            if let Some(wait) = bot.centre.wait {
                went += 1;
                pads[wait.pad] += 1;
                scores.push(offers[0].0);
                assert_eq!(offers.len(), 1);
                // Waited by, it is offered again while it lasts, and not
                // thrown again.
                let mut again = Vec::new();
                squad.ring_offers(&mut bot, &view, true, &|a, b| nav.connected(a, b), &mut again);
                assert_eq!(again, offers);
            } else {
                assert!(offers.is_empty());
            }
        }
        scores.sort_by(f32::total_cmp);
        scores.dedup();
        (went, pads, scores.len())
    };
    let (roamer, pads, scores) = waits("ENFP");
    let (homebody, _, _) = waits("ISFJ");
    // Sometimes and not always, the roamer the oftener; by its own pad
    // most, the island in the void next, and others' too; and what it is
    // worth thrown each time.
    assert!(roamer > 40 && roamer < 190, "the roamer waited {roamer} times of 200");
    assert!(homebody < roamer, "the homebody {homebody}, the roamer {roamer}");
    assert!(pads[0] > pads[1] && pads[4] > 0 && pads[1] + pads[2] + pads[3] > 0, "by pad {pads:?}");
    assert!(scores > roamer / 2, "{scores} different scores of {roamer}");
}

#[test]
fn how_whole_one_has_to_be_to_wait_by_a_pad_is_thrown_and_not_a_fixed_mark() {
    // The same roamer at the same moment, over many seeds, whole, a little
    // hurt and badly hurt (since 2026-12-14, the lane's checker: a fixed 60%
    // until then): a little hurt, some go and some do not; badly hurt, none.
    let nav = laid(ArenaMap::Town, &[(Region::Team(0), Region::Middle), (Region::Middle, Region::Core)]);
    let from = nav.nearest_walkable(Vec2::new(0.0, 66.0)).expect("the middle");
    let rest = Rest::new(ArenaMap::Town);
    let went = |health: f32| {
        let mut seen = at_home(ArenaMap::Town);
        seen[4].health = health;
        let view = rest.view(&nav, &seen, 400.0);
        (0..200)
            .filter(|&seed| {
                let (mut squad, mut bot) = one(ArenaMap::Town, seed, 4, "ENFP", &nav, from);
                bot.out = true;
                squad.ring_offers(&mut bot, &view, true, &|a, b| nav.connected(a, b), &mut Vec::new());
                bot.centre.wait.is_some()
            })
            .count()
    };
    let (whole, hurt, badly) = (went(1.0), went(0.6), went(0.3));
    assert!(hurt > 0 && hurt < whole, "whole {whole}, a little hurt {hurt} of 200");
    assert_eq!(badly, 0, "badly hurt");
}

#[test]
fn amethyst_is_worth_more_than_it_was_and_more_on_the_town_s_map_than_on_mars() {
    // What two pieces on a team's own pad are worth from its island's
    // middle, on each map, as it was (`MORE_AMETHYST` off) and as it is,
    // over many bots.
    let worth = |map: ArenaMap| {
        let nav = Nav::arena(map);
        let layout = map.layout();
        let rest = Rest::new(map);
        let seen = at_home(map);
        let view = rest.view(&nav, &seen, 200.0);
        let home = layout.islands[0];
        let far = home.distance(layout.amethyst_pads[0]);
        let before = 0.56 + 0.16 - far / 300.0;
        let mut sum = 0.0;
        let mut each = Vec::new();
        for seed in 0..100 {
            let (mut squad, mut bot) = one(map, seed, 4, "ESTJ", &nav, home);
            let score = squad.amethyst_score(&mut bot, &view, 0, 2, 0.0);
            sum += score;
            each.push(score);
        }
        each.sort_by(f32::total_cmp);
        (sum / 100.0 - before, each[90] - each[10])
    };
    let (town, town_spread) = worth(ArenaMap::Town);
    let (mars, mars_spread) = worth(ArenaMap::Mars);
    assert!(town > 0.1 && mars > 0.0 && mars < town, "worth more by {town} on the town's map, {mars} on Mars");
    assert!(town_spread > 0.03 && mars_spread > 0.02, "keener and less keen: {town_spread}, {mars_spread}");
}

#[test]
fn the_keeper_goes_for_its_amethyst_now_and_then_and_never_with_someone_near_its_island() {
    let nav = laid(ArenaMap::Town, &[(Region::Team(0), Region::Middle)]);
    let rest = Rest::new(ArenaMap::Town);
    let home = Layout::TOWN.islands[0];
    let clear = at_home(ArenaMap::Town);
    let mut near = clear.clone();
    // One of team 1's, 15 m from team 0's island's middle.
    near[1].at = Vec3::new(home.x + 15.0, 0.25, home.y - 4.0);
    let (mut went, mut never) = (0, 0);
    for seed in 0..200 {
        let (mut squad, mut bot) = one(ArenaMap::Town, seed, 4, "ENFP", &nav, home);
        let view = rest.view(&nav, &clear, 300.0);
        went += usize::from(squad.keeper_errand(&mut bot, &view, true));
        // Not one that goes out anyway, nor with nobody's base to keep.
        assert!(!squad.keeper_errand(&mut bot, &view, false));
        let (mut squad, mut bot) = one(ArenaMap::Town, seed, 4, "ENFP", &nav, home);
        let view = rest.view(&nav, &near, 300.0);
        never += usize::from(squad.keeper_errand(&mut bot, &view, true));
    }
    assert!(went > 10 && went < 190, "out for amethyst {went} times of 200");
    assert_eq!(never, 0, "with someone by its island");
}

#[test]
fn teams_bridge_in_to_the_island_in_the_void_sooner_on_the_town_s_map() {
    // From when a team means to bridge in to the island in the void, over
    // many games: thrown, and sooner than it was (100 to 260 s).
    let mut froms = Vec::new();
    for seed in 0..200 {
        let squad = {
            let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
            for seat in 0..ARENA_SEATS {
                let home = Layout::TOWN.islands[seat % ARENA_TEAMS];
                squad.seat(seat, Vec3::new(home.x, 0.25, home.y), 0.0);
            }
            squad
        };
        froms.extend((0..ARENA_TEAMS).map(|team| squad.plan(team).core_from));
    }
    let mean = froms.iter().sum::<f32>() / froms.len() as f32;
    let (least, most) = froms.iter().fold((f32::MAX, 0.0f32), |(a, b), from| (a.min(*from), b.max(*from)));
    assert!(least >= Tactics::TOWN.core_from.0 && most <= Tactics::TOWN.core_from.1 && most - least > 80.0, "from {least} to {most}");
    assert!(mean < (CORE_FROM.0 + CORE_FROM.1) * 0.5 - 40.0, "{mean} s on average");
}
