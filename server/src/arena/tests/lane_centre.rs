//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the middle of the map and its amethyst: how much they go for it, where they stand about there, and the way a raid takes:
//! what came of it in a whole game of the computer's players ([`Told`], for
//! `many_games_of_bots`), and its own whole-flow tests, a computer's seat
//! in a real [`Game`].
//!
//! Hajun, 2026-12-14: "update the bots in bridgewars so they kinda try to
//! get amethyst a bit more than now (especially in pvptownmap the bots are
//! soo rarely seen around the center - should be around center in the
//! ring and the middle island rather than on the street too, and even when
//! they go on raid they should like first head near the center then go to
//! another island rather than going by the edge. for pvptownmap2, it is
//! ok, but still should get more amethyst slightly more than now ...)".
//! What is counted here is what tells whether they do: where each stood
//! (the island in the void, a step, the ring inside the road, the street a
//! bus sweeps, the rest of the middle, a bridge, home), the amethyst taken
//! off each pad and by whom, how near the middle each raid's way came, and
//! how often a bus ran one of them over. Watched from outside, off what the
//! game keeps, so that nothing of the brain is touched to count it.

#[allow(unused_imports)]
use super::*;

use roundtown_net::bots::{Goal, Role};
use roundtown_net::bridge_wars::{Bus, Down, FIRST_AMETHYST};
use roundtown_net::nav::Region;
use roundtown_net::{Item, MIDDLE_PAD};

/// Where one of them can stand, as this tally sorts it: on the island in
/// the void (on Mars, the island under the dome), on a stone step (on
/// Mars, a landing with a rock on it), in the ring inside the road (on
/// Mars, a landing with an amethyst pad), on the street where a bus sweeps
/// (the town's alone), on the rest of the middle, on a bridge, on its own
/// island, and anywhere else (another team's island, a smaller one).
const PLACES: usize = 8;
const PLACE_NAMES: [&str; PLACES] = [
    "on the island in the void",
    "on a step",
    "in the ring",
    "on the street",
    "the rest of the middle",
    "on a bridge",
    "at home",
    "elsewhere",
];

/// What one of them can be about, as this tally sorts it: in a fight, on a
/// raid, after someone, for what lies on a pad or was dropped, looking
/// about, at a stand, laying a bridge, home with nothing to do, and the
/// rest.
const ABOUTS: usize = 9;
const ABOUT: [&str; ABOUTS] = ["fighting", "raiding", "hunting", "fetching", "looking about", "shopping", "laying", "idle", "else"];

/// What `bot` is about, as [`ABOUT`] sorts it.
fn about(bot: &roundtown_net::bots::Bot) -> usize {
    if bot.stance().is_some() {
        return 0;
    }
    match bot.goal() {
        Goal::Raid(_) => 1,
        Goal::Hunt => 2,
        Goal::Fetch(..) => 3,
        Goal::Scout(_) => 4,
        Goal::Shop(_) => 5,
        Goal::Lay(..) => 6,
        Goal::Idle => 7,
        _ => 8,
    }
}

/// How far from the middle of the town's map the road begins, in metres:
/// the inner half of the ring road runs from 44 to 56 m out
/// (`bridge_wars::LANES`); inside that is "the ring".
const ROAD_FROM: f32 = 44.0;

/// How near the middle a raid's way must come on Mars to be said to go by
/// it, in metres: the landings with a rock on each are 27.2 to 27.6 m out,
/// the landings with a pad 28.3 (mine, for telling it, as the road is on
/// the town's).
const MARS_NEAR: f32 = 30.0;

/// How near a pad one of them must stand to be the one that took what
/// went off it, in metres: a pad is 2 m square, and a body takes what is
/// within its reach.
const TAKER_WITHIN: f32 = 3.5;

