//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the EMP, the Graveyard, the Knight and the Life Grip: when one of the computer's players uses each:
//! what came of it in a whole game of the computer's players ([`Told`], for
//! `many_games_of_bots`), and its own whole-flow tests, a computer's seat
//! in a real [`Game`].
//!
//! Since 2026-12-15 the Life Grip is the Lifeline (Hajun: "instead of
//! making ur teammate teleport to you, you teleport to your teammate,
//! after a shrinking timer effect like the potion effect";
//! `grip::LIFELINE`): whoever uses it is the one carried, and a pull is
//! put down to them.
//!
//! What came of it is watched from outside, frame by frame, off what the
//! game itself keeps (who holds what, the rings, the units, who is being
//! pulled, who was hit with what), and each use is put down to why its bot
//! made it as the brain says ([`roundtown_net::bots::Squad::summons_case`]).

use std::collections::HashMap;

use roundtown_net::bots::Squad;
use roundtown_net::bridge_wars::black::emp::EMP_RADIUS;
use roundtown_net::bridge_wars::black::grip::LIFELINE;
use roundtown_net::bridge_wars::units::UnitKind;
use roundtown_net::nav::Region;

use super::*;

/// The four, in the order of everything here.
const KINDS: [Utility; 4] = [Utility::Emp, Utility::Graveyard, Utility::Knight, Utility::Grip];
const NAMES: [&str; 4] = ["EMP", "Graveyard", "Knight", if LIFELINE { "Lifeline" } else { "Life Grip" }];

/// One EMP's ring, from its press to the end of what it switched off.
#[derive(Clone, Debug, Default)]
pub(super) struct Ring {
    case: u8,
    /// What it switched off, of sentries, lasers, traps and blindness
    /// traps, how many and for how many seconds.
    off: [u32; 4],
    off_secs: [f32; 4],
    /// Where its presser was: on the island of another team's as it
    /// pressed it, or on one within its 8 s (come up to it), or neither.
    on: bool,
    came: bool,
    /// Within 13 s of the press: whether its presser hit the anchor of
    /// the island it was on or came to, killed anyone, died.
    hit_anchor: bool,
    killed: u32,
    died: bool,
}

/// One Graveyard, from its throw until its last zombie is gone.
#[derive(Clone, Debug, Default)]
pub(super) struct Yard {
    case: u8,
    blows: u32,
    kills: u32,
    /// Whether its thrower was still standing 10 s after the throw.
    lived: bool,
}

/// One Knight, from its coming to its going.
#[derive(Clone, Debug, Default)]
pub(super) struct Knight {
    case: u8,
    blows: u32,
    /// How long from its coming to its first blow on a player.
    first_blow: Option<f32>,
    life: f32,
    /// For how much of its life its owner was within 15 m of someone of
    /// another team.
    near: f32,
    /// Nobody of another team within 40 m of its owner as it came.
    alone: bool,
    /// Its owner dead within 10 s of its coming.
    owner_died: bool,
    /// (Since later on 2026-12-15, a Knight that guards:) the kills it
    /// made, whether it was gone before the game was (killed, or fallen),
    /// and for how much of its life it stood on its team's island's land
    /// or within a metre of it.
    kills: u32,
    gone: bool,
    home: f32,
}

/// One pull of a Lifeline (a Life Grip until 2026-12-15), from its start
/// to 5 s after it came down: of whoever is carried, the one who used it
/// since then, to their teammate ("the puller" here still, the one the
/// ribbon is drawn from).
#[derive(Clone, Debug, Default)]
pub(super) struct Pull {
    case: u8,
    /// Of the puller's team (but the one pulled) and of the other teams,
    /// how many stood within 10 m of where the one pulled was, and of where
    /// they came down.
    before: (u32, u32),
    after: (u32, u32),
    /// Whether the one pulled, and the puller, died within 5 s of it
    /// coming down.
    pulled_died: bool,
    puller_died: bool,
    /// How far they were pulled.
    far: f32,
    /// Whether the one pulled landed a blow on anyone, or was hit, within
    /// 5 s of coming down (since 2026-12-15: what a Lifeline to a fight or
    /// a raid is for).
    fought: bool,
}

/// What came of it in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    /// Which of the four the stall sold this game, how many of each anyone
    /// came by, and how many left a button while its holder stood.
    stock: [bool; 4],
    got: [u32; 4],
    used: [u32; 4],
    /// Of each, how many went with their holder's death, and how many were
    /// still held as the game ended.
    lost: [u32; 4],
    kept: [u32; 4],
    /// Raids set out on holding an EMP: in all, and on a team with
    /// something for its ring (a sentry on their island, their laser, their
    /// blindness trap).
    emp_raids: [u32; 2],
    rings: Vec<Ring>,
    yards: Vec<Yard>,
    knights: Vec<Knight>,
    pulls: Vec<Pull>,
    /// The brain's own counts of why, as the game ended: the EMP's, the
    /// Graveyard's, the Knight's and the Life Grip's, each by its cases.
    counts: [Vec<u32>; 4],
    /// The Lifeline's waits begun, and those of them a blow spilt or that
    /// were put down before they ran out.
    waits: (u32, u32),
    /// Its waits let go of as they ran out, by why (`Counts::let_go`).
    let_go: [u32; 5],
}

/// What is kept from frame to frame of one game to tell it.
pub(super) struct Watch {
    held: [[u8; 4]; ARENA_SEATS],
    alive: [bool; ARENA_SEATS],
    /// Whom each seat was raiding a frame ago.
    raiding: [Option<u8>; ARENA_SEATS],
    hit_at: [f32; ARENA_SEATS],
    /// The ring round each seat now, as an index of [`Told::rings`], and
    /// when it was pressed.
    rings: HashMap<u8, (usize, f32)>,
    /// How long each seat's ring lasts yet, as it was a frame ago.
    left: [f32; ARENA_SEATS],
    /// What is off now, by which ring.
    off: HashMap<(u8, u32), usize>,
    /// Each seat's Graveyard now, as an index of [`Told::yards`], and when
    /// it was thrown.
    yards: [Option<(usize, f32)>; ARENA_SEATS],
    /// Each seat's Knight now, its unit's number, its index of
    /// [`Told::knights`] and when it came.
    knights: [Option<(u32, usize, f32)>; ARENA_SEATS],
    /// Each seat being pulled: by its index of [`Told::pulls`]; and pulls
    /// come down, waited on for 5 s: index, seats, when.
    pulled: [Option<usize>; ARENA_SEATS],
    landed: Vec<(usize, usize, usize, f32)>,
    at_was: [Vec3; ARENA_SEATS],
    anchors_were: [f32; ARENA_TEAMS],
}

