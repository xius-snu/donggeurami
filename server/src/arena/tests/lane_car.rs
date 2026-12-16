//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the RC Bomb: from where one of the computer's players sends its car, where it drives it and what it blows it up at:
//! what came of it in a whole game of the computer's players ([`Told`], for
//! `many_games_of_bots`), and its own whole-flow tests, a computer's seat
//! in a real [`Game`].
//!
//! The game's tally is watched from outside, frame by frame, off what the
//! game itself keeps (the units about and how each ended, who was hit with
//! what, the anchors, the sentries, the holes in the bridges), so that
//! nothing of the car's own rules is touched to count it. The brain's own
//! counts (where a car was sent from, what it was driven at) are
//! `Squad::car_tally`'s, read as the game ends. Every line [`tell`] prints
//! begins `car:`.

use std::collections::HashMap;

use roundtown_net::bridge_wars::black::rc::{RC_RADIUS, RC_SECS};
use roundtown_net::bridge_wars::units::{UnitEnd, UnitKind};
use roundtown_net::nav::Region;

#[allow(unused_imports)]
use super::*;

/// Where a car was sent from, in the order of the brain's own count
/// (`black::car::Counts::sent`) and of the game's eye below.
const SENT_FROM: [&str; 4] = ["home", "behind cover", "elsewhere with nobody near", "in the open"];

/// What a car was driven at, in the order of the brain's own count
/// (`black::car::mark_kind`).
const MARK_KINDS: [&str; 6] = [
    "someone on a bridge",
    "someone on their own island",
    "someone elsewhere",
    "a sentry",
    "an anchor",
    "nothing yet",
];

/// How each car ended, in this order: blown up by its driver's bomb, its
/// clock run out, broken, its driver dead, run over by a bus, off the
/// world.
const ENDS: [&str; 6] = ["by its button", "its clock out", "broken", "its driver dead", "a bus", "off the world"];

/// What one car's blast caught, by the kinds the brief asks after.
#[derive(Clone, Copy, Debug, Default)]
struct Caught {
    /// Players of another team on land, on planks, and of those on land
    /// how many on their own island (defenders).
    land: u32,
    planks: u32,
    defenders: u32,
    /// What it took off an anchor, and how many sentries it reached.
    anchor: f32,
    sentries: u32,
    /// Planks it took.
    holed: u32,
}

impl Caught {
    fn players(&self) -> u32 {
        self.land + self.planks
    }

    fn nothing(&self) -> bool {
        self.players() == 0 && self.anchor < 1.0 && self.sentries == 0
    }
}

/// What came of it in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    /// Whether any of the computer's players came by an RC Bomb (bought,
    /// given or out of a box), and how many.
    came_by: u32,
    /// Cars out.
    cars: u32,
    /// Where their drivers stood as each came out ([`SENT_FROM`]'s order,
    /// as the game sees it: the driver's island, a landing with a rock on
    /// it or the nearest of another team within 45 m with no way to it over
    /// land and planks, nobody within 25 m, anywhere else).
    from: [u32; 4],
    /// How far each drove, in metres, and for how long, in seconds, all
    /// together; how many reached the middle (the ring or the island in
    /// the void on the town's map, the island under the dome on Mars) and
    /// how many another team's island.
    metres: f32,
    secs: f32,
    middle: u32,
    island: u32,
    /// How each ended ([`ENDS`]' order).
    ends: [u32; 6],
    /// Of the cars that blew up: what each blast caught, all together, and
    /// how many caught nothing (no player, no anchor, no sentry); how many
    /// caught someone on planks, an anchor with a sentry, an anchor with a
    /// player, defenders without an anchor.
    blasts: u32,
    caught: Caught,
    for_nothing: u32,
    /// Of those, by how the car ended ([`ENDS`]).
    nothing_by: [u32; 6],
    on_planks: u32,
    anchor_sentry: u32,
    anchor_defenders: u32,
    defenders_alone: u32,
    /// Kills by the blast, and of those it caught how many fell off the
    /// world within 4 s.
    kills: u32,
    fell: u32,
    /// Drivers hit while their car was out, and drivers killed so.
    drivers_hit: u32,
    drivers_killed: u32,
    /// How long the cars stood still, all together, in seconds (moving
    /// slower than [`STILL`]); how many stood [`LONG_STAND`] seconds or
    /// more at a stretch, and of those how many where they stood then: on
    /// their own team's island, on a bridge, anywhere else; and how many
    /// were still standing as their clock blew them up (since 2026-12-16,
    /// Hajun's car that stood on his team's bridge on the volcano until
    /// its clock blew it up).
    still: f32,
    /// Of the time they stood still, how much by what their drivers' minds
    /// had last said of them (the computer's alone): with their driver
    /// lying flat or asleep; told to stand; at the point they were sent to;
    /// sent on and held there, against something.
    still_by: [f32; 4],
    stood_long: u32,
    stood_where: [u32; 3],
    stood_to_the_end: u32,
    /// The brain's own counts, as the game ended
    /// (`Squad::car_tally`): cars sent by where from, what each was driven
    /// at as it set out and as its driver blew it, and the changes of mind.
    brain: Brain,
}