/// What came of it in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    /// Whether it was played on Mars, and what its map is called
    /// (`ArenaMap::name`: the volcano's games, since later on 2026-12-14,
    /// are told as the town's are, under their own name, what is said of
    /// the road and the street being the town's alone).
    pub(super) mars: bool,
    pub(super) map: &'static str,
    /// Seconds standing before the anchors break, by role (the keeper's
    /// first, the one that goes out's second), and of those, by where
    /// ([`PLACES`]).
    pub(super) alive: [f32; 2],
    pub(super) at: [[f32; PLACES]; 2],
    /// Seconds standing still where a bus sweeps, by role.
    pub(super) still_on_street: [f32; 2],
    /// Seconds where a bus sweeps, all eight together, by what each was
    /// about ([`ABOUT`]), and of those standing still.
    pub(super) street_about: [f32; ABOUTS],
    pub(super) still_about: [f32; ABOUTS],
    /// Seconds moving where a bus sweeps, all eight together: across the
    /// road (within 45 degrees of straight out from the middle or in), and
    /// along it.
    pub(super) across: [f32; 2],
    /// Seconds within 6 m of one of the four amethyst pads of the ring
    /// (Mars's landings'), by role.
    pub(super) by_a_ring_pad: [f32; 2],
    /// Amethyst taken off each of the five pads; and by whom, by role,
    /// off its own team's pad of the ring, another team's, the middle's,
    /// or with nobody near to say.
    pub(super) pads: [u32; 5],
    pub(super) takers: [[u32; 3]; 2],
    pub(super) nobody: u32,
    /// How many pieces the five pads made in the game, by the clock they go
    /// by, whether or not one was taken (a pad holding two makes none).
    pub(super) made: u32,
    /// When each team first took amethyst off a pad, and when any first
    /// came into its purses (off a pad, a kill or what lay about).
    pub(super) first_pad: [Option<f32>; ARENA_TEAMS],
    pub(super) first_purse: [Option<f32>; ARENA_TEAMS],
    /// Raids set off on, and of those that stepped onto the island they
    /// were for, how near the middle of the map each one's way came, in
    /// metres, from setting off to stepping on.
    pub(super) raids: u32,
    pub(super) landed: Vec<f32>,
    /// How many times a bus ran one of the players over, and by what it
    /// was about.
    pub(super) run_over: u32,
    pub(super) run_over_about: [u32; ABOUTS],
    /// What the brain says of why (`Squad::centre_tally`), as the game
    /// ended: waits by a pad begun (its own of the ring, another team's,
    /// the middle's), keepers out for amethyst, raids by the centre and
    /// straight, places to look about from in the ring or on the island in
    /// the void and elsewhere.
    pub(super) waits: [u32; 3],
    pub(super) errands: u32,
    pub(super) raid_ways: [u32; 2],
    pub(super) looks: [u32; 2],
}

/// What is kept from frame to frame of one game to tell it.
pub(super) struct Watch {
    /// What lay on each amethyst pad a frame ago.
    lying: [usize; 5],
    /// What amethyst each held a frame ago.
    held: [u16; ARENA_SEATS],
    /// Each one's raid, if on one: whose island, how near the middle it
    /// has come so far, and whether it has stepped onto the island.
    raid: [Option<(u8, f32, bool)>; ARENA_SEATS],
    /// Whether each lay run over a frame ago.
    flat: [bool; ARENA_SEATS],
    /// Where each stood a frame ago.
    was: [Vec2; ARENA_SEATS],
}

