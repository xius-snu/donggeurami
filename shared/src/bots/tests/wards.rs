//! The tests of `wards` (Hajun's asks of 2026-12-14 about the computer's
//! players: the trap and the sentry: where one of the computer's players lays each).
//!
//! Each scene is one of the computer's players of team 0 (seat 4) on its
//! own island, on the real map, with bridges onto the island laid as a
//! game would lay them, asked where it would lay a trap or set a sentry
//! just now (`Squad::snare_spot`, `Squad::sentry_spot`), the same moment
//! over many seeds: by Hajun's rule for them the answer is a throw, so the
//! tests count how the answers fall, and hold the never over every one.

#[allow(unused_imports)]
use super::*;

use super::super::wards::{self, CLEAR, SENTRY_NEAREST};
use crate::bridge_wars::{SENTRY_HEALTH, SENTRY_REACH};

/// The seat of the computer's player in every scene: team 0's second.
const SEAT: usize = 4;

/// Team 0's island on `map`, with a bridge from it to each of `to`, laid
/// as a game lays one (by seat 0, team 0's first).
fn home_bridged(map: ArenaMap, to: &[Region]) -> Nav {
    let mut nav = Nav::arena(map);
    let spans: Vec<Span> = to
        .iter()
        .map(|&there| nav.grid().span(Region::Team(0), there, 0.0).unwrap_or_else(|| panic!("{map:?}: a span to {there:?}")))
        .collect();
    for (chain, span) in spans.into_iter().enumerate() {
        for index in 0..=span.planks() {
            nav.hear(0, chain as u16, index as u16, span.rung(index));
        }
    }
    nav
}

/// The bridges every scene has: to the middle of the map and to the two
/// smaller islands either side of team 0's.
fn bridged(map: ArenaMap) -> Nav {
    home_bridged(map, &[Region::Middle, Region::Sapphire(0), Region::Sapphire(1)])
}

/// Where team 0's anchor is on `map`, and a step from it toward its
/// island's middle, `back` metres.
fn by_anchor(map: ArenaMap, back: f32) -> (Vec2, Vec2) {
    let layout = map.layout();
    let anchor = layout.anchors[0];
    (anchor, anchor + (layout.islands[0] - anchor).normalize() * back)
}

/// One of the computer's players, `who`, reading a game as well as `wits`
/// says, standing `at` on `nav`, holding three traps and three sentries,
/// with nobody else about but whoever a test puts there.
struct Scene {
    nav: Nav,
    squad: Squad,
    bot: Bot,
    outfits: Outfits,
    mint: Mint,
    seats: Vec<Seen>,
    snares: Vec<Laid>,
    sentries: Vec<Placed>,
}

impl Scene {
    fn new(map: ArenaMap, nav: Nav, seed: u64, who: &str, wits: f32, at: Vec2) -> Self {
        let mut squad = Squad::new(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1, Skill::MODERATE, map);
        let feet = Vec3::new(at.x, nav.ground(at).expect("ground to stand on"), at.y);
        squad.seat(SEAT, feet, 0.0);
        assert!(squad.cast(SEAT, who), "nobody is called {who}");
        let mut bot = squad.bot(SEAT).expect("seated").clone();
        bot.temper.wits = wits;
        bot.competence = wits;
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        outfits.kits[SEAT] = Kit::default().holding(Utility::Snare, 3).holding(Utility::Sentry, 3);
        let mut seats = vec![Seen::default(); ARENA_SEATS];
        seats[SEAT] = Seen {
            at: feet,
            alive: true,
            in_play: true,
            health: 1.0,
            ..Seen::default()
        };
        Self {
            nav,
            squad,
            bot,
            outfits,
            mint: Mint::new(map, 0.0, &mut || 0.5),
            seats,
            snares: Vec::new(),
            sentries: Vec::new(),
        }
    }

    /// Someone of another team (seat 1, team 1's first) standing `at`.
    fn foe(&mut self, at: Vec2) {
        self.seats[1] = Seen {
            at: Vec3::new(at.x, self.nav.ground(at).unwrap_or(0.25), at.y),
            alive: true,
            in_play: true,
            person: true,
            health: 1.0,
            ..Seen::default()
        };
    }

    /// A sentry of team 0's standing `at`.
    fn sentry(&mut self, at: Vec2) {
        let floor = self.nav.ground(at).expect("ground for a sentry");
        let to = Vec3::new(at.x, floor, at.y);
        self.sentries.push(Placed {
            id: self.sentries.len() as u32,
            by: 0,
            lob: crate::bridge_wars::Lob { from: to, to, age: 10.0 },
            standing: true,
            health: SENTRY_HEALTH,
            reload: 0.0,
            hurt: 0.0,
        });
    }

