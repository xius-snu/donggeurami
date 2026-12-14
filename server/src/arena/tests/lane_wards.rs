//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the trap and the sentry: where one of the computer's players lays each:
//! what came of it in a whole game of the computer's players ([`Told`], for
//! `many_games_of_bots`), and its own whole-flow tests, a computer's seat
//! in a real [`Game`].

#[allow(unused_imports)]
use super::*;
use roundtown_net::nav::Region;

/// Where a trap or a sentry came down, for its thrower's team: on its own
/// island; on the planks of a bridge by it (within [`HOME_BRIDGE`] of its
/// anchor); in the middle of the map (the town's ring and paving, the
/// island in the void and its steps; Mars's under the dome); on another
/// team's island; anywhere else (a smaller island, a landing, a rock,
/// another bridge).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Place {
    Home,
    HomeBridge,
    Middle,
    Theirs,
    Elsewhere,
}

const PLACES: [Place; 5] = [Place::Home, Place::HomeBridge, Place::Middle, Place::Theirs, Place::Elsewhere];

impl Place {
    fn index(self) -> usize {
        PLACES.iter().position(|&place| place == self).unwrap_or(4)
    }

    fn name(self) -> &'static str {
        match self {
            Place::Home => "its own island",
            Place::HomeBridge => "a bridge by its own island",
            Place::Middle => "the middle",
            Place::Theirs => "another team's island",
            Place::Elsewhere => "elsewhere",
        }
    }
}

/// How far from its team's anchor a plank may be and still be counted the
/// planks of a bridge that comes to its island, in metres: twice an
/// anchor laser's reach (mine, for counting).
const HOME_BRIDGE: f32 = 2.0 * LASER_REACH;

/// How far from an anchor's middle someone held may be and still hit it:
/// a blow's reach, the anchor's width, and how far a person held may stray
/// from where they are held ([`SNARE_SLACK`]).
fn hits_from() -> f32 {
    REACH + roundtown_net::ANCHOR_RADIUS + SNARE_SLACK
}

/// A trap of the computer's as it came down.
#[derive(Clone, Copy, Debug)]
pub(super) struct TrapDown {
    /// Whose, by team.
    team: usize,
    place: Place,
    /// How far from its team's anchor, across the ground.
    far: f32,
    /// Whether one of its team's sentries reached it then, or its anchor's
    /// laser.
    covered: bool,
    /// Whether its team had a bridge onto its island then.
    bridged: bool,
    /// Whether it lay on the way in to its anchor: a bridge by its island,
    /// or on its island by the walk from a bridge's landing to the anchor.
    way_in: bool,
    /// Whether it lay where someone it held could hit its team's anchor.
    by_the_anchor: bool,
    /// How far from its team's anchor the nearest landing of a bridge onto
    /// its island was then.
    landing: Option<f32>,
}

/// A sentry of the computer's as it came down to stand.
#[derive(Clone, Copy, Debug)]
pub(super) struct SentryDown {
    team: usize,
    place: Place,
    far: f32,
}

/// Someone a trap held, from when it shut on them to when it let them go.
#[derive(Clone, Copy, Debug)]
pub(super) struct HeldOne {
    /// The trap's team.
    team: usize,
    place: Place,
    far: f32,
    /// Whether one of the trap's team's sentries, or its anchor's laser,
    /// reached where they were held as it shut.
    covered: bool,
    /// How many times a sentry of the trap's team shot them while held,
    /// and its anchor's laser.
    sentry_shots: u32,
    laser_shots: u32,
    /// Whether they died held.
    died: bool,
    /// Whether they were held within a blow of the trap's team's anchor,
    /// with it standing; and how many times that anchor was struck while
    /// they were there.
    in_reach: bool,
    struck: u32,
}