/// The brain's own counts of a game ([`Told::brain`]).
#[derive(Clone, Copy, Debug, Default)]
struct Brain {
    sent: [u32; 4],
    set_out: [u32; 6],
    blew_at: [u32; 6],
    changed: u32,
    stood: [u32; 2],
    drove_on: u32,
    roamed: u32,
    jumped: u32,
    held: u32,
}

/// How slowly a car goes that is counted as standing still, in metres a
/// second (a person's car or a computer's that is driven goes 12).
const STILL: f32 = 0.6;

/// How long a car stands still at a stretch that is counted as a long
/// stand, in seconds.
const LONG_STAND: f32 = 5.0;

/// One car while it is out.
struct Car {
    owner: usize,
    since: f32,
    at: Vec3,
    metres: f32,
    middle: bool,
    island: bool,
    driver_hit: bool,
    /// How long it has stood still at this stretch, and where it began to;
    /// whether it has stood [`LONG_STAND`] at any stretch yet.
    standing: f32,
    stood_at: Vec3,
    stood_long: bool,
}

/// What is kept from frame to frame of one game to tell it.
pub(super) struct Watch {
    held: [u8; ARENA_SEATS],
    cars: HashMap<u32, Car>,
    at: [Vec3; ARENA_SEATS],
    health: [f32; ARENA_SEATS],
    hit_at: [f32; ARENA_SEATS],
    anchors: [f32; ARENA_TEAMS],
    /// Every standing sentry as the frame before: its health and where.
    sentries: HashMap<u32, (f32, Vec3)>,
    /// Who a car's blast caught, and when, for the falls after it.
    blasted: Vec<(usize, f32)>,
}