    /// Where it would lay a trap just now, over `dt` seconds of wanting to.
    fn snare(&mut self, dt: f32) -> Option<Vec2> {
        let Scene { nav, squad, bot, outfits, mint, seats, snares, sentries } = self;
        let ways = squad.snare_ways(bot);
        squad.ward_leans(bot);
        let purses = [[0u16; 4]; ARENA_SEATS];
        let view = View { elapsed: 200.0, nav, seats, purses: &purses, outfits, mint, anchors: [120.0; ARENA_TEAMS], sticks: &[], traffic: None, snares, sentries, stock: None, units: &[], pulses: &[] };
        squad.snare_spot(bot, &ways, &view, dt)
    }

    /// Where it would set a sentry just now, over `dt` seconds of wanting
    /// to.
    fn set_sentry(&mut self, dt: f32) -> Option<Vec2> {
        let Scene { nav, squad, bot, outfits, mint, seats, snares, sentries } = self;
        squad.ward_leans(bot);
        let purses = [[0u16; 4]; ARENA_SEATS];
        let view = View { elapsed: 200.0, nav, seats, purses: &purses, outfits, mint, anchors: [120.0; ARENA_TEAMS], sticks: &[], traffic: None, snares, sentries, stock: None, units: &[], pulses: &[] };
        squad.sentry_spot(bot, &view, dt)
    }

    /// How much of its team's reaches `at` ([`wards::cover_at`]).
    fn cover(&self, at: Vec2) -> f32 {
        let purses = [[0u16; 4]; ARENA_SEATS];
        let view = View { elapsed: 200.0, nav: &self.nav, seats: &self.seats, purses: &purses, outfits: &self.outfits, mint: &self.mint, anchors: [120.0; ARENA_TEAMS], sticks: &[], traffic: None, snares: &self.snares, sentries: &self.sentries, stock: None, units: &[], pulses: &[] };
        wards::cover_at(&view, 0, at, self.nav.ground(at).unwrap_or(0.25))
    }
}

const WHO: [&str; 16] = [
    "ESTP", "ESFP", "ENTJ", "ENTP", "ENFJ", "ENFP", "ESTJ", "ESFJ", "INTJ", "INTP", "INFJ", "INFP", "ISTJ", "ISFJ", "ISTP", "ISFP",
];

/// Whether `at` is on the way in to team 0's anchor on `nav`: on a plank
/// off the land, or on the island's land within 2.5 m of the walk from
/// where a bridge comes ashore to the anchor.
fn on_the_way_in(nav: &Nav, anchor: Vec2, at: Vec2) -> bool {
    if nav.on_plank(at) && nav.grid().height(at).is_none() {
        return true;
    }
    wards::landings(nav, 0).into_iter().any(|shore| {
        let along = anchor - shore;
        let share = ((at - shore).dot(along) / along.length_squared()).clamp(0.0, 1.0);
        at.distance(shore + along * share) < 2.5
    })
}

#[test]
fn no_trap_of_a_bot_s_lies_where_someone_it_held_could_hit_its_own_anchor() {
    // Hajun, 2026-12-14: "not directly in front of their anchor cuz enemy
    // can break ur anchor even while trapped if u place the trap right
    // next to the anchor". The least a trap's middle may lie from its own
    // anchor is a blow's reach and the anchor's width, how far from a
    // trap's middle someone may be held, and how far a person held may
    // stray, with a metre in hand: never less than that.
    let held_hits = REACH + ANCHOR_RADIUS + crate::bridge_wars::SNARE_REACH + crate::bridge_wars::SNARE_FOOT + crate::bridge_wars::SNARE_SLACK;
    assert!(CLEAR >= held_hits + 0.99, "{CLEAR} m against {held_hits}");
    let (mut laid, mut asked) = (0, 0);
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let nav = bridged(map);
        let (anchor, _) = by_anchor(map, 0.0);
        let out = (map.layout().islands[0] - anchor).normalize();
        for seed in 0..48u64 {
            let who = WHO[seed as usize % WHO.len()];
            let wits = (seed % 5) as f32 / 4.0;
            // Standing by its anchor, a step or two from it, on its island.
            let at = anchor + Vec2::from_angle((seed % 7) as f32 - 3.0).rotate(out) * (1.5 + (seed % 3) as f32);
            if nav.grid().height(at).is_none() || !nav.walkable_at(at) {
                continue;
            }
            // Calm, with nobody about; and someone of another team stood
            // at every distance from its anchor, all round it.
            let mut foes: Vec<Option<Vec2>> = vec![None];
            for ring in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 11.0] {
                for spoke in 0..8 {
                    let there = anchor + Vec2::from_angle(spoke as f32 * std::f32::consts::TAU / 8.0) * ring;
                    if nav.ground(there).is_some() {
                        foes.push(Some(there));
                    }
                }
            }
            for foe in foes {
                let mut scene = Scene::new(map, nav.clone(), seed, who, wits, at);
                if let Some(there) = foe {
                    scene.foe(there);
                }
                for _ in 0..4 {
                    asked += 1;
                    if let Some(spot) = scene.snare(2.0) {
                        laid += 1;
                        let far = spot.distance(anchor);
                        assert!(far >= CLEAR, "{map:?}, seed {seed} ({who}), someone at {foe:?}: a trap {far:.2} m from its anchor, at {spot}");
                    }
                }
            }
        }
    }
    eprintln!("laid {laid} of {asked} times asked, every one clear of its anchor");
    assert!(laid * 10 >= asked, "laid {laid} of {asked}");
}