impl Watch {
    /// As the game begins.
    pub(super) fn new(game: &Game, told: &mut Told) -> Self {
        told.mars = game.map == ArenaMap::Mars;
        told.map = game.map.name();
        Self {
            lying: std::array::from_fn(|pad| game.mint.held(FIRST_AMETHYST + pad)),
            held: std::array::from_fn(|seat| game.purses[seat][Item::Amethyst.index()]),
            raid: [None; ARENA_SEATS],
            flat: [false; ARENA_SEATS],
            was: std::array::from_fn(|seat| game.at[seat].xz()),
        }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, dt: f32) {
        let now = game.elapsed;
        let early = now < ANCHORS_BREAK;
        let layout = game.layout();
        let grid = game.nav.grid();
        let mars = game.map == ArenaMap::Mars;
        for seat in 0..ARENA_SEATS {
            let Some(bot) = game.squad.bot(seat) else {
                continue;
            };
            let standing = game.alive(seat);
            let role = usize::from(bot.role() == Role::Runner);
            let team = usize::from(arena_team(seat));
            let at3 = game.at[seat];
            let at = at3.xz();
            let land = grid.height(at).and_then(|_| grid.region(at));
            let was = std::mem::replace(&mut self.was[seat], at);
            if standing && early {
                told.alive[role] += dt;
                let street = layout.buses && at3.y.abs() < 1.5 && Bus::sweeps(at, BODY_RADIUS).is_some();
                let place = match land {
                    None => 5,
                    Some(Region::Team(own)) if usize::from(own) == team => 6,
                    _ if street => 3,
                    Some(Region::Core) => 0,
                    Some(Region::Middle) if mars => 0,
                    Some(Region::Step(_) | Region::Stone(_)) => 1,
                    Some(Region::Landing(_)) => 2,
                    Some(Region::Middle | Region::Pocket) if !mars && at.length() < ROAD_FROM => 2,
                    Some(Region::Middle | Region::Pocket) => 4,
                    Some(_) => 7,
                };
                told.at[role][place] += dt;
                if street {
                    told.street_about[about(bot)] += dt;
                    let went = at - was;
                    if went.length() >= 0.3 * dt {
                        let out = at.normalize_or_zero();
                        told.across[usize::from(went.normalize_or_zero().dot(out).abs() < std::f32::consts::FRAC_1_SQRT_2)] += dt;
                    }
                }
                if street && at.distance(was) < 0.3 * dt {
                    told.still_on_street[role] += dt;
                    told.still_about[about(bot)] += dt;
                }
                if layout.amethyst_pads[..4].iter().any(|pad| pad.distance(at) < 6.0) {
                    told.by_a_ring_pad[role] += dt;
                }
            }
            // A raid: how near the middle its way comes, until it steps
            // onto the island it is for.
            match bot.goal() {
                Goal::Raid(victim) if standing => {
                    let far = at.length();
                    let raid = match self.raid[seat] {
                        Some((was, least, landed)) if was == victim => (victim, least.min(far), landed),
                        _ => {
                            told.raids += 1;
                            (victim, far, false)
                        }
                    };
                    let (victim, least, landed) = raid;
                    let ashore = land == Some(Region::Team(victim));
                    if ashore && !landed {
                        told.landed.push(least);
                    }
                    self.raid[seat] = Some((victim, least, landed || ashore));
                }
                _ => self.raid[seat] = None,
            }
            // Run over by a bus, just now.
            let flat = game.flat.get(seat).is_some_and(|flat| *flat > 0.0) && game.down.get(seat) == Some(&Down::RunOver);
            if flat && !self.flat[seat] {
                told.run_over += 1;
                told.run_over_about[about(bot)] += 1;
            }
            self.flat[seat] = flat;
            // Amethyst into its purses, from wherever.
            let held = game.purses[seat][Item::Amethyst.index()];
            if held > self.held[seat] && told.first_purse[team].is_none() {
                told.first_purse[team] = Some(now);
            }
            self.held[seat] = held;
        }
        // Amethyst taken off the pads, and by whom: whoever stands nearest
        // the pad, within reach of it.
        for pad in 0..5 {
            let lying = game.mint.held(FIRST_AMETHYST + pad);
            let taken = self.lying[pad].saturating_sub(lying) as u32;
            self.lying[pad] = lying;
            if taken == 0 {
                continue;
            }
            told.pads[pad] += taken;
            let at = layout.amethyst_pads[pad];
            let taker = (0..ARENA_SEATS)
                .filter(|&seat| game.alive(seat) && game.at[seat].xz().distance(at) < TAKER_WITHIN)
                .min_by(|&a, &b| game.at[a].xz().distance(at).total_cmp(&game.at[b].xz().distance(at)));
            match taker.and_then(|seat| game.squad.bot(seat).map(|bot| (seat, bot.role()))) {
                Some((seat, role)) => {
                    let team = usize::from(arena_team(seat));
                    let whose = if pad == MIDDLE_PAD {
                        2
                    } else if pad == team {
                        0
                    } else {
                        1
                    };
                    told.takers[usize::from(role == Role::Runner)][whose] += taken;
                    told.first_pad[team].get_or_insert(now);
                }
                None => told.nobody += taken,
            }
        }
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        let mut at = 0.0;
        while {
            at = roundtown_net::bridge_wars::next_at(Item::Amethyst, at);
            at <= game.elapsed
        } {
            told.made += game.layout().amethyst_pads.len() as u32;
        }
        let brain = game.squad.centre_tally();
        told.waits = brain.waits;
        told.errands = brain.errands;
        told.raid_ways = [brain.by_the_centre, brain.straight];
        told.looks = brain.looks;
    }
}

/// The share `part` is of `whole`, in percent.
fn share(part: f32, whole: f32) -> f32 {
    100.0 * part / whole.max(1e-6)
}