impl Watch {
    /// As the game begins.
    pub(super) fn new(game: &Game, _told: &mut Told) -> Self {
        Self {
            held: [0; ARENA_SEATS],
            cars: HashMap::new(),
            at: std::array::from_fn(|seat| game.at.get(seat).copied().unwrap_or(Vec3::ZERO)),
            health: [HEALTH; ARENA_SEATS],
            hit_at: [f32::NEG_INFINITY; ARENA_SEATS],
            anchors: game.anchors,
            sentries: HashMap::new(),
            blasted: Vec::new(),
        }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, dt: f32) {
        let now = game.elapsed;
        let nav = &game.nav;
        let mars = game.layout().map == ArenaMap::Mars;
        // Come by.
        for seat in 0..ARENA_SEATS {
            let held = game.outfits.kit(seat).held(Utility::RcBomb);
            if held > self.held[seat] && game.squad.bot(seat).is_some() {
                told.came_by += u32::from(held - self.held[seat]);
            }
            self.held[seat] = held;
        }
        // The cars out, as they come and as they go.
        for unit in game.units.all().iter().filter(|unit| unit.kind == UnitKind::Car) {
            let owner = usize::from(unit.owner);
            let car = self.cars.entry(unit.id).or_insert_with(|| {
                told.cars += 1;
                let here = self.at[owner.min(ARENA_SEATS - 1)].xz();
                let team = arena_team(owner);
                let foes: Vec<Vec2> = (0..ARENA_SEATS)
                    .filter(|&other| arena_team(other) != team && game.alive(other))
                    .map(|other| game.at[other].xz())
                    .filter(|at| at.distance(here) < 45.0)
                    .collect();
                let region = nav.grid().region(here);
                let nearest = foes.iter().copied().min_by(|a, b| a.distance_squared(here).total_cmp(&b.distance_squared(here)));
                let from = if region == Some(Region::Team(team)) {
                    0
                } else if matches!(region, Some(Region::Stone(_))) || nearest.is_some_and(|foe| !nav.connected(foe, here)) {
                    1
                } else if nearest.is_none_or(|foe| foe.distance(here) > 25.0) {
                    2
                } else {
                    3
                };
                told.from[from] += 1;
                Car {
                    owner,
                    since: now,
                    at: unit.at(),
                    metres: 0.0,
                    middle: false,
                    island: false,
                    driver_hit: false,
                    standing: 0.0,
                    stood_at: unit.at(),
                    stood_long: false,
                }
            });
            let moved = unit.at().xz().distance(car.at.xz());
            if moved < 3.0 {
                car.metres += moved;
            }
            // Standing still, and for how long at a stretch.
            if moved < STILL * dt && now > car.since + 0.05 {
                if car.standing == 0.0 {
                    car.stood_at = unit.at();
                }
                car.standing += dt;
                told.still += dt;
                let why = match game.rc_drive_of(car.owner).and_then(|drive| drive.to) {
                    _ if game.flat.get(car.owner).is_some_and(|flat| *flat > 0.0) => 0,
                    None => 1,
                    Some(to) if to.distance(unit.at().xz()) < 0.35 => 2,
                    Some(_) => 3,
                };
                told.still_by[why] += dt;
                if car.standing >= LONG_STAND && !car.stood_long {
                    car.stood_long = true;
                    told.stood_long += 1;
                    let at = car.stood_at.xz();
                    let place = if nav.grid().region(at) == Some(Region::Team(arena_team(car.owner))) {
                        0
                    } else if nav.on_plank(at) {
                        1
                    } else {
                        2
                    };
                    told.stood_where[place] += 1;
                }
            } else {
                car.standing = 0.0;
            }
            car.at = unit.at();
            match nav.grid().region(unit.at().xz()) {
                Some(Region::Core | Region::Step(_)) => car.middle = true,
                Some(Region::Middle) if mars || unit.at().xz().length() < 45.0 => car.middle = true,
                Some(Region::Team(team)) if team != arena_team(car.owner) => car.island = true,
                _ => {}
            }
            if car.owner < ARENA_SEATS && game.health[car.owner] < self.health[car.owner] - 0.5 {
                car.driver_hit = true;
            }
        }
        // Whoever a car's blast hit this frame, by whose car.
        let mut hit: Vec<(usize, usize)> = Vec::new();
        for seat in 0..ARENA_SEATS {
            let Some((by, when, with)) = game.last_hit.get(seat).copied().flatten() else {
                continue;
            };
            if when <= self.hit_at[seat] {
                continue;
            }
            self.hit_at[seat] = when;
            if with == Weapon::RcBomb {
                hit.push((seat, by));
            }
        }
        // The cars that ended this frame.
        for end in game.ended.iter().filter(|end| end.kind == UnitKind::Car) {
            let Some(car) = self.cars.remove(&end.id) else {
                continue;
            };
            told.metres += car.metres;
            told.secs += now - car.since;
            told.middle += u32::from(car.middle);
            told.island += u32::from(car.island);
            let dead = !game.alive(car.owner);
            let why = match end.why {
                UnitEnd::Killed => 2,
                UnitEnd::RunOver => 4,
                UnitEnd::Fell => 5,
                UnitEnd::Ended if dead => 3,
                UnitEnd::Ended if now - car.since >= RC_SECS - 0.05 => 1,
                UnitEnd::Ended => 0,
            };
            told.ends[why] += 1;
            told.stood_to_the_end += u32::from(why == 1 && car.standing >= 1.0);
            told.drivers_hit += u32::from(car.driver_hit);
            told.drivers_killed += u32::from(dead);
            if end.why == UnitEnd::Fell {
                continue;
            }
            told.blasts += 1;
            let mut caught = Caught::default();
            for &(seat, _) in hit.iter().filter(|(_, by)| *by == car.owner) {
                let at = self.at[seat].xz();
                if nav.on_plank(at) || nav.ground(at).is_none() {
                    caught.planks += 1;
                } else {
                    caught.land += 1;
                    caught.defenders += u32::from(nav.grid().region(at) == Some(Region::Team(arena_team(seat))));
                }
                self.blasted.push((seat, now));
            }
            let anchors = game.layout().anchors;
            for team in 0..ARENA_TEAMS {
                let took = self.anchors[team] - game.anchors[team];
                if took >= 50.0 && anchors[team].distance(end.at.xz()) < 5.0 {
                    caught.anchor += took;
                }
            }
            // (A sentry the blast breaks is gone from the list.)
            for (id, (was, at)) in &self.sentries {
                let now_health = game.sentries.placed().iter().find(|sentry| sentry.id == *id && sentry.standing).map_or(0.0, |sentry| sentry.health);
                if now_health < *was - 1.0 && at.xz().distance(end.at.xz()) < RC_RADIUS + 1.5 {
                    caught.sentries += 1;
                }
            }
            for event in &game.events {
                if let Event::Holed(blasted) = event
                    && Vec2::new(blasted.x, blasted.z).distance(end.at.xz()) < 0.5
                {
                    caught.holed += blasted.planks.len() as u32;
                }
            }
            told.for_nothing += u32::from(caught.nothing());
            told.nothing_by[why] += u32::from(caught.nothing());
            told.on_planks += u32::from(caught.planks > 0);
            told.anchor_sentry += u32::from(caught.anchor >= 1.0 && caught.sentries > 0);
            told.anchor_defenders += u32::from(caught.anchor >= 1.0 && caught.players() > 0);
            told.defenders_alone += u32::from(caught.anchor < 1.0 && caught.defenders > 0);
            told.caught.land += caught.land;
            told.caught.planks += caught.planks;
            told.caught.defenders += caught.defenders;
            told.caught.anchor += caught.anchor;
            told.caught.sentries += caught.sentries;
            told.caught.holed += caught.holed;
        }
        // Kills by a car's blast, and falls after it.
        for event in &game.events {
            match event {
                Event::Feed(Feed::Killed { with: Weapon::RcBomb, .. }) => told.kills += 1,
                Event::Feed(Feed::Knocked { seat, .. } | Feed::Fell { seat }) => {
                    let seat = usize::from(*seat);
                    if self.blasted.iter().any(|&(who, when)| who == seat && now - when < 4.0) {
                        told.fell += 1;
                        told.kills += u32::from(matches!(event, Event::Feed(Feed::Knocked { .. })));
                        self.blasted.retain(|&(who, _)| who != seat);
                    }
                }
                _ => {}
            }
        }
        self.blasted.retain(|&(_, when)| now - when < 4.0);
        for seat in 0..ARENA_SEATS {
            self.at[seat] = game.at[seat];
            self.health[seat] = game.health[seat];
        }
        self.anchors = game.anchors;
        self.sentries = game.sentries.placed().iter().filter(|sentry| sentry.standing).map(|sentry| (sentry.id, (sentry.health, sentry.at()))).collect();
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        let brain = game.squad.car_tally();
        told.brain = Brain {
            sent: brain.sent,
            set_out: brain.set_out,
            blew_at: brain.blew_at,
            changed: brain.changed,
            stood: brain.stood,
            drove_on: brain.drove_on,
            roamed: brain.roamed,
            jumped: brain.jumped,
            held: brain.held,
        };
    }
}