#[test]
fn at_home_a_bot_lays_its_trap_on_the_way_in_where_its_team_reaches_and_not_in_the_same_place_each_time() {
    // Hajun, 2026-12-14: "trap bots should gravitate toward placing the
    // trap on the bridge that comes towards their anchor ... and the
    // sentry and anchor laser can tick the enemy away while theyre trapped
    // too". Its team has a laser; nobody is about.
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let nav = bridged(map);
        let (anchor, at) = by_anchor(map, 2.0);
        let mut spots: Vec<Vec2> = Vec::new();
        let (mut way_in, mut covered, mut planks) = (0, 0, 0);
        for seed in 0..64u64 {
            let mut scene = Scene::new(map, nav.clone(), seed, WHO[seed as usize % 16], (seed % 5) as f32 / 4.0, at);
            scene.outfits.teams[0].laser = 1;
            let Some(spot) = (0..6).find_map(|_| scene.snare(2.0)) else {
                continue;
            };
            assert!(spot.distance(anchor) >= CLEAR);
            way_in += usize::from(on_the_way_in(&nav, anchor, spot));
            covered += usize::from(scene.cover(spot) > 0.0);
            planks += usize::from(nav.on_plank(spot) && nav.grid().height(spot).is_none());
            spots.push(spot);
        }
        let mut apart: Vec<(i32, i32)> = spots.iter().map(|spot| ((spot.x * 2.0).round() as i32, (spot.y * 2.0).round() as i32)).collect();
        apart.sort();
        apart.dedup();
        eprintln!(
            "{map:?}: laid in {} of 64, {way_in} on the way in, {covered} covered, {planks} on planks, {} places half a metre apart",
            spots.len(),
            apart.len()
        );
        assert!(spots.len() >= 48, "{map:?}: laid in {}", spots.len());
        assert!(way_in * 10 >= spots.len() * 9, "{map:?}: {way_in} of {} on the way in", spots.len());
        assert!(covered * 10 >= spots.len() * 9, "{map:?}: {covered} of {} covered", spots.len());
        assert!(planks * 2 >= spots.len(), "{map:?}: {planks} of {} on the planks", spots.len());
        assert!(apart.len() * 3 >= spots.len(), "{map:?}: {} places for {}", apart.len(), spots.len());
    }
}

#[test]
fn at_home_a_bot_sets_its_sentry_a_bit_out_from_its_anchor_toward_the_way_in_and_not_in_the_same_place_each_time() {
    // Hajun, 2026-12-14: "bots should gravitate toward putting them in
    // their own island like a bit near their anchor".
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let nav = bridged(map);
        let (anchor, at) = by_anchor(map, 2.0);
        let mut spots: Vec<Vec2> = Vec::new();
        for seed in 0..64u64 {
            let mut scene = Scene::new(map, nav.clone(), seed, WHO[seed as usize % 16], (seed % 5) as f32 / 4.0, at);
            let Some(spot) = (0..6).find_map(|_| scene.set_sentry(2.0)) else {
                continue;
            };
            let far = spot.distance(anchor);
            assert!(nav.grid().region(spot) == Some(Region::Team(0)) && nav.grid().height(spot).is_some() && !nav.on_plank(spot), "{map:?}, seed {seed}: at {spot}");
            assert!((SENTRY_NEAREST - 1e-3..=14.0).contains(&far), "{map:?}, seed {seed}: {far:.1} m from its anchor");
            spots.push(spot);
        }
        // The landings' reach: most watch over where a bridge comes ashore.
        let landings = wards::landings(&nav, 0);
        let watching = spots.iter().filter(|spot| landings.iter().any(|shore| shore.distance(**spot) <= SENTRY_REACH)).count();
        let mut apart: Vec<(i32, i32)> = spots.iter().map(|spot| (spot.x.round() as i32, spot.y.round() as i32)).collect();
        apart.sort();
        apart.dedup();
        eprintln!("{map:?}: set in {} of 64, {watching} with a landing in reach, {} places a metre apart", spots.len(), apart.len());
        assert!(spots.len() >= 48, "{map:?}: set in {}", spots.len());
        assert!(watching * 10 >= spots.len() * 9, "{map:?}: {watching} of {}", spots.len());
        assert!(apart.len() * 3 >= spots.len(), "{map:?}: {} places for {}", apart.len(), spots.len());
    }
}