/// Says what came of it over `games`, map by map.
pub(super) fn tell(games: &[&Told]) {
    for map in ArenaMap::ALL.map(ArenaMap::name) {
        let games: Vec<&Told> = games.iter().copied().filter(|game| game.map == map).collect();
        if games.is_empty() {
            continue;
        }
        let mars = games[0].mars;
        let count = games.len() as f32;
        let alive: [f32; 2] = std::array::from_fn(|role| games.iter().map(|game| game.alive[role]).sum());
        let at: [[f32; PLACES]; 2] = std::array::from_fn(|role| std::array::from_fn(|place| games.iter().map(|game| game.at[role][place]).sum()));
        let places: Vec<String> = (0..PLACES)
            .map(|place| format!("{} {:.1}% / {:.1}%", PLACE_NAMES[place], share(at[0][place], alive[0]), share(at[1][place], alive[1])))
            .collect();
        println!("centre: {map}, {} games; where they stood before 14:00, keepers / those that go out: {}", games.len(), places.join(", "));
        let all: [f32; PLACES] = std::array::from_fn(|place| at[0][place] + at[1][place]);
        println!(
            "centre: {map}, all eight: the island in the void and the ring together {:.1}% (those that go out {:.1}%), the street {:.1}% ({:.0} s a game), within 6 m of a ring pad {:.1}% / {:.1}%",
            share(all[0] + all[2], alive[0] + alive[1]),
            share(at[1][0] + at[1][2], alive[1]),
            share(all[3], alive[0] + alive[1]),
            all[3] / count,
            share(games.iter().map(|game| game.by_a_ring_pad[0]).sum(), alive[0]),
            share(games.iter().map(|game| game.by_a_ring_pad[1]).sum(), alive[1]),
        );
        println!(
            "centre: {map}, standing still where a bus sweeps {:.1} s a game (keepers {:.1}, those that go out {:.1})",
            games.iter().map(|game| game.still_on_street[0] + game.still_on_street[1]).sum::<f32>() / count,
            games.iter().map(|game| game.still_on_street[0]).sum::<f32>() / count,
            games.iter().map(|game| game.still_on_street[1]).sum::<f32>() / count,
        );
        if !mars {
            let by: Vec<String> = (0..ABOUTS)
                .map(|which| {
                    format!(
                        "{} {:.0} ({:.0} still)",
                        ABOUT[which],
                        games.iter().map(|game| game.street_about[which]).sum::<f32>() / count,
                        games.iter().map(|game| game.still_about[which]).sum::<f32>() / count
                    )
                })
                .collect();
            println!("centre: {map}, seconds a game where a bus sweeps, by what they were about: {}", by.join(", "));
            println!(
                "centre: {map}, seconds a game moving where a bus sweeps: across the road {:.0}, along it {:.0}",
                games.iter().map(|game| game.across[0]).sum::<f32>() / count,
                games.iter().map(|game| game.across[1]).sum::<f32>() / count,
            );
        }
        let pads: [u32; 5] = std::array::from_fn(|pad| games.iter().map(|game| game.pads[pad]).sum());
        let total: u32 = pads.iter().sum();
        let takers: [[u32; 3]; 2] = std::array::from_fn(|role| std::array::from_fn(|whose| games.iter().map(|game| game.takers[role][whose]).sum()));
        let nobody: u32 = games.iter().map(|game| game.nobody).sum();
        println!(
            "centre: {map}, amethyst off the pads a game {:.1} (by pad {:?}); by keepers off their own pad, another team's, the middle's {:.1}, {:.1}, {:.1}; by those that go out {:.1}, {:.1}, {:.1}; nobody near {:.1}",
            total as f32 / count,
            pads.map(|pad| (pad as f32 / count * 10.0).round() / 10.0),
            takers[0][0] as f32 / count,
            takers[0][1] as f32 / count,
            takers[0][2] as f32 / count,
            takers[1][0] as f32 / count,
            takers[1][1] as f32 / count,
            takers[1][2] as f32 / count,
            nobody as f32 / count,
        );
        let made: u32 = games.iter().map(|game| game.made).sum();
        println!(
            "centre: {map}, of the amethyst its pads made as the game went on, {:.1} a game, taken {:.0}%",
            made as f32 / count,
            share(total as f32, made as f32)
        );
        let firsts: Vec<f32> = games.iter().flat_map(|game| game.first_pad.iter().flatten().copied()).collect();
        let purses: Vec<f32> = games.iter().flat_map(|game| game.first_purse.iter().flatten().copied()).collect();
        let mean = |all: &[f32]| all.iter().sum::<f32>() / all.len().max(1) as f32;
        println!(
            "centre: {map}, a team's first amethyst off a pad at {:.0} s on average ({} of {} teams), into its purses at {:.0} s ({} of {})",
            mean(&firsts),
            firsts.len(),
            games.len() * ARENA_TEAMS,
            mean(&purses),
            purses.len(),
            games.len() * ARENA_TEAMS,
        );
        let mut landed: Vec<f32> = games.iter().flat_map(|game| game.landed.iter().copied()).collect();
        landed.sort_by(f32::total_cmp);
        let raids: u32 = games.iter().map(|game| game.raids).sum();
        let near = if mars { MARS_NEAR } else { ROAD_FROM };
        let inside = landed.iter().filter(|least| **least < near).count();
        let quartile = |at: f32| landed.get(((landed.len() as f32 - 1.0) * at).round().max(0.0) as usize).copied().unwrap_or(f32::NAN);
        println!(
            "centre: {map}, raids a game {:.1}, landed {:.1}; their ways came nearest the middle at {:.1} m (quartiles {:.1}, {:.1}); {:.0}% of them came within {near:.0} m ({}) before they landed",
            raids as f32 / count,
            landed.len() as f32 / count,
            quartile(0.5),
            quartile(0.25),
            quartile(0.75),
            share(inside as f32, landed.len() as f32),
            if mars { "by the middle" } else { "inside the road" },
        );
        println!(
            "centre: {map}, a bus ran one of the players over {:.2} times a game; by what they were about: {}",
            games.iter().map(|game| game.run_over).sum::<u32>() as f32 / count,
            ABOUT
                .iter()
                .enumerate()
                .map(|(which, name)| format!("{name} {:.2}", games.iter().map(|game| game.run_over_about[which]).sum::<u32>() as f32 / count))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let brain = |of: fn(&Told) -> u32| games.iter().map(|game| of(game)).sum::<u32>() as f32 / count;
        println!(
            "centre: {map}, the brain a game: waits by a pad begun {:.1} (its own of the ring {:.1}, another team's {:.1}, the middle's {:.1}); keepers out for amethyst {:.1}; raids by the centre {:.1}, straight {:.1}; places to look about from in the ring or on the island {:.1}, elsewhere {:.1}",
            brain(|counts| counts.waits.iter().sum()),
            brain(|counts| counts.waits[0]),
            brain(|counts| counts.waits[1]),
            brain(|counts| counts.waits[2]),
            brain(|counts| counts.errands),
            brain(|counts| counts.raid_ways[0]),
            brain(|counts| counts.raid_ways[1]),
            brain(|counts| counts.looks[0]),
            brain(|counts| counts.looks[1]),
        );
    }
}

/// A real game of eight of the computer's players on `map`, from `seed`,
/// played on for `secs` a thirtieth of a second at a time, and what was
/// counted of it.
fn played(seed: u64, map: ArenaMap, secs: f32) -> Told {
    // (Seeds far apart: dice seeded 1, 2, 3 throw much alike at first.)
    let mut game = super::bots_alone(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), false, map);
    let mut told = Told::default();
    let mut watch = Watch::new(&game, &mut told);
    while game.playing() && game.elapsed < secs {
        game.step(1.0 / 30.0);
        game.events.clear();
        watch.frame(&game, &mut told, 1.0 / 30.0);
    }
    watch.over(&game, &mut told);
    told
}