/// Says what came of it over `games`.
pub(super) fn tell(games: &[&Told]) {
    let sum = |pick: &dyn Fn(&Told) -> f32| games.iter().map(|game| pick(game)).sum::<f32>();
    let cars = sum(&|game| game.cars as f32);
    let blasts = sum(&|game| game.blasts as f32).max(1.0);
    let came = games.iter().filter(|game| game.came_by > 0).count();
    let used = games.iter().filter(|game| game.came_by > 0 && game.cars > 0).count();
    println!(
        "car: of {} games, an RC Bomb came to one of them in {came}, a car went out in {used} of those ({:.0}%); {:.0} came by, {:.0} cars out",
        games.len(),
        100.0 * used as f32 / came.max(1) as f32,
        sum(&|game| game.came_by as f32),
        cars,
    );
    let share = |count: f32, of: f32| 100.0 * count / of.max(1.0);
    let from: Vec<String> = SENT_FROM
        .iter()
        .enumerate()
        .map(|(place, name)| format!("{name} {:.0} ({:.0}%)", sum(&|game| game.from[place] as f32), share(sum(&|game| game.from[place] as f32), cars)))
        .collect();
    println!("car: sent from (the game's eye): {}", from.join(", "));
    let brain_sent: f32 = sum(&|game| game.brain.sent.iter().sum::<u32>() as f32);
    let from: Vec<String> = SENT_FROM
        .iter()
        .enumerate()
        .map(|(place, name)| format!("{name} {:.0}", sum(&|game| game.brain.sent[place] as f32)))
        .collect();
    println!("car: sent from (the brain's, {brain_sent:.0} asked): {}", from.join(", "));
    let marks = |pick: &dyn Fn(&Told) -> [u32; 6]| -> String {
        MARK_KINDS.iter().enumerate().map(|(place, name)| format!("{name} {:.0}", sum(&|game| pick(game)[place] as f32))).collect::<Vec<_>>().join(", ")
    };
    println!("car: driven at as it set out: {}", marks(&|game| game.brain.set_out));
    println!("car: driven at as its driver blew it: {}", marks(&|game| game.brain.blew_at));
    println!("car: changed what it was driven at {:.0} times", sum(&|game| game.brain.changed as f32));
    println!(
        "car: {:.1} m and {:.1} s a car on average; reached the middle {:.0} ({:.0}%), another team's island {:.0} ({:.0}%), either {:.0}%",
        sum(&|game| game.metres) / cars.max(1.0),
        sum(&|game| game.secs) / cars.max(1.0),
        sum(&|game| game.middle as f32),
        share(sum(&|game| game.middle as f32), cars),
        sum(&|game| game.island as f32),
        share(sum(&|game| game.island as f32), cars),
        share(sum(&|game| game.middle.max(game.island) as f32), cars),
    );
    let ends: Vec<String> = ENDS.iter().enumerate().map(|(place, name)| format!("{name} {:.0}", sum(&|game| game.ends[place] as f32))).collect();
    println!("car: ended {}", ends.join(", "));
    println!(
        "car: {:.0} blasts; caught nothing {:.0} ({:.0}% of the blasts, {:.0}% of the cars); someone on planks {:.0}, an anchor with a sentry {:.0}, an anchor with a player {:.0}, defenders with no anchor {:.0}",
        blasts,
        sum(&|game| game.for_nothing as f32),
        share(sum(&|game| game.for_nothing as f32), blasts),
        share(sum(&|game| game.for_nothing as f32 + game.ends[5] as f32), cars),
        sum(&|game| game.on_planks as f32),
        sum(&|game| game.anchor_sentry as f32),
        sum(&|game| game.anchor_defenders as f32),
        sum(&|game| game.defenders_alone as f32),
    );
    let nothing: Vec<String> = ENDS.iter().enumerate().map(|(place, name)| format!("{name} {:.0}", sum(&|game| game.nothing_by[place] as f32))).collect();
    println!("car: of the blasts that caught nothing, ended {}", nothing.join(", "));
    println!(
        "car: the blasts caught {:.0} players on land ({:.0} of them on their own island) and {:.0} on planks, took {:.0} off anchors, reached {:.0} sentries and took {:.0} planks; killed {:.0}, and {:.0} it caught fell off the world within 4 s",
        sum(&|game| game.caught.land as f32),
        sum(&|game| game.caught.defenders as f32),
        sum(&|game| game.caught.planks as f32),
        sum(&|game| game.caught.anchor),
        sum(&|game| game.caught.sentries as f32),
        sum(&|game| game.caught.holed as f32),
        sum(&|game| game.kills as f32),
        sum(&|game| game.fell as f32),
    );
    println!(
        "car: stood still {:.0} s of {:.0} s out ({:.0}%); told to stand {:.0} s let go of, {:.0} s with nowhere to drive; {:.0} cars stood {LONG_STAND:.0} s or more at a stretch ({:.0}%: on their own island {:.0}, on a bridge {:.0}, elsewhere {:.0}), {:.0} standing still as their clock ran out",
        sum(&|game| game.still),
        sum(&|game| game.secs),
        share(sum(&|game| game.still), sum(&|game| game.secs)),
        sum(&|game| game.brain.stood[0] as f32) / 30.0,
        sum(&|game| game.brain.stood[1] as f32) / 30.0,
        sum(&|game| game.stood_long as f32),
        share(sum(&|game| game.stood_long as f32), cars),
        sum(&|game| game.stood_where[0] as f32),
        sum(&|game| game.stood_where[1] as f32),
        sum(&|game| game.stood_where[2] as f32),
        sum(&|game| game.stood_to_the_end as f32),
    );
    println!(
        "car: of the time they stood still, their driver down {:.0} s, told to stand {:.0} s, at the point they were sent to {:.0} s, held short of it {:.0} s",
        sum(&|game| game.still_by[0]),
        sum(&|game| game.still_by[1]),
        sum(&|game| game.still_by[2]),
        sum(&|game| game.still_by[3]),
    );
    println!(
        "car: pressed at the stick, drove on {:.0} times; sent about {:.0} times; jumped when held {:.0} times, sent elsewhere {:.0} times",
        sum(&|game| game.brain.drove_on as f32),
        sum(&|game| game.brain.roamed as f32),
        sum(&|game| game.brain.jumped as f32),
        sum(&|game| game.brain.held as f32),
    );
    println!(
        "car: drivers hit while their car was out {:.0} ({:.0}% of the cars), killed so {:.0} ({:.0}%)",
        sum(&|game| game.drivers_hit as f32),
        share(sum(&|game| game.drivers_hit as f32), cars),
        sum(&|game| game.drivers_killed as f32),
        share(sum(&|game| game.drivers_killed as f32), cars),
    );
}