#[test]
fn a_good_player_sets_its_sentry_first_and_lays_its_trap_under_it_and_a_poor_one_is_looser() {
    // With nothing of its team's over the way in, a good player mostly
    // keeps its trap (for a sentry first); a poor one mostly lays it all
    // the same. With a sentry over part of the way in, a good player's
    // traps are under it more often than a poor one's. And a good
    // player's sentries are nearer the line from its anchor to where a
    // bridge comes ashore.
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let nav = home_bridged(map, &[Region::Middle]);
        let (anchor, at) = by_anchor(map, 2.0);
        let shore = wards::landings(&nav, 0).into_iter().min_by(|a, b| a.distance(anchor).total_cmp(&b.distance(anchor))).expect("a landing");
        let toward = (shore - anchor).normalize();
        let (mut laid, mut under, mut off_line) = ([0usize; 2], [0usize; 2], [0f32; 2]);
        let mut set = [0usize; 2];
        for (which, wits) in [1.0f32, 0.0].into_iter().enumerate() {
            for seed in 0..60u64 {
                let who = WHO[seed as usize % 16];
                // Nothing over the way in.
                let mut bare = Scene::new(map, nav.clone(), seed, who, wits, at);
                if bare.snare(2.0).is_some() {
                    laid[which] += 1;
                }
                // A sentry of its team's two metres out toward the shore.
                let mut watched = Scene::new(map, nav.clone(), seed, who, wits, at);
                watched.sentry(anchor + toward * 2.5 + toward.perp() * 1.5);
                if let Some(spot) = (0..6).find_map(|_| watched.snare(2.0)) {
                    under[which] += usize::from(watched.cover(spot) > 0.0);
                }
                // Its own sentry, with none of its team's yet.
                let mut first = Scene::new(map, nav.clone(), seed + 1000, who, wits, at);
                if let Some(spot) = (0..6).find_map(|_| first.set_sentry(2.0)) {
                    set[which] += 1;
                    off_line[which] += (spot - anchor).normalize().angle_to(toward).abs();
                }
            }
        }
        let mean = |which: usize| off_line[which] / set[which].max(1) as f32;
        eprintln!(
            "{map:?}: with nothing over the way in, laid by a good player {} of 60 and a poor one {}; under a sentry, {} and {}; their sentries off the line to the shore by {:.2} and {:.2} radians",
            laid[0],
            laid[1],
            under[0],
            under[1],
            mean(0),
            mean(1)
        );
        assert!(laid[0] * 2 <= laid[1], "{map:?}: laid {laid:?}");
        assert!(laid[1] >= 15, "{map:?}: a poor one laid {}", laid[1]);
        assert!(under[0] >= under[1] && under[0] >= 48, "{map:?}: under a sentry {under:?}");
        assert!(set[0] >= 48 && set[1] >= 30, "{map:?}: set {set:?}");
        assert!(mean(0) * 2.0 < mean(1), "{map:?}: off the line {:.2} against {:.2}", mean(0), mean(1));
    }
}

#[test]
fn someone_coming_at_a_bot_s_anchor_is_trapped_on_their_way_in_and_never_at_its_foot() {
    // A trap laid for someone of another team at its anchor: before
    // 2026-12-14 at their feet, or between them and the anchor a metre or
    // two from it. Now on their way in, clear of the anchor, and nothing
    // for one already within that.
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let nav = bridged(map);
        let (anchor, at) = by_anchor(map, 2.0);
        let shore = wards::landings(&nav, 0).into_iter().min_by(|a, b| a.distance(anchor).total_cmp(&b.distance(anchor))).expect("a landing");
        let toward = (shore - anchor).normalize();
        let (mut near, mut far) = (0, 0);
        for seed in 0..40u64 {
            for (out, counts) in [(3.0f32, &mut near), (7.0, &mut far)] {
                let mut scene = Scene::new(map, nav.clone(), seed, WHO[seed as usize % 16], 0.5, at);
                let there = anchor + toward * out;
                scene.foe(there);
                if let Some(spot) = (0..4).find_map(|_| scene.snare(2.0)) {
                    assert!(spot.distance(anchor) >= CLEAR, "{map:?}, seed {seed}: at {spot}, {} m from its anchor", spot.distance(anchor));
                    *counts += 1;
                }
            }
        }
        eprintln!("{map:?}: laid for one 3 m from the anchor {near} of 40, for one 7 m out {far} of 40");
        assert!(far >= 20, "{map:?}: {far}");
    }
}