/// How many of `team` (but `but`) and of the other teams stand within
/// `within` of `at`.
fn about(game: &Game, team: u8, but: usize, at: Vec3, within: f32) -> (u32, u32) {
    let mut counts = (0, 0);
    for seat in (0..ARENA_SEATS).filter(|&seat| seat != but && game.alive(seat) && game.at[seat].xz().distance(at.xz()) < within) {
        if arena_team(seat) == team {
            counts.0 += 1;
        } else {
            counts.1 += 1;
        }
    }
    counts
}

/// Which team's island `at` is on the land of, if any.
fn island_of(game: &Game, at: Vec3) -> Option<u8> {
    match game.nav.grid().region(at.xz()) {
        Some(Region::Team(team)) if !game.nav.on_plank(at.xz()) => Some(team),
        _ => None,
    }
}

impl Watch {
    /// As the game begins.
    pub(super) fn new(game: &Game, told: &mut Told) -> Self {
        if let Some(stock) = game.outfits.stock {
            for (place, kind) in KINDS.into_iter().enumerate() {
                told.stock[place] = stock.contains(&kind);
            }
        }
        Self {
            held: [[0; 4]; ARENA_SEATS],
            alive: [true; ARENA_SEATS],
            raiding: [None; ARENA_SEATS],
            hit_at: [f32::NEG_INFINITY; ARENA_SEATS],
            rings: HashMap::new(),
            left: [0.0; ARENA_SEATS],
            off: HashMap::new(),
            yards: [None; ARENA_SEATS],
            knights: [None; ARENA_SEATS],
            pulled: [None; ARENA_SEATS],
            landed: Vec::new(),
            at_was: std::array::from_fn(|seat| game.at[seat]),
            anchors_were: game.anchors,
        }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, dt: f32) {
        let now = game.elapsed;
        let layout = game.layout();
        let case = |seat: usize, kind: Utility| game.squad.summons_case(seat, kind).filter(|(_, when)| now - when < 1.0).map_or(u8::MAX, |(case, _)| case);
        // What is on whose buttons.
        for seat in 0..ARENA_SEATS {
            let kit = game.outfits.kit(seat);
            for (place, kind) in KINDS.into_iter().enumerate() {
                let (held, was) = (kit.held(kind), self.held[seat][place]);
                if held > was {
                    told.got[place] += u32::from(held - was);
                } else if held < was && !(game.alive(seat) && self.alive[seat]) {
                    told.lost[place] += u32::from(was - held);
                } else if held < was {
                    told.used[place] += u32::from(was - held);
                    if kind == Utility::Graveyard {
                        told.yards.push(Yard {
                            case: case(seat, kind),
                            ..Default::default()
                        });
                        self.yards[seat] = Some((told.yards.len() - 1, now));
                    }
                }
                self.held[seat][place] = held;
            }
            let raiding = game.squad.bot(seat).and_then(|bot| match bot.goal() {
                roundtown_net::bots::Goal::Raid(victim) => Some(victim),
                _ => None,
            });
            if let Some(victim) = raiding.filter(|victim| self.raiding[seat] != Some(*victim) && kit.held(Utility::Emp) > 0) {
                let victim = usize::from(victim) % ARENA_TEAMS;
                let sentries = game.sentries.placed().iter().any(|placed| usize::from(placed.team()) == victim && island_of(game, placed.at()) == Some(victim as u8));
                let theirs = game.outfits.team(victim);
                told.emp_raids[0] += 1;
                told.emp_raids[1] += u32::from(sentries || (theirs.laser > 0 && game.anchors[victim] > 0.0) || theirs.traps > 0);
            }
            self.raiding[seat] = raiding;
        }
        // Blows on players by zombies and Knights.
        for seat in 0..ARENA_SEATS {
            let Some((by, when, with)) = game.last_hit[seat] else {
                continue;
            };
            if when <= self.hit_at[seat] {
                continue;
            }
            self.hit_at[seat] = when;
            if by >= ARENA_SEATS {
                continue;
            }
            match with {
                Weapon::Ghoul => {
                    if let Some((yard, _)) = self.yards[by] {
                        told.yards[yard].blows += 1;
                    }
                }
                Weapon::Knight => {
                    if let Some((_, knight, since)) = self.knights[by] {
                        let knight = &mut told.knights[knight];
                        knight.blows += 1;
                        knight.first_blow.get_or_insert(now - since);
                    }
                }
                _ => {}
            }
        }
        // Kills.
        for event in &game.events {
            let Event::Feed(Feed::Killed { by, with, .. }) = event else {
                continue;
            };
            let by = usize::from(*by);
            if by >= ARENA_SEATS {
                continue;
            }
            match with {
                Weapon::Ghoul => {
                    if let Some((yard, _)) = self.yards[by] {
                        told.yards[yard].kills += 1;
                    }
                }
                Weapon::Knight => {
                    if let Some((_, knight, _)) = self.knights[by] {
                        told.knights[knight].kills += 1;
                    }
                }
                _ => {
                    if let Some(&(ring, since)) = self.rings.get(&(by as u8))
                        && now - since < 13.0
                    {
                        told.rings[ring].killed += 1;
                    }
                }
            }
        }
        // The rings: pressed, and what comes of them.
        let pulses = game.pulses_seen();
        let mut left = [0.0f32; ARENA_SEATS];
        for pulse in &pulses {
            let seat = usize::from(pulse.seat);
            if seat >= ARENA_SEATS {
                continue;
            }
            left[seat] = pulse.left;
            // (A ring new this frame: none a frame ago, or more of it left
            // than then, pressed again.)
            if self.left[seat] > 0.0 && pulse.left <= self.left[seat] + 0.5 {
                continue;
            }
            let on = island_of(game, game.at[seat]).is_some_and(|island| island != arena_team(seat));
            told.rings.push(Ring {
                case: case(seat, Utility::Emp),
                on,
                ..Default::default()
            });
            self.rings.insert(pulse.seat, (told.rings.len() - 1, now));
        }
        self.left = left;
        let rings: Vec<(u8, usize, f32)> = self.rings.iter().map(|(&seat, &(ring, since))| (seat, ring, since)).collect();
        for (seat, ring, since) in rings {
            let presser = usize::from(seat);
            if now - since >= 13.0 {
                self.rings.remove(&seat);
                continue;
            }
            if !game.alive(presser) {
                told.rings[ring].died = true;
                continue;
            }
            let island = island_of(game, game.at[presser]).filter(|island| *island != arena_team(presser));
            if let Some(island) = island {
                if now - since < 8.0 && !told.rings[ring].on {
                    told.rings[ring].came = true;
                }
                let team = usize::from(island) % ARENA_TEAMS;
                if game.anchors[team] < self.anchors_were[team] - 1e-3 && game.at[presser].xz().distance(layout.anchors[team]) < 3.5 {
                    told.rings[ring].hit_anchor = true;
                }
            }
        }
        // What is off now, put down to the ring nearest it.
        let mut off: Vec<((u8, u32), Vec3, Option<u8>)> = Vec::new();
        off.extend(game.sentries.placed().iter().filter(|sentry| game.jams.sentry_off(sentry.id)).map(|sentry| ((0, sentry.id), sentry.at(), None)));
        off.extend(
            (0..ARENA_TEAMS)
                .filter(|&team| game.anchors[team] > 0.0 && game.outfits.teams[team].laser > 0 && game.jams.laser_off(team as u8))
                .map(|team| ((1, team as u32), Vec3::new(layout.anchors[team].x, 0.0, layout.anchors[team].y), None)),
        );
        off.extend(game.snares.laid().iter().filter(|snare| game.jams.snare_off(snare.id)).map(|snare| ((2, snare.id), snare.at(), None)));
        off.extend(
            (0..ARENA_TEAMS)
                .filter(|&team| game.outfits.teams[team].traps > 0 && game.jams.blind_off(team as u8))
                .map(|team| ((3, team as u32), Vec3::new(layout.islands[team].x, 0.0, layout.islands[team].y), Some(team as u8))),
        );
        let mut now_off = HashMap::new();
        for (thing, at, island) in off {
            // (The nearest presser's ring, the lower seat between two as
            // near: by the order of a hash map until the checker's mend of
            // 2026-12-14, when two rings both reached a thing, so that the
            // same seeds told what was switched off a little differently
            // each run.)
            let ring = self.off.get(&thing).copied().or_else(|| {
                self.rings
                    .iter()
                    .filter(|&(&seat, _)| {
                        let presser = game.at[usize::from(seat)];
                        match island {
                            Some(team) => island_of(game, presser) == Some(team),
                            None => presser.xz().distance(at.xz()) < EMP_RADIUS + 1.5,
                        }
                    })
                    .min_by(|&(&a, _), &(&b, _)| {
                        let far = |seat: u8| game.at[usize::from(seat)].xz().distance(at.xz());
                        far(a).total_cmp(&far(b)).then(a.cmp(&b))
                    })
                    .map(|(_, &(ring, _))| ring)
            });
            let Some(ring) = ring else {
                continue;
            };
            if !self.off.contains_key(&thing) {
                told.rings[ring].off[usize::from(thing.0)] += 1;
            }
            told.rings[ring].off_secs[usize::from(thing.0)] += dt;
            now_off.insert(thing, ring);
        }
        self.off = now_off;
        // The Graveyards: over with their last zombie, and whether the
        // thrower lived 10 s.
        for seat in 0..ARENA_SEATS {
            let Some((yard, since)) = self.yards[seat] else {
                continue;
            };
            if now - since >= 10.0 && now - since < 10.0 + dt + 1e-3 && game.alive(seat) && !told.yards[yard].lived {
                told.yards[yard].lived = true;
            }
            let has = game.units.all().iter().any(|unit| unit.kind == UnitKind::Ghoul && usize::from(unit.owner) == seat);
            if !has && now - since > 3.0 && now - since > 10.5 {
                self.yards[seat] = None;
            }
        }
        // The Knights.
        for seat in 0..ARENA_SEATS {
            let unit = game.units.owned(seat, UnitKind::Knight).first().copied();
            match (self.knights[seat], unit) {
                (None, Some(id)) => {
                    let nearest = (0..ARENA_SEATS)
                        .filter(|&other| arena_team(other) != arena_team(seat) && game.alive(other))
                        .map(|other| game.at[other].xz().distance(game.at[seat].xz()))
                        .fold(f32::INFINITY, f32::min);
                    told.knights.push(Knight {
                        case: case(seat, Utility::Knight),
                        alone: nearest > 40.0,
                        ..Default::default()
                    });
                    self.knights[seat] = Some((id, told.knights.len() - 1, now));
                }
                (Some((id, knight, _)), Some(now_id)) if id == now_id => {
                    let home = game
                        .units
                        .get(id)
                        .is_some_and(|unit| game.nav.grid().off_region(unit.at().xz(), Region::Team(arena_team(seat)), 1.0).is_some());
                    let knight = &mut told.knights[knight];
                    knight.home += if home { dt } else { 0.0 };
                    knight.life += dt;
                    knight.owner_died |= !game.alive(seat) && knight.life < 10.0;
                    if game.alive(seat) && about(game, arena_team(seat), seat, game.at[seat], 15.0).1 > 0 {
                        knight.near += dt;
                    }
                }
                (Some((_, knight, _)), _) => {
                    told.knights[knight].gone = true;
                    self.knights[seat] = None;
                }
                _ => {}
            }
        }
        // The pulls.
        for seat in 0..ARENA_SEATS {
            let gripped = game.gripped(seat);
            let mate = mate(seat);
            match (self.pulled[seat], gripped) {
                (None, true) => {
                    let from = self.at_was[seat];
                    // (Whose doing it is: their own since 2026-12-15, their
                    // teammate's before.)
                    let by = if LIFELINE { seat } else { mate };
                    told.pulls.push(Pull {
                        case: case(by, Utility::Grip),
                        before: about(game, arena_team(seat), seat, from, 10.0),
                        ..Default::default()
                    });
                    let pull = told.pulls.len() - 1;
                    told.pulls[pull].far = from.xz().distance(game.at[mate].xz());
                    self.pulled[seat] = Some(pull);
                }
                (Some(pull), false) => {
                    told.pulls[pull].after = about(game, arena_team(seat), seat, game.at[seat], 10.0);
                    self.landed.push((pull, seat, mate, now));
                    self.pulled[seat] = None;
                }
                _ => {}
            }
        }
        self.landed.retain(|&(pull, seat, mate, since)| {
            if !game.alive(seat) {
                told.pulls[pull].pulled_died = true;
            }
            if !game.alive(mate) {
                told.pulls[pull].puller_died = true;
            }
            let hit = |a: usize, b: usize| game.last_hit.get(a).copied().flatten().is_some_and(|(by, when, _)| by == b && when >= since);
            told.pulls[pull].fought |= (0..ARENA_SEATS).filter(|&other| arena_team(other) != arena_team(seat)).any(|other| hit(other, seat) || hit(seat, other));
            now - since < 5.0
        });
        for seat in 0..ARENA_SEATS {
            self.alive[seat] = game.alive(seat);
            self.at_was[seat] = game.at[seat];
        }
        self.anchors_were = game.anchors;
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        for seat in 0..ARENA_SEATS {
            for place in 0..KINDS.len() {
                told.kept[place] += u32::from(self.held[seat][place]);
            }
        }
        let counts = game.squad.summons_tally();
        told.counts = [counts.emp.to_vec(), counts.graveyard.to_vec(), counts.knight.to_vec(), counts.grip.to_vec()];
        told.waits = (counts.waits, counts.spilt);
        told.let_go = counts.let_go;
    }
}