// ------------------------------------------------------------ whole flows

/// The seat the computer plays in every game below: team 1's first; its
/// teammate a person in seat 5. Everyone else is a person who stands where
/// the test puts them and does nothing.
const BOT: usize = 1;
const MATE: usize = 5;
const FOE: usize = 0;
const FRAME: f32 = 1.0 / 30.0;

/// A game on `map`, the fight just begun, with the computer in [`BOT`]
/// alone and a person in every other seat, each where they arrive (as
/// `black_bots`' own `alone`).
pub(super) fn alone(seed: u64, map: ArenaMap) -> Game {
    let mut game = Game::new(4, Entity::PLACEHOLDER, seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), map);
    for seat in (0..ARENA_SEATS).filter(|seat| *seat != BOT) {
        game.put(seat, Entity::from_bits(seat as u64 + 1), person(seat as u64 + 1), false);
    }
    fill_with_bots(&mut game);
    for seat in 0..ARENA_SEATS {
        game.stand(seat);
    }
    game.events.clear();
    game.stage = ArenaStage::Playing;
    game.left = PLAY_SECS;
    game
}

/// A bridge of the teammate's laid whole from the land `from` to the land
/// `to`, straight between their middles, as chain `chain`: its rungs.
pub(super) fn bridge(game: &mut Game, chain: u16, from: Region, to: Region) -> Vec<Vec2> {
    let span = game.nav.grid().span(from, to, 0.0).expect("a span");
    let rungs: Vec<Vec2> = (0..=span.planks()).map(|index| span.rung(index)).collect();
    for (index, at) in rungs.iter().enumerate() {
        game.nav.hear(MATE as u8, chain, index as u16, *at);
    }
    rungs
}