/// What came of it in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    traps: Vec<TrapDown>,
    sentries: Vec<SentryDown>,
    held: Vec<HeldOne>,
    /// The sentries' shots and kills, by where each stood ([`PLACES`]).
    shots: [u32; 5],
    kills: [u32; 5],
    /// What the brain says of why (`roundtown_net::bots::wards::Counts`):
    /// traps laid by why (the way in, at its anchor, ahead of someone on a
    /// bridge, behind it chased, the mouth of a bridge as before); sentries
    /// set by why (by its anchor, in a fight, on a raid, at home); traps
    /// kept for want of cover, and of those with a sentry to set first;
    /// spots passed over as too near its anchor.
    why_snares: [u32; 5],
    why_sentries: [u32; 4],
    kept: (u32, u32),
    too_near: u32,
}

/// What is kept from frame to frame of one game to tell it.
pub(super) struct Watch {
    traps_seen: Vec<u32>,
    sentries_seen: Vec<(u32, Place)>,
    /// Who is held, by seat: their entry in [`Told::held`].
    holding: [Option<usize>; ARENA_SEATS],
    anchors_were: [f32; ARENA_TEAMS],
    alive_were: [bool; ARENA_SEATS],
}

/// Where `at` is for `team` ([`Place`]), and how far from its anchor.
fn place(game: &Game, team: usize, at: Vec3) -> (Place, f32) {
    let nav = &game.nav;
    let grid = nav.grid();
    let here = at.xz();
    let far = here.distance(game.layout().anchors[team]);
    if nav.on_plank(here) && grid.height(here).is_none_or(|land| at.y > land + 0.1) {
        return (if far <= HOME_BRIDGE { Place::HomeBridge } else { Place::Elsewhere }, far);
    }
    let place = match grid.region(here) {
        Some(Region::Team(island)) if usize::from(island) == team => Place::Home,
        Some(Region::Team(_)) => Place::Theirs,
        Some(Region::Middle | Region::Core | Region::Step(_)) => Place::Middle,
        _ => Place::Elsewhere,
    };
    (place, far)
}

/// Whether one of `team`'s sentries reaches `at`, or its anchor's laser.
fn covered(game: &Game, team: usize, at: Vec3) -> bool {
    let sentry = game
        .sentries
        .placed()
        .iter()
        .any(|sentry| usize::from(sentry.team()) == team && sentry.at().xz().distance(at.xz()) <= SENTRY_REACH && (sentry.at().y - at.y).abs() <= SENTRY_HIGH);
    let anchor = game.layout().anchors[team];
    let floor = game.nav.grid().height(anchor).unwrap_or(at.y);
    let laser = game.outfits.teams[team].laser > 0 && game.anchors[team] > 0.0 && anchor.distance(at.xz()) <= LASER_REACH && (floor - at.y).abs() <= LASER_HIGH;
    sentry || laser
}

/// The shore ends of the planks that come ashore on `team`'s island.
fn landings(game: &Game, team: usize) -> Vec<Vec2> {
    let grid = game.nav.grid();
    let ashore = |at: Vec2| grid.height(at).is_some() && grid.region(at) == Some(Region::Team(team as u8));
    game.nav
        .planks()
        .filter_map(|(a, b)| match (ashore(a), ashore(b)) {
            (true, false) => Some(a),
            (false, true) => Some(b),
            _ => None,
        })
        .collect()
}