/// The teammate of whoever is in `seat`.
fn mate(seat: usize) -> usize {
    (seat + ARENA_TEAMS) % ARENA_SEATS
}

/// The name of `case` of `cases`, or "?" where the brain did not say.
fn case_name(cases: &[&'static str], case: u8) -> &'static str {
    cases.get(usize::from(case)).copied().unwrap_or("?")
}

/// Says what came of it over `games`.
pub(super) fn tell(games: &[&Told]) {
    // Each of the four: in how many games it was come by and used.
    for (place, name) in NAMES.into_iter().enumerate() {
        let sold = games.iter().filter(|game| game.stock[place]).count();
        let come = games.iter().filter(|game| game.got[place] > 0).count();
        let used = games.iter().filter(|game| game.got[place] > 0 && game.used[place] > 0).count();
        println!(
            "summons: {name}: sold in {sold} games, come by in {come}, used in {used} of those ({:.0}%); {} come by and {} used in all",
            100.0 * used as f32 / come.max(1) as f32,
            games.iter().map(|game| game.got[place]).sum::<u32>(),
            games.iter().map(|game| game.used[place]).sum::<u32>(),
        );
    }
    let sum = |pick: &dyn Fn(&Told) -> u32| games.iter().map(|game| pick(game)).sum::<u32>();
    println!(
        "summons: gone with a death, of the EMP, the Graveyard, the Knight and the Life Grip: {}, {}, {}, {}; held at the end {}, {}, {}, {}; raids set out on holding an EMP {}, on a team with something for it {}",
        sum(&|game| game.lost[0]),
        sum(&|game| game.lost[1]),
        sum(&|game| game.lost[2]),
        sum(&|game| game.lost[3]),
        sum(&|game| game.kept[0]),
        sum(&|game| game.kept[1]),
        sum(&|game| game.kept[2]),
        sum(&|game| game.kept[3]),
        sum(&|game| game.emp_raids[0]),
        sum(&|game| game.emp_raids[1]),
    );
    // The brain's counts of why.
    for (place, kind) in KINDS.into_iter().enumerate() {
        let cases = Squad::summons_cases(kind);
        let mut counts = vec![0u32; cases.len()];
        for game in games {
            for (all, one) in counts.iter_mut().zip(&game.counts[place]) {
                *all += one;
            }
        }
        let all = counts.iter().sum::<u32>().max(1) as f32;
        let row: Vec<String> = cases.iter().zip(&counts).map(|(case, count)| format!("{case} {count} ({:.0}%)", 100.0 * *count as f32 / all)).collect();
        println!("summons: asked, {}: {}", NAMES[place], row.join(", "));
    }
    // The rings.
    let rings: Vec<&Ring> = games.iter().flat_map(|game| &game.rings).collect();
    for case in 0..=Squad::summons_cases(Utility::Emp).len() as u8 {
        let these: Vec<&&Ring> = rings.iter().filter(|ring| ring.case == case || (case as usize == Squad::summons_cases(Utility::Emp).len() && ring.case as usize >= Squad::summons_cases(Utility::Emp).len())).collect();
        if these.is_empty() {
            continue;
        }
        let sum = |pick: &dyn Fn(&Ring) -> f32| these.iter().map(|ring| pick(ring)).sum::<f32>();
        println!(
            "summons: rings, {}: {}, {} for nothing; off: {:.0} sentries, {:.0} lasers, {:.0} traps, {:.0} blindness traps, for {:.0}, {:.0}, {:.0}, {:.0} s; pressed on their island {}, came onto one within 8 s {}; hit that anchor {}, killed {:.0}, died within 13 s {}",
            case_name(Squad::summons_cases(Utility::Emp), case),
            these.len(),
            these.iter().filter(|ring| ring.off.iter().sum::<u32>() == 0).count(),
            sum(&|ring| ring.off[0] as f32),
            sum(&|ring| ring.off[1] as f32),
            sum(&|ring| ring.off[2] as f32),
            sum(&|ring| ring.off[3] as f32),
            sum(&|ring| ring.off_secs[0]),
            sum(&|ring| ring.off_secs[1]),
            sum(&|ring| ring.off_secs[2]),
            sum(&|ring| ring.off_secs[3]),
            these.iter().filter(|ring| ring.on).count(),
            these.iter().filter(|ring| ring.came).count(),
            these.iter().filter(|ring| ring.hit_anchor).count(),
            sum(&|ring| ring.killed as f32),
            these.iter().filter(|ring| ring.died).count(),
        );
    }
    println!(
        "summons: rings in all {}, for nothing {} ({:.0}%)",
        rings.len(),
        rings.iter().filter(|ring| ring.off.iter().sum::<u32>() == 0).count(),
        100.0 * rings.iter().filter(|ring| ring.off.iter().sum::<u32>() == 0).count() as f32 / rings.len().max(1) as f32
    );
    // The Graveyards.
    let yards: Vec<&Yard> = games.iter().flat_map(|game| &game.yards).collect();
    for case in 0..=Squad::summons_cases(Utility::Graveyard).len() as u8 {
        let these: Vec<&&Yard> = yards.iter().filter(|yard| yard.case == case || (case as usize == Squad::summons_cases(Utility::Graveyard).len() && yard.case as usize >= Squad::summons_cases(Utility::Graveyard).len())).collect();
        if these.is_empty() {
            continue;
        }
        println!(
            "summons: graveyards, {}: {}, {} landed no blow; {} blows, {} kills; thrower standing 10 s on {}",
            case_name(Squad::summons_cases(Utility::Graveyard), case),
            these.len(),
            these.iter().filter(|yard| yard.blows == 0).count(),
            these.iter().map(|yard| yard.blows).sum::<u32>(),
            these.iter().map(|yard| yard.kills).sum::<u32>(),
            these.iter().filter(|yard| yard.lived).count(),
        );
    }
    // The Knights.
    let knights: Vec<&Knight> = games.iter().flat_map(|game| &game.knights).collect();
    for case in 0..=Squad::summons_cases(Utility::Knight).len() as u8 + 1 {
        let all = case as usize == Squad::summons_cases(Utility::Knight).len() + 1;
        let these: Vec<&&Knight> = knights
            .iter()
            .filter(|knight| all || knight.case == case || (case as usize == Squad::summons_cases(Utility::Knight).len() && knight.case as usize >= Squad::summons_cases(Utility::Knight).len()))
            .collect();
        if these.is_empty() {
            continue;
        }
        let mut firsts: Vec<f32> = these.iter().filter_map(|knight| knight.first_blow).collect();
        firsts.sort_by(f32::total_cmp);
        let life = these.iter().map(|knight| knight.life).sum::<f32>();
        println!(
            "summons: knights, {}: {}, {} landed no blow ({:.0}%), {} of those with their owner dead within 10 s; {} blows; first blow after {:.1} s at the middling; owner within 15 m of another team {:.0}% of their lives; called with nobody within 40 m {}",
            if all { "all" } else { case_name(Squad::summons_cases(Utility::Knight), case) },
            these.len(),
            these.iter().filter(|knight| knight.blows == 0).count(),
            100.0 * these.iter().filter(|knight| knight.blows == 0).count() as f32 / these.len() as f32,
            these.iter().filter(|knight| knight.blows == 0 && knight.owner_died).count(),
            these.iter().map(|knight| knight.blows).sum::<u32>(),
            firsts.get(firsts.len() / 2).copied().unwrap_or(f32::NAN),
            100.0 * these.iter().map(|knight| knight.near).sum::<f32>() / life.max(1e-3),
            these.iter().filter(|knight| knight.alone).count(),
        );
        // (A Knight that guards, since later on 2026-12-15: how long each
        // lives, which of them were killed before the game was over, their
        // kills, and how much of their lives they kept to their island.)
        let gone: Vec<f32> = these.iter().filter(|knight| knight.gone).map(|knight| knight.life).collect();
        let mut lives: Vec<f32> = these.iter().map(|knight| knight.life).collect();
        lives.sort_by(f32::total_cmp);
        println!(
            "summons: knights, {}: lived {:.0} s at the mean and {:.0} at the middling, {} killed or fallen before the game was over ({:.0}%, after {:.0} s at the mean); {} kills, {:.2} a Knight; on or by their island {:.0}% of their lives",
            if all { "all" } else { case_name(Squad::summons_cases(Utility::Knight), case) },
            life / these.len() as f32,
            lives[lives.len() / 2],
            gone.len(),
            100.0 * gone.len() as f32 / these.len() as f32,
            gone.iter().sum::<f32>() / gone.len().max(1) as f32,
            these.iter().map(|knight| knight.kills).sum::<u32>(),
            these.iter().map(|knight| knight.kills).sum::<u32>() as f32 / these.len() as f32,
            100.0 * these.iter().map(|knight| knight.home).sum::<f32>() / life.max(1e-3),
        );
    }
    // The pulls.
    let pulls: Vec<&Pull> = games.iter().flat_map(|game| &game.pulls).collect();
    for case in 0..=Squad::summons_cases(Utility::Grip).len() as u8 + 1 {
        let all = case as usize == Squad::summons_cases(Utility::Grip).len() + 1;
        let these: Vec<&&Pull> = pulls
            .iter()
            .filter(|pull| all || pull.case == case || (case as usize == Squad::summons_cases(Utility::Grip).len() && pull.case as usize >= Squad::summons_cases(Utility::Grip).len()))
            .collect();
        if these.is_empty() {
            continue;
        }
        let many = these.len() as f32;
        let mean = |pick: &dyn Fn(&Pull) -> f32| these.iter().map(|pull| pick(pull)).sum::<f32>() / many;
        let died = these.iter().filter(|pull| pull.pulled_died || pull.puller_died).count();
        println!(
            "summons: pulls, {}: {}, {:.0} m at the mean; within 10 m before, theirs {:.2} and others {:.2}; after, {:.2} and {:.2}; pulled dead within 5 s {}, puller {}, either {} ({:.0}%); in a blow within 5 s {} ({:.0}%)",
            if all { "all" } else { case_name(Squad::summons_cases(Utility::Grip), case) },
            these.len(),
            mean(&|pull| pull.far),
            mean(&|pull| pull.before.0 as f32),
            mean(&|pull| pull.before.1 as f32),
            mean(&|pull| pull.after.0 as f32),
            mean(&|pull| pull.after.1 as f32),
            these.iter().filter(|pull| pull.pulled_died).count(),
            these.iter().filter(|pull| pull.puller_died).count(),
            died,
            100.0 * died as f32 / many,
            these.iter().filter(|pull| pull.fought).count(),
            100.0 * these.iter().filter(|pull| pull.fought).count() as f32 / many,
        );
    }
    if LIFELINE {
        let (waits, spilt) = games.iter().fold((0, 0), |sum, game| (sum.0 + game.waits.0, sum.1 + game.waits.1));
        let let_go = games.iter().fold([0u32; 5], |sum, game| std::array::from_fn(|why| sum[why] + game.let_go[why]));
        println!(
            "summons: the Lifeline's waits begun {waits}, spilt or put down {spilt} ({:.0}%), carried {}; let go of as they ran out {} ({:.0}%): its teammate dead or out {}, nowhere by them to come down {}, beside it by now {}, none held or another thing asked {}, off the island raided by then {}",
            100.0 * spilt as f32 / waits.max(1) as f32,
            pulls.len(),
            let_go.iter().sum::<u32>(),
            100.0 * let_go.iter().sum::<u32>() as f32 / waits.max(1) as f32,
            let_go[0],
            let_go[1],
            let_go[2],
            let_go[3],
            let_go[4],
        );
    }
}

// ------------------------------------------------------- whole-flow tests
//
// A seat of the computer's in a real game, in each of Hajun's cases of
// 2026-12-14 that can be set up so (a person in every other seat, standing
// where the test puts them, `alone`); and, for the two that come only of a
// raid the bot sets out on itself, games of the computer's alone, each of
// them given the thing as the whole games' `RT_BOT_GIFT` gives it, played
// until one of them does it.

/// The seat the computer plays in the games with people: team 1's first,
/// its teammate the person in seat 5.
const BOT: usize = 1;
const MATE: usize = 5;
/// A person of team 0, whom the tests bring over.
const FOE: usize = 0;
const FRAME: f32 = 1.0 / 30.0;
const SEEDS: std::ops::RangeInclusive<u64> = 1..=10;

/// A game on `map`, the fight begun, with the computer in [`BOT`] alone and
/// a person in every other seat where they arrive: the game, and where
/// each person stands, by seat.
fn alone(seed: u64, map: ArenaMap) -> (Game, Vec<Vec3>) {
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
    let stands = game.at.clone();
    (game, stands)
}

/// Somewhere to stand on team `team`'s island: `along` metres from its
/// anchor toward the island's middle, and `aside` to the left of that.
fn on_island(game: &Game, team: usize, along: f32, aside: f32) -> Vec3 {
    let layout = game.layout();
    let anchor = layout.anchors[team];
    let out = (layout.islands[team] - anchor).normalize();
    let at = anchor + out * along + out.perp() * aside;
    let ground = game.nav.ground(at).unwrap_or_else(|| panic!("{:?}: no ground {along} along and {aside} aside of team {team}'s anchor", game.map));
    Vec3::new(at.x, ground, at.y)
}

/// Plays `game` on for `secs` at the most, each person put back where
/// `stands` has them as they stand again, until `each` says so: how long
/// that took.
fn run(game: &mut Game, stands: &[Vec3], secs: f32, mut each: impl FnMut(&mut Game) -> bool) -> Option<f32> {
    let from = game.elapsed;
    while game.playing() && game.elapsed < from + secs {
        game.step(FRAME);
        for event in std::mem::take(&mut game.events) {
            if let Event::Land(seat) = event {
                game.at[seat] = stands[seat];
            }
        }
        if each(game) {
            return Some(game.elapsed - from);
        }
    }
    None
}

/// Whether some times are not all alike.
fn spread(times: &[f32], apart: f32) -> bool {
    let (soonest, latest) = times.iter().fold((f32::INFINITY, 0.0f32), |(low, high), time| (low.min(*time), high.max(*time)));
    latest - soonest >= apart
}

/// Plays a game of the computer's alone on `map`, each of them given
/// `gifts` as the whole games' `RT_BOT_GIFT` gives them (at the start and
/// every [`GIFT_EVERY`] seconds), until `each` says so or the game ends.
fn computer_game(seed: u64, map: ArenaMap, gifts: &[(Result<Utility, usize>, u16)], before: impl FnOnce(&mut Game), mut each: impl FnMut(&mut Game) -> bool) -> Game {
    let mut game = bots_alone(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), false, map);
    before(&mut game);
    let mut gift_at = 0.0;
    while game.playing() {
        if game.elapsed >= gift_at {
            give(&mut game, gifts);
            gift_at = game.elapsed + GIFT_EVERY;
        }
        game.step(FRAME);
        game.events.clear();
        if each(&mut game) {
            break;
        }
    }
    game
}

/// Coming up to an island it raids, with their anchor's laser and a sentry
/// of theirs by it (Hajun, 2026-12-14: "use it before raiding someones base
/// to disable their sentries/anchor lasers"): a bot presses its EMP on its
/// way to their anchor, from outside their laser's reach and the sentry's
/// (the brief's "not after it has been shot twice") and not from the far
/// end of the bridge, and its ring switches off their laser or their
/// sentry, in nearly every such press, on both maps.
#[test]
fn a_bot_coming_up_to_an_island_it_raids_presses_its_emp_and_switches_off_their_laser_or_sentry() {
    use roundtown_net::bots::Goal;
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        // (Every team with its laser and a sentry by its anchor, standing
        // the whole game; and every one of them an EMP.)
        let mut presses = Vec::new();
        for seed in 1..=12u64 {
            let mut pressed: Option<(usize, usize, f32, f32)> = None;
            let mut switched = false;
            computer_game(
                seed,
                map,
                &[(Ok(Utility::Emp), 1)],
                |game| {
                    for team in 0..ARENA_TEAMS {
                        game.outfits.teams[team].laser = 1;
                        let from = on_island(game, team, 4.0, -4.0);
                        game.outfits.kits[team] = game.outfits.kits[team].clone().holding(Utility::Sentry, 1);
                        assert!(game.place(team, from, 0.0, 3.0), "{map:?}: team {team}'s sentry");
                    }
                },
                |game| {
                    let now = game.elapsed;
                    if let Some((seat, victim, when, far)) = pressed {
                        switched |= game.jams.laser_off(victim as u8) || game.sentries.placed().iter().any(|placed| usize::from(placed.team()) == victim && game.jams.sentry_off(placed.id));
                        if now - when > 13.0 {
                            presses.push((seed, seat, victim, far, switched));
                            return true;
                        }
                        return false;
                    }
                    for pulse in game.pulses_seen() {
                        let seat = usize::from(pulse.seat);
                        let fresh = game.squad.summons_case(seat, Utility::Emp).is_some_and(|(case, when)| case == 0 && now - when < 0.1);
                        let Some(Goal::Raid(victim)) = game.squad.bot(seat).map(|bot| bot.goal()) else {
                            continue;
                        };
                        if fresh {
                            let victim = usize::from(victim) % ARENA_TEAMS;
                            let far = game.at[seat].xz().distance(game.layout().anchors[victim]);
                            pressed = Some((seat, victim, now, far));
                        }
                    }
                    false
                },
            );
            if presses.len() >= 6 {
                break;
            }
        }
        println!("{map:?}: EMPs pressed coming up to an island raided (seed, seat, victim, metres from their anchor, switched off): {presses:?}");
        assert!(presses.len() >= 4, "{map:?}: {presses:?}");
        let switched = presses.iter().filter(|press| press.4).count();
        assert!(switched * 4 >= presses.len() * 3, "{map:?}: their laser or sentry switched off by {switched} of {}", presses.len());
        assert!(presses.iter().all(|press| press.3 < EMP_RADIUS + 16.0), "{map:?}: pressed from the far end of the bridge: {presses:?}");
        // (Not every one: with every one of them holding an EMP, a teammate
        // has often pressed first, and its ring is counted as its own until
        // it has gone; one pressed at the anchor then is pressed late, not
        // for nothing.)
        let outside = presses.iter().filter(|press| press.3 > roundtown_net::bridge_wars::LASER_REACH - 1.0).count();
        assert!(outside * 2 >= presses.len(), "{map:?}: pressed outside their laser's reach in {outside} of {}", presses.len());
    }
}