/// Someone stood `at` across the ground, on whatever is under it there.
pub(super) fn put_at(game: &mut Game, seat: usize, at: Vec2) {
    let ground = game.nav.ground(at).unwrap_or_else(|| panic!("nothing under {at}"));
    game.at[seat] = Vec3::new(at.x, ground, at.y);
    if seat == BOT {
        game.squad.stand(BOT, game.at[BOT], 0.0, game.elapsed);
    }
}

/// Plays `game` on a frame at a time for `secs` at the most, until `each`
/// says it has seen what it looks for; whoever is not the computer is put
/// back where they stood after anything that moves them.
pub(super) fn play(game: &mut Game, secs: f32, mut each: impl FnMut(&mut Game) -> bool) -> bool {
    let stood = game.at.clone();
    let from = game.elapsed;
    while game.playing() && game.elapsed < from + secs {
        game.step(FRAME);
        game.events.clear();
        for seat in (0..ARENA_SEATS).filter(|seat| *seat != BOT) {
            if game.alive(seat) {
                game.at[seat] = stood[seat];
            }
        }
        if each(game) {
            return true;
        }
    }
    false
}

/// A computer's seat at home with an RC Bomb, its island bridged to the
/// middle and someone of another team out on that bridge: it sends the
/// car from home, drives it out over the bridge and blows it up on them,
/// the planks under them going with it.
#[test]
fn a_bot_sends_its_car_from_home_and_blows_it_up_on_someone_on_its_bridge() {
    let (mut sent, mut on_them) = (0, 0);
    for seed in 1..=10u64 {
        let mut game = alone(seed, ArenaMap::Town);
        let home = game.nav.heart(Region::Team(1));
        let rungs = bridge(&mut game, 0, Region::Team(1), Region::Middle);
        put_at(&mut game, BOT, home);
        put_at(&mut game, FOE, rungs[rungs.len() * 11 / 20]);
        assert!(game.nav.on_plank(game.at[FOE].xz()), "the foe on the bridge");
        game.outfits.kits[BOT] = Kit::default().holding(Utility::RcBomb, 1);
        let mut car = None;
        let mut from = None;
        let planks = game.planks_holed;
        play(&mut game, 25.0, |game| {
            if car.is_none()
                && let Some(id) = game.rc_of(BOT)
            {
                car = Some(id);
                from = game.nav.grid().region(game.at[BOT].xz());
            }
            car.is_some_and(|id| game.units.get(id).is_none())
        });
        if car.is_none() {
            continue;
        }
        sent += 1;
        assert_eq!(from, Some(Region::Team(1)), "seed {seed}: sent from elsewhere");
        let caught = game.last_hit.get(FOE).copied().flatten().is_some_and(|(by, _, with)| by == BOT && with == Weapon::RcBomb);
        println!("seed {seed}: sent, the one on the bridge caught {caught}, {} planks taken", game.planks_holed - planks);
        if caught {
            on_them += 1;
            assert!(game.planks_holed > planks, "seed {seed}: no planks went");
        }
    }
    assert!(sent >= 8, "sent in {sent} of 10");
    assert!(on_them >= 6, "blown up on them in {on_them} of {sent}");
}