/// How far `at` is from the line between `a` and `b`.
fn off_line(at: Vec2, a: Vec2, b: Vec2) -> f32 {
    let along = b - a;
    let share = if along.length_squared() > 1e-6 { ((at - a).dot(along) / along.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    at.distance(a + along * share)
}

impl Watch {
    /// As the game begins.
    pub(super) fn new(game: &Game, _told: &mut Told) -> Self {
        Self {
            traps_seen: Vec::new(),
            sentries_seen: Vec::new(),
            holding: [None; ARENA_SEATS],
            anchors_were: game.anchors,
            alive_were: std::array::from_fn(|seat| game.alive(seat)),
        }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, _dt: f32) {
        // Traps, as each comes down.
        for snare in game.snares.laid().iter().filter(|snare| snare.lying()) {
            if self.traps_seen.contains(&snare.id) {
                continue;
            }
            self.traps_seen.push(snare.id);
            let team = usize::from(snare.team());
            let (place, far) = place(game, team, snare.at());
            let ways = landings(game, team);
            let anchor = game.layout().anchors[team];
            let way_in = place == Place::HomeBridge || (place == Place::Home && ways.iter().any(|&landing| off_line(snare.at().xz(), landing, anchor) < 2.5));
            told.traps.push(TrapDown {
                team,
                landing: ways.iter().map(|landing| landing.distance(anchor)).min_by(f32::total_cmp),
                place,
                far,
                covered: covered(game, team, snare.at()),
                bridged: !ways.is_empty(),
                way_in,
                by_the_anchor: far <= hits_from() + SNARE_REACH + SNARE_FOOT,
            });
        }
        // Sentries, as each stands.
        for sentry in game.sentries.placed().iter().filter(|sentry| sentry.standing) {
            if self.sentries_seen.iter().any(|(id, _)| *id == sentry.id) {
                continue;
            }
            let team = usize::from(sentry.team());
            let (place, far) = place(game, team, sentry.at());
            self.sentries_seen.push((sentry.id, place));
            told.sentries.push(SentryDown { team, place, far });
        }
        // What the sentries shot, by where each stood; and who they killed.
        let mut shot_dead: Vec<(usize, Place)> = Vec::new();
        for event in &game.events {
            if let Event::SentryShot { from, by, seat } = *event {
                let stood = game
                    .sentries
                    .placed()
                    .iter()
                    .filter(|sentry| usize::from(sentry.by) == by)
                    .min_by(|a, b| a.at().xz().distance(from.xz()).total_cmp(&b.at().xz().distance(from.xz())))
                    .and_then(|sentry| self.sentries_seen.iter().find(|(id, _)| *id == sentry.id))
                    .map_or(Place::Elsewhere, |(_, place)| *place);
                told.shots[stood.index()] += 1;
                if seat < ARENA_SEATS && self.alive_were[seat] && !game.alive(seat) && !shot_dead.iter().any(|(dead, _)| *dead == seat) {
                    shot_dead.push((seat, stood));
                }
            }
        }
        for (_, stood) in shot_dead {
            told.kills[stood.index()] += 1;
        }
        // Who a trap holds: from when it shuts, until it lets them go.
        for event in &game.events {
            if let Event::Snapped { by, seat } = *event
                && seat < ARENA_SEATS
                && let Some(hold) = game.snares.hold(seat)
            {
                let team = usize::from(arena_team(by));
                let (place, far) = place(game, team, hold.at);
                told.held.push(HeldOne {
                    team,
                    place,
                    far,
                    covered: covered(game, team, hold.at),
                    sentry_shots: 0,
                    laser_shots: 0,
                    died: false,
                    in_reach: false,
                    struck: 0,
                });
                self.holding[seat] = Some(told.held.len() - 1);
            }
        }
        for seat in 0..ARENA_SEATS {
            let Some(index) = self.holding[seat] else {
                continue;
            };
            let team = told.held[index].team;
            for event in &game.events {
                match *event {
                    Event::SentryShot { by, seat: shot, .. } if shot == seat && usize::from(arena_team(by)) == team => told.held[index].sentry_shots += 1,
                    Event::Zap { team: by, seat: shot } if shot == seat && usize::from(by) == team => told.held[index].laser_shots += 1,
                    _ => {}
                }
            }
            match game.snares.hold(seat) {
                Some(hold) => {
                    let anchor = game.layout().anchors[team];
                    let near = hold.at.xz().distance(anchor) <= hits_from() && game.anchors[team] > 0.0;
                    if near {
                        told.held[index].in_reach = true;
                    }
                    if game.at[seat].xz().distance(anchor) <= hits_from() + 0.5 && game.anchors[team] < self.anchors_were[team] - 1e-3 {
                        told.held[index].struck += 1;
                    }
                }
                None => {
                    told.held[index].died = !game.alive(seat);
                    self.holding[seat] = None;
                }
            }
        }
        self.anchors_were = game.anchors;
        self.alive_were = std::array::from_fn(|seat| game.alive(seat));
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        let counts = game.squad.wards_tally();
        told.why_snares = counts.snares;
        told.why_sentries = counts.sentries;
        told.kept = (counts.kept, counts.kept_for_a_sentry);
        told.too_near = counts.too_near;
    }
}

/// Says what came of it over `games`.
pub(super) fn tell(games: &[&Told]) {
    if games.is_empty() {
        return;
    }
    let count = games.len() as f32;
    let share = |part: usize, whole: usize| if whole == 0 { 0.0 } else { 100.0 * part as f32 / whole as f32 };
    let traps: Vec<&TrapDown> = games.iter().flat_map(|game| game.traps.iter()).collect();
    let by_place = |of: &dyn Fn(Place) -> usize, whole: usize| {
        PLACES.iter().map(|&place| format!("{} {:.0}%", place.name(), share(of(place), whole))).collect::<Vec<_>>().join(", ")
    };
    println!(
        "wards: a game, {:.2} traps came down; where: {}",
        traps.len() as f32 / count,
        by_place(&|place| traps.iter().filter(|trap| trap.place == place).count(), traps.len())
    );
    let bridged: Vec<&&TrapDown> = traps.iter().filter(|trap| trap.bridged).collect();
    let mut fars: Vec<f32> = traps.iter().filter(|trap| matches!(trap.place, Place::Home | Place::HomeBridge)).map(|trap| trap.far).collect();
    fars.sort_by(f32::total_cmp);
    let middling = fars.get(fars.len() / 2).copied().unwrap_or(0.0);
    println!(
        "wards: traps, {:.0}% laid by a team with a bridge onto its island, and of those {:.0}% on the way in to its anchor; {:.0}% of all within reach of its team's sentry or laser; {} of {} where one held could hit its own anchor ({:.0}%); at home or by it, {:.1} m from the anchor at the middling",
        share(bridged.len(), traps.len()),
        share(bridged.iter().filter(|trap| trap.way_in).count(), bridged.len()),
        share(traps.iter().filter(|trap| trap.covered).count(), traps.len()),
        traps.iter().filter(|trap| trap.by_the_anchor).count(),
        traps.len(),
        share(traps.iter().filter(|trap| trap.by_the_anchor).count(), traps.len()),
        middling,
    );
    let held: Vec<&HeldOne> = games.iter().flat_map(|game| game.held.iter()).collect();
    let shot = held.iter().filter(|one| one.sentry_shots + one.laser_shots > 0).count();
    println!(
        "wards: a game, {:.2} held by a trap; {:.0}% shot while held by its team's sentry or laser ({:.2} sentry and {:.2} laser shots each), {:.0}% held where covered; {:.2} died held a game ({:.0}%); held within a blow of the trap's team's anchor {} in all, that anchor struck while they were there {} times in all; where held: {}",
        held.len() as f32 / count,
        share(shot, held.len()),
        held.iter().map(|one| one.sentry_shots).sum::<u32>() as f32 / held.len().max(1) as f32,
        held.iter().map(|one| one.laser_shots).sum::<u32>() as f32 / held.len().max(1) as f32,
        share(held.iter().filter(|one| one.covered).count(), held.len()),
        held.iter().filter(|one| one.died).count() as f32 / count,
        share(held.iter().filter(|one| one.died).count(), held.len()),
        held.iter().filter(|one| one.in_reach).count(),
        held.iter().map(|one| one.struck).sum::<u32>(),
        by_place(&|place| held.iter().filter(|one| one.place == place).count(), held.len()),
    );
    let mut held_far: Vec<f32> = held.iter().map(|one| one.far).collect();
    held_far.sort_by(f32::total_cmp);
    println!("wards: held {:.1} m from the trap's team's anchor at the middling", held_far.get(held_far.len() / 2).copied().unwrap_or(0.0));
    let sentries: Vec<&SentryDown> = games.iter().flat_map(|game| game.sentries.iter()).collect();
    let at_home = sentries.iter().filter(|sentry| sentry.place == Place::Home && (2.0..=14.0).contains(&sentry.far)).count();
    let on_it = sentries.iter().filter(|sentry| sentry.far < 2.0).count();
    println!(
        "wards: a game, {:.2} sentries stood; where: {}; {:.0}% on its own island 2 to 14 m from its anchor, {:.0}% under 2 m from it",
        sentries.len() as f32 / count,
        by_place(&|place| sentries.iter().filter(|sentry| sentry.place == place).count(), sentries.len()),
        share(at_home, sentries.len()),
        share(on_it, sentries.len()),
    );
    let sum5 = |of: &dyn Fn(&Told) -> [u32; 5]| -> [f32; 5] { std::array::from_fn(|which| games.iter().map(|game| of(game)[which]).sum::<u32>() as f32 / count) };
    let snares = sum5(&|game| game.why_snares);
    let sentries = sum5(&|game| [game.why_sentries[0], game.why_sentries[1], game.why_sentries[2], game.why_sentries[3], 0]);
    println!(
        "wards: the brain, a game: traps laid on the way in {:.2}, at its anchor {:.2}, ahead of someone on a bridge {:.2}, behind it chased {:.2}, at a bridge's mouth as before {:.2}; sentries set by its anchor {:.2}, in a fight {:.2}, on a raid {:.2}, at home {:.2}; traps kept for want of cover {:.2} ({:.2} with a sentry to set first); spots passed over as too near the anchor {:.2}",
        snares[0],
        snares[1],
        snares[2],
        snares[3],
        snares[4],
        sentries[0],
        sentries[1],
        sentries[2],
        sentries[3],
        games.iter().map(|game| game.kept.0).sum::<u32>() as f32 / count,
        games.iter().map(|game| game.kept.1).sum::<u32>() as f32 / count,
        games.iter().map(|game| game.too_near).sum::<u32>() as f32 / count,
    );
    // By team, for seeing whether any island does better by it than the
    // rest: what each team laid and set, and what came of it.
    let held_all: Vec<&HeldOne> = games.iter().flat_map(|game| game.held.iter()).collect();
    let sentries_all: Vec<&SentryDown> = games.iter().flat_map(|game| game.sentries.iter()).collect();
    let teams: Vec<String> = (0..ARENA_TEAMS)
        .map(|team| {
            let traps: Vec<&&TrapDown> = traps.iter().filter(|trap| trap.team == team).collect();
            let held: Vec<&&HeldOne> = held_all.iter().filter(|one| one.team == team).collect();
            let sentries: Vec<&&SentryDown> = sentries_all.iter().filter(|sentry| sentry.team == team).collect();
            let mut landings: Vec<f32> = traps.iter().filter_map(|trap| trap.landing).collect();
            landings.sort_by(f32::total_cmp);
            format!(
                "{team}: traps {:.2} ({:.0}% covered, {:.0}% way in), held {:.2} ({:.0}% shot, {:.2} died), sentries {:.2} ({:.0}% at home), landing {:.1} m from the anchor",
                traps.len() as f32 / count,
                share(traps.iter().filter(|trap| trap.covered).count(), traps.len()),
                share(traps.iter().filter(|trap| trap.way_in).count(), traps.len()),
                held.len() as f32 / count,
                share(held.iter().filter(|one| one.sentry_shots + one.laser_shots > 0).count(), held.len()),
                held.iter().filter(|one| one.died).count() as f32 / count,
                sentries.len() as f32 / count,
                share(sentries.iter().filter(|sentry| sentry.place == Place::Home && (2.0..=14.0).contains(&sentry.far)).count(), sentries.len()),
                landings.get(landings.len() / 2).copied().unwrap_or(0.0),
            )
        })
        .collect();
    println!("wards: by team, a game: {}", teams.join("; "));
    let shots: [u32; 5] = std::array::from_fn(|place| games.iter().map(|game| game.shots[place]).sum());
    let kills: [u32; 5] = std::array::from_fn(|place| games.iter().map(|game| game.kills[place]).sum());
    println!(
        "wards: a game, the sentries shot {:.1} times and killed {:.2}; by where they stood, shots {} and kills {}",
        shots.iter().sum::<u32>() as f32 / count,
        kills.iter().sum::<u32>() as f32 / count,
        PLACES.iter().map(|place| format!("{} {:.1}", place.name(), shots[place.index()] as f32 / count)).collect::<Vec<_>>().join(", "),
        PLACES.iter().map(|place| format!("{} {:.2}", place.name(), kills[place.index()] as f32 / count)).collect::<Vec<_>>().join(", "),
    );
}

/// The seat the computer plays in the whole-flow test: team 1's first,
/// with a person in every other seat, who does nothing but what the test
/// has them do; and the person of team 0 the test brings over.
const BOT: usize = 1;
const RAIDER: usize = 0;
const FRAME: f32 = 1.0 / 30.0;

/// A game on `map`, the fight just begun, with the computer in [`BOT`]
/// alone, holding a trap and a sentry, and a person in every other seat,
/// each where they arrive; a bridge laid from the middle of the map onto
/// [`BOT`]'s island (by its teammate, seat 5), as people would; and where
/// each person stands, by seat. As `black_bots::alone` has one.
fn warded(seed: u64, map: ArenaMap) -> (Game, Vec<Vec3>, Vec<Vec2>) {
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
    let span = game.nav.grid().span(Region::Middle, Region::Team(1), 0.0).expect("a way from the middle to team 1's island");
    let rungs: Vec<Vec2> = (0..=span.planks()).map(|index| span.rung(index)).collect();
    for (index, &at) in rungs.iter().enumerate() {
        game.nav.hear(5, 0, index as u16, at);
    }
    game.outfits.kits[BOT] = Kit::default().holding(Utility::Snare, 1).holding(Utility::Sentry, 1);
    let stands = game.at.clone();
    (game, stands, rungs)
}

#[test]
fn a_raider_coming_over_a_bridge_at_a_base_the_computer_has_warded_is_held_short_of_its_anchor_and_shot_there() {
    // Hajun, 2026-12-14: "so its like enemy can get trapped, and the
    // sentry and anchor laser can tick the enemy away while theyre trapped
    // too so it can be a defeensive strategy". The computer's player of
    // team 1, by its anchor with a trap and a sentry and nobody about, sets
    // them; then someone of team 0 walks in over the bridge from the middle
    // to its anchor. Wherever they are held, it is out of a blow's reach of
    // the anchor, always; and most times they are held, and shot there.
    let (mut runs, mut warded_runs, mut held, mut shot) = (0, 0, 0, 0);
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        for seed in 1..=10u64 {
            runs += 1;
            let (mut game, stands, rungs) = warded(seed, map);
            let anchor = game.layout().anchors[1];
            let out = (game.layout().islands[1] - anchor).normalize();
            let home = anchor + out * 2.0;
            let feet = Vec3::new(home.x, game.nav.ground(home).expect("ground by the anchor"), home.y);
            game.at[BOT] = feet;
            game.squad.stand(BOT, feet, 0.0, game.elapsed);
            // The raider waits at the far end of the bridge, on the middle.
            let start = rungs[0];
            game.at[RAIDER] = Vec3::new(start.x, game.nav.ground(start).expect("the middle"), start.y);
            let mut set = (false, false);
            let from = game.elapsed;
            while game.elapsed < from + 40.0 && !(set.0 && set.1) {
                game.step(FRAME);
                for event in std::mem::take(&mut game.events) {
                    if let Event::Land(seat) = event
                        && seat != BOT
                    {
                        game.at[seat] = stands[seat];
                    }
                }
                game.at[RAIDER] = Vec3::new(start.x, game.nav.ground(start).expect("the middle"), start.y);
                set.0 |= game.snares.laid().iter().any(|snare| snare.by as usize == BOT && snare.armed());
                set.1 |= game.sentries.placed().iter().any(|sentry| sentry.by as usize == BOT && sentry.standing);
            }
            if !set.0 {
                eprintln!("{map:?}, seed {seed}: no trap laid ({set:?})");
                continue;
            }
            warded_runs += 1;
            let trap = game.snares.laid().iter().find(|snare| snare.by as usize == BOT).expect("its trap").at();
            // In: along the rungs to the shore, then straight at the anchor,
            // at a walk; held, they stay where they are held.
            let mut way: Vec<Vec2> = rungs.clone();
            way.push(anchor + (way[way.len() - 1] - anchor).normalize() * 1.5);
            let (mut at, mut next) = (start, 1);
            let (mut was_held, mut shots, mut held_at) = (false, 0, None);
            let until = game.elapsed + 60.0;
            while game.elapsed < until && game.alive(RAIDER) {
                match game.snares.hold(RAIDER) {
                    Some(hold) => {
                        was_held = true;
                        held_at.get_or_insert(hold.at);
                        at = hold.at.xz();
                    }
                    None if was_held => break,
                    None => {
                        if next < way.len() {
                            let to = way[next];
                            let step = 7.0 * FRAME;
                            if at.distance(to) <= step {
                                at = to;
                                next += 1;
                            } else {
                                at += (to - at).normalize() * step;
                            }
                        }
                    }
                }
                game.at[RAIDER] = Vec3::new(at.x, game.nav.ground(at).unwrap_or(game.at[RAIDER].y), at.y);
                game.step(FRAME);
                for event in std::mem::take(&mut game.events) {
                    match event {
                        Event::SentryShot { by, seat, .. } if seat == RAIDER && arena_team(by) == 1 && game.snares.hold(RAIDER).is_some() => shots += 1,
                        Event::Zap { team: 1, seat } if seat == RAIDER && game.snares.hold(RAIDER).is_some() => shots += 1,
                        Event::Land(seat) if seat != BOT && seat != RAIDER => game.at[seat] = stands[seat],
                        _ => {}
                    }
                }
            }
            if let Some(held_at) = held_at {
                held += 1;
                let far = held_at.xz().distance(anchor);
                assert!(far > hits_from(), "{map:?}, seed {seed}: held {far:.2} m from the anchor it came for, within a blow of it");
                if shots > 0 {
                    shot += 1;
                }
            }
            eprintln!(
                "{map:?}, seed {seed}: trap at {:.1} m from the anchor, sentry {}; held {:?} ({:.1} m out), shot {shots} times held",
                trap.xz().distance(anchor),
                set.1,
                held_at.map(|at| at.xz()),
                held_at.map_or(0.0, |at| at.xz().distance(anchor))
            );
        }
    }
    eprintln!("of {runs}: warded {warded_runs}, the raider held {held}, and shot while held {shot}");
    assert!(warded_runs * 10 >= runs * 7, "warded {warded_runs} of {runs}");
    assert!(held * 10 >= warded_runs * 6, "held {held} of {warded_runs}");
    assert!(shot * 10 >= held * 6, "shot in {shot} of {held} held");
}