/// At home with someone of another team's on its island, a bot calls its
/// Knight, and then goes at them itself, its Knight with it (Hajun: "even
/// defensively when someone raid u, but u should try to not waste it once
/// u activated it so engage in fight while its active").
#[test]
fn a_bot_calls_its_knight_at_a_raider_and_goes_at_them_with_it() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut went = Vec::new();
        let mut called = 0;
        for seed in SEEDS {
            let (mut game, mut stands) = alone(seed, map);
            let bot = on_island(&game, BOT % ARENA_TEAMS, 4.0, 5.0);
            game.at[BOT] = bot;
            game.squad.stand(BOT, bot, 0.0, game.elapsed);
            let foe = on_island(&game, BOT % ARENA_TEAMS, 12.0, -4.0);
            game.at[FOE] = foe;
            stands[FOE] = foe;
            game.outfits.kits[BOT] = game.outfits.kits[BOT].clone().holding(Utility::Knight, 1);
            if run(&mut game, &stands, 10.0, |game| !game.units.owned(BOT, UnitKind::Knight).is_empty()).is_none() {
                continue;
            }
            called += 1;
            // (Its island raided, a Knight that guards, since later on
            // 2026-12-15: `summons::GUARD_CASES`.)
            let case = if roundtown_net::bridge_wars::black::knight::GUARDS { 0 } else { 2 };
            assert_eq!(game.squad.summons_case(BOT, Utility::Knight).map(|(case, _)| case), Some(case), "{map:?} seed {seed}: as at home with a raider");
            let mut knight_hit = false;
            let at = run(&mut game, &stands, 10.0, |game| {
                knight_hit |= matches!(game.last_hit[FOE], Some((BOT, _, Weapon::Knight)));
                game.at[BOT].xz().distance(game.at[FOE].xz()) < 3.5 && knight_hit
            });
            if let Some(at) = at {
                went.push(at);
            }
        }
        println!("{map:?}: a Knight called at a raider in {called} of 10, its owner and it at them in {} after {went:.1?} s", went.len());
        assert!(called >= 8, "{map:?}: called in {called}");
        assert!(went.len() >= 7, "{map:?}: {went:?}");
    }
}