/// A computer's seat at home with an RC Bomb, its island bridged to
/// another team's, whose people are away and who have a sentry by their
/// anchor: the car goes over onto their island and blows up by the anchor,
/// taking the RC Bomb's 55 off it and the sentry with it.
#[test]
fn a_bot_drives_its_car_onto_an_island_and_blows_it_up_by_their_anchor_and_sentry() {
    let (mut sent, mut both) = (0, 0);
    for seed in 1..=8u64 {
        let mut game = alone(seed, ArenaMap::Town);
        let layout = game.layout();
        let home = game.nav.heart(Region::Team(1));
        let theirs = game.nav.heart(Region::Team(2));
        bridge(&mut game, 0, Region::Team(1), Region::Middle);
        bridge(&mut game, 1, Region::Team(2), Region::Middle);
        assert!(game.nav.connected(home, theirs), "the bridges across");
        put_at(&mut game, BOT, home);
        // Team 2's people away on team 3's island.
        let far = game.nav.heart(Region::Team(3));
        put_at(&mut game, 2, far);
        put_at(&mut game, 6, far + Vec2::new(1.0, 0.0));
        // Their sentry beside their anchor, toward their island's middle.
        let anchor = layout.anchors[2];
        let by = anchor + (layout.islands[2] - anchor).normalize() * 1.9;
        let foot = Vec3::new(by.x, game.nav.ground(by).expect("ground by the anchor"), by.y);
        let sentry = game.sentries.throw(2, roundtown_net::bridge_wars::Lob { from: foot, to: foot, age: 9.0 });
        game.outfits.kits[BOT] = Kit::default().holding(Utility::RcBomb, 1);
        let mut car = None;
        play(&mut game, 30.0, |game| {
            car = car.or(game.rc_of(BOT));
            car.is_some_and(|id| game.units.get(id).is_none())
        });
        if car.is_none() {
            continue;
        }
        sent += 1;
        let took = ANCHOR_HEALTH - game.anchors[2];
        let hit = game.sentries.placed().iter().find(|placed| placed.id == sentry).is_none_or(|placed| !placed.standing || placed.health < 50.0);
        println!("seed {seed}: the anchor lost {took}, the sentry hit {hit}");
        both += usize::from(took >= 50.0 && hit);
    }
    assert!(sent >= 6, "sent in {sent} of 8");
    assert!(both >= 4, "blown up by the anchor and the sentry in {both} of {sent}");
}