#[test]
fn on_the_town_s_map_the_computer_s_players_wait_in_the_ring_take_its_amethyst_and_raid_by_it() {
    // Two whole games' first eight minutes, every seat the computer's: the
    // ring's pads and the island in the void's emptied by more than their
    // own teams, those that go out found in the ring and on the island in
    // the void, and raids sent by the centre and straight.
    for seed in [5, 17] {
        let told = played(seed, ArenaMap::Town, 480.0);
        let pads: u32 = told.pads.iter().sum();
        assert!(pads >= 20, "seed {seed}: {pads} pieces of amethyst taken off the pads, by pad {:?}", told.pads);
        assert!(told.pads[MIDDLE_PAD] > 0, "seed {seed}: none off the island in the void");
        assert!(told.takers[0][1] + told.takers[1][1] > 0, "seed {seed}: none off another team's pad");
        assert!(told.waits.iter().sum::<u32>() > 0, "seed {seed}: nobody waited by a pad");
        let (about, all) = (told.at[1][0] + told.at[1][2], told.alive[1]);
        assert!(about > all * 0.08, "seed {seed}: those that go out stood in the ring or on the island {:.0} s of {all:.0}", about);
        assert!(told.raid_ways[0] > 0 && told.raid_ways[1] > 0 || told.raids < 4, "seed {seed}: by the centre {}, straight {}", told.raid_ways[0], told.raid_ways[1]);
    }
}

#[test]
fn on_mars_no_raid_is_sent_round_and_its_pads_are_waited_by() {
    let told = played(9, ArenaMap::Mars, 360.0);
    assert_eq!(told.raid_ways[0], 0);
    assert!(told.waits.iter().sum::<u32>() > 0);
    assert!(told.pads.iter().sum::<u32>() >= 12, "by pad {:?}", told.pads);
}