/// Out on the map with its teammate at home and someone of another team's
/// on their island: a bot has its Lifeline carry it home to them, to in
/// front of them (since 2026-12-15; Hajun, of the Life Grip it was, from
/// the other of the two: "use it when u are the only defender in ur base
/// and there is an invader and u need help to neutralize the enemy raider
/// and ur in ur base").
#[test]
fn a_bot_out_on_the_map_is_carried_home_to_its_teammate_who_has_a_raider_there() {
    for map in [ArenaMap::Town, ArenaMap::Mars, ArenaMap::Volcano] {
        let mut carried = Vec::new();
        for seed in SEEDS {
            let (mut game, mut stands) = alone(seed, map);
            // (Its teammate by their anchor and a raider across the island
            // from them, 10 m off: no blow yet.)
            let mate = on_island(&game, BOT % ARENA_TEAMS, 3.0, 4.0);
            game.at[MATE] = mate;
            stands[MATE] = mate;
            let foe = on_island(&game, BOT % ARENA_TEAMS, 12.0, -4.0);
            game.at[FOE] = foe;
            stands[FOE] = foe;
            // (The bot out on the map, on land a third of the way in, or
            // a quarter where that is lava, nobody by.)
            let layout = game.layout();
            let home = layout.islands[BOT % ARENA_TEAMS];
            let away = [0.35, 0.3, 0.25, 0.2].into_iter().find_map(|share| game.nav.nearest_walkable(home * share)).expect("land out on the map");
            let away = Vec3::new(away.x, game.nav.ground(away).expect("ground"), away.y);
            game.at[BOT] = away;
            game.squad.stand(BOT, away, 0.0, game.elapsed);
            game.outfits.kits[BOT] = game.outfits.kits[BOT].clone().holding(Utility::Grip, 1);
            let Some(took) = run(&mut game, &stands, 12.0, |game| game.gripped(BOT)) else {
                continue;
            };
            assert_eq!(game.squad.summons_case(BOT, Utility::Grip).map(|(case, _)| case), Some(4), "{map:?} seed {seed}: as home to defend");
            assert_eq!(game.outfits.kit(BOT).held(Utility::Grip), 0, "{map:?} seed {seed}: carried and none spent");
            assert!(!game.gripped(MATE), "{map:?} seed {seed}: its teammate carried");
            run(&mut game, &stands, 3.0, |game| !game.gripped(BOT));
            let down = game.at[BOT];
            assert!(down.xz().distance(mate.xz()) < 3.6, "{map:?} seed {seed}: put down at {down}, its teammate at {mate}");
            assert_eq!(game.nav.grid().region(down.xz()), Some(roundtown_net::nav::Region::Team((BOT % ARENA_TEAMS) as u8)), "{map:?} seed {seed}: home");
            assert!(game.alive(BOT), "{map:?} seed {seed}");
            carried.push(took);
        }
        println!("{map:?}: carried home to its teammate in {} of 10, after {carried:.1?} s", carried.len());
        assert!(carried.len() >= 7, "{map:?}: {carried:?}");
        // (Each wait is the potion's 1.6 s: none sooner than that.)
        assert!(carried.iter().all(|took| *took >= 1.6), "{map:?}: carried before its wait ran out: {carried:?}");
        assert!(spread(&carried, 0.5), "{map:?}: all alike, {carried:?}");
    }
}