/// **Never** blown up by its driver with its teammate in the blast: with
/// its teammate standing right by the one it would drive at, on the side
/// the car comes from, the car is not blown up on them, whatever the seed.
/// (The checker's, 2026-12-14: with the teammate on the far side, as this
/// stood, the car blew up on the one of another team with the teammate
/// just out of the blast, and the test passed with the never taken out.)
#[test]
fn a_bot_never_blows_its_car_up_on_its_teammate() {
    use roundtown_net::bridge_wars::units::in_reach_of;
    let mut driven = 0;
    for seed in 1..=10u64 {
        let mut game = alone(seed, ArenaMap::Town);
        let home = game.nav.heart(Region::Team(1));
        let rungs = bridge(&mut game, 0, Region::Team(1), Region::Middle);
        put_at(&mut game, BOT, home);
        let there = rungs[rungs.len() * 3 / 5];
        let along = (rungs[rungs.len() - 1] - rungs[0]).normalize();
        put_at(&mut game, FOE, there);
        put_at(&mut game, MATE, there - along * 0.9);
        game.outfits.kits[BOT] = Kit::default().holding(Utility::RcBomb, 1);
        let mut car = None;
        let mut out_at = 0.0;
        play(&mut game, 25.0, |game| {
            if car.is_none() {
                car = game.rc_of(BOT);
                out_at = game.elapsed;
            }
            car.is_some_and(|id| game.ended.iter().any(|end| end.id == id))
        });
        let Some(id) = car else { continue };
        driven += 1;
        // Blown up by its bomb (not its clock, nor its driver's death):
        // never with its teammate in the blast.
        if let Some(end) = game.ended.iter().find(|end| end.id == id)
            && end.why == UnitEnd::Ended
            && game.alive(BOT)
            && game.elapsed - out_at < RC_SECS - 0.1
        {
            assert!(!in_reach_of(end.at, RC_RADIUS, game.at[MATE]), "seed {seed}: blown up at {} with its teammate at {}", end.at, game.at[MATE]);
        }
    }
    assert!(driven >= 6, "a car out in {driven} of 10");
}