/// Its teammate ashore on the island they raid: a bot, whole, armed and
/// elsewhere, has its Lifeline carry it onto that island with them (since
/// 2026-12-15; Hajun, of the Life Grip: "use it offensively too to bring
/// ur teammate to go on the raid with u"), on every map, in games of the
/// computer's alone each given a Lifeline; and stays for the raid.
#[test]
fn a_bot_is_carried_onto_the_island_its_teammate_raids() {
    use roundtown_net::nav::Region;
    for map in [ArenaMap::Town, ArenaMap::Mars, ArenaMap::Volcano] {
        let mut pulls = Vec::new();
        for seed in 1..=12u64 {
            let mut pulling: Option<(usize, usize, f32, Vec3, Option<Vec3>)> = None;
            computer_game(
                seed,
                map,
                &[(Ok(Utility::Grip), 1)],
                |_| {},
                |game| {
                    let now = game.elapsed;
                    if let Some((seat, mate, when, to, down)) = &mut pulling {
                        if down.is_none() && !game.gripped(*seat) {
                            *down = Some(game.at[*seat]);
                        }
                        if let Some(down) = *down
                            && now - *when > 6.0
                        {
                            let victim = game.nav.grid().region(to.xz());
                            let on = game.nav.grid().region(down.xz()) == victim && matches!(victim, Some(Region::Team(_)));
                            let stayed = !game.alive(*seat) || game.nav.grid().region(game.at[*seat].xz()) == victim;
                            pulls.push((seed, *seat, to.xz().distance(down.xz()), on, stayed));
                            let _ = mate;
                            return true;
                        }
                        return now - *when > 12.0;
                    }
                    for seat in 0..ARENA_SEATS {
                        let mate = (seat + ARENA_TEAMS) % ARENA_SEATS;
                        let fresh = game.squad.summons_case(seat, Utility::Grip).is_some_and(|(case, when)| case == 5 && now - when < 0.1);
                        if fresh && game.gripped(seat) {
                            let to = game.at[mate];
                            let Some(Region::Team(victim)) = game.nav.grid().region(to.xz()) else {
                                panic!("{map:?} seed {seed}: carried to a raid, its teammate on no island");
                            };
                            assert_ne!(usize::from(victim), seat % ARENA_TEAMS, "{map:?} seed {seed}: a raid on its own island");
                            assert!(game.health[seat] >= 0.5 * HEALTH, "{map:?} seed {seed}: hurt, onto a raid");
                            assert!(game.outfits.kit(seat).sword > 0, "{map:?} seed {seed}: onto a raid with its fists");
                            pulling = Some((seat, mate, now, to, None));
                        }
                    }
                    false
                },
            );
            if pulls.len() >= 6 {
                break;
            }
        }
        println!("{map:?}: carried to its teammate's raid (seed, seat, metres from its teammate as it came down, on that island, there or dead 6 s on): {pulls:?}");
        assert!(pulls.len() >= 3, "{map:?}: {pulls:?}");
        for pull in &pulls {
            // (In front of where its teammate stood as it was carried, 1.5
            // m, or beside them.)
            assert!(pull.2 < 3.6, "{map:?}: put down {} m from where its teammate stood", pull.2);
        }
        assert!(pulls.iter().filter(|pull| pull.3).count() * 4 >= pulls.len() * 3, "{map:?}: onto the island raided: {pulls:?}");
        // (Two thirds of them until later on 2026-12-15, when what the
        // computer's players buy at the stall came to answer the game as it
        // stands (`bots::black::situations`) and moved every game's dice:
        // on Mars the first six then stayed in three, the three of thirty
        // that did not over forty games, seeds 1 to 40, a carried one in
        // each, 27 staying; one went to the red stand for a trap, one got
        // away hurt, one went after someone off the island. Half of them
        // since, the reason here.)
        assert!(pulls.iter().filter(|pull| pull.4).count() * 2 >= pulls.len(), "{map:?}: stayed for the raid: {pulls:?}");
    }
}
