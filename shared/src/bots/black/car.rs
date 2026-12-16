//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the RC Bomb: from where one of the computer's players sends its car, where it drives it and what it blows it up at
//! (`docs/black-market/1214-car.md`). Whatever this part adds
//! to the brain is here: its numbers, its helpers, and what a bot keeps in
//! mind for it ([`State`]).
//!
//! Hajun, 2026-12-14: "for rc bomb: use it when in a safe place like behind
//! the rock in the mars map or in their home base and ride the car towards
//! the center and chase anyone u see, or if not go around with the car
//! looking for a bridge that connects to someones island, and explode it
//! at their anchor + sentries together or anchor + enemy defenders or just
//! enemy defenders, especially explode at someone who is on a bridge."
//!
//! So, by leanings and throws, never a rule:
//!
//! * **from a safe place** ([`Squad::car_offers`], [`Squad::send_car`]):
//!   one that holds a car goes first to its own island, or on Mars behind
//!   the rock of a landing ([`shelters`]), whichever is the nearer by its
//!   own reckoning, unless that is further than it has the patience for;
//!   there, or anywhere it finds itself at home or behind cover, it sends
//!   the car soon. Somewhere merely quiet it sends one now and then, and in
//!   the open only as a slip. The safer the place, the longer it dares stand
//!   at the stick ([`Run::dares`]);
//! * **driven toward the middle, at anyone it sees**
//!   ([`Squad::drive_car`]): out over its team's way to the middle of the
//!   map; whoever of another team the car or its driver sees is chased, by
//!   what a blast there would be worth ([`blast_worth`]) and how soon the
//!   car would be there, someone on a bridge before anyone else;
//! * **with nobody to chase, onto someone's island** over a way that
//!   joins it, to their anchor;
//! * **blown up** where what its blast would take is as much as it waits
//!   for: a share of the best it sees, thrown for each car ([`Run::greed`]),
//!   and something better than a lone anchor while its clock is young
//!   ([`Run::hope`]); with its clock all but out, its health going, or
//!   getting nowhere, anything. **Never with its own team in the blast**
//!   (itself too).

#[allow(unused_imports)]
use super::super::*;
#[allow(unused_imports)]
use super::*;
use crate::bridge_wars::units::in_reach_of;

/// Whether one of the computer's players that holds an RC Bomb goes
/// somewhere safe to send it from, home or behind a rock, and sends it
/// from there sooner than from anywhere else (Hajun, 2026-12-14: "use it
/// when in a safe place like behind the rock in the mars map or in their
/// home base"): on. Off, it goes nowhere for it, and sends it from
/// wherever it is quiet enough, as it did before.
pub(super) const FROM_SAFETY: bool = true;

/// Whether its car is driven as Hajun said on 2026-12-14 ([`Squad::drive_car`]:
/// toward the middle, at anyone it sees, onto someone's island with nobody
/// to chase, blown up by what the blast would take): on. Off, it is driven
/// as it was before (`Squad::drive`, at whatever it was sent at).
pub(super) const DRIVES_TO_THE_MIDDLE: bool = true;

/// Whether, on Mars, the far side of the rock on a landing is one of the
/// places a bot goes to send its car from (Hajun, 2026-12-14: "behind the
/// rock in the mars map"): on. Off, only its own island (a landing with a
/// rock still counts as safe where it finds itself on one). In games with
/// a car on every button, Mars's bots got nowhere and were held fast more
/// than before (`docs/black-market/1214-car.md`): the first thing to turn
/// off if that is seen in real games.
pub(super) const BEHIND_THE_ROCK: bool = true;

/// **Never left standing** (since 2026-12-16; Hajun, having played with
/// the computer's player of his team on the volcano: "he used an rc car,
/// but his rc car just stood still on our own bridge without moving until
/// it exploded. it should always be moving around trying to find a person
/// or road not just stay still like that."): with nobody to chase and
/// nowhere it meant to go that it can get to (the middle, an island, round
/// the middle), the car goes about whatever it can get to: the ends of
/// the bridges, the ground round it and the lands, toward the other teams'
/// people and anchors first and somewhere new each time ([`roam_to`]);
/// and held short of where it goes, it is jumped, and then sent somewhere
/// else. Come to the end of a way, or given one shorter than
/// [`ROAM_THERE`] (round the middle of a land small enough to be about
/// where it is), it goes somewhere else the next frame, and somewhere
/// else counts as new for how long it has got no nearer. Off, it stood
/// where it was (in whole games with a car on every button, 78% of a
/// car's time on the volcano, a quarter on the others).
pub(super) const ROAMS: bool = true;

/// **Driven on when pressed** (since 2026-12-16, with [`ROAMS`], Hajun's
/// ask the same): hit at the stick, someone of another team come near, or
/// stood at it as long as it dares, the driver blows the car up there, or
/// drives it on, its body standing at the stick as a person's does, and
/// thinks again at the next blow or in a moment ([`PRESSED_AGAIN`]); never
/// letting go of the stick for the car to stand until its clock blows it
/// up. Off, it blew the car up or let go of it as it was thrown the first
/// time, its body its own again from then on and the car left standing.
pub(super) const DRIVES_ON: bool = true;

/// How likely a driver pressed at the stick is to blow its car up where it
/// is with nothing in the blast ([`DRIVES_ON`]): hit, and with someone
/// come near or stood there as long as it dares, each more for the better
/// player (by its wits). Mine: hit, about as likely as the old blow or let
/// go (0.3 and 0.45 of its wits).
const BLOWS_HIT: (f32, f32) = (0.35, 0.45);
const BLOWS_PRESSED: (f32, f32) = (0.2, 0.35);

/// How long a driver that drove on goes before it thinks again of someone
/// near or of having stood there long enough, in seconds, thrown (a fresh
/// blow, at once). Mine.
const PRESSED_AGAIN: (f32, f32) = (1.0, 2.5);

/// Where a car goes about to ([`ROAMS`], [`roam_to`]), all mine: how far
/// round it the ground is looked at, in metres; how near a place may be
/// and still be gone to, and how far one counts as further still; how near
/// a place it has been one counts as that; how long it keeps to a place,
/// in seconds, thrown; and how near it is there.
const ROAM_RINGS: [f32; 2] = [14.0, 28.0];
const ROAM_NEAREST: f32 = 6.0;
/// And with nowhere as far as that it can get to (a piece of the volcano's
/// middle cut off by its lava, an island with no bridge): the ground nearer
/// round it, and how near a place there may be, that it goes about where it
/// is all the same. Mine.
const ROAM_CLOSE_RINGS: [f32; 2] = [3.5, 7.0];
const ROAM_CLOSEST: f32 = 2.5;
const ROAM_FAR: f32 = 50.0;
const ROAM_BEEN: f32 = 9.0;
const ROAM_KEPT: (f32, f32) = (5.0, 9.0);
const ROAM_THERE: f32 = 2.0;

/// A car held short of where it goes ([`ROAMS`]): how far it must have
/// moved to have moved, in metres; how long it is held before it is jumped,
/// and again, and before it is sent somewhere else, in seconds. Mine.
const HELD_MOVED: f32 = 0.6;
const HELD_JUMP: f32 = 0.5;
const HELD_JUMP_AGAIN: f32 = 1.2;
const HELD_GIVE_UP: f32 = 1.4;

/// How far off the nearest of another team must be for a place that is
/// neither home nor behind cover to count as one with nobody near, in
/// metres: for the counting, and for sending from such a place (mine).
const QUIET: f32 = 25.0;

/// How keen on sending its car, a second, a bot is: at home or behind
/// cover; somewhere quiet that it has nowhere safer to go to, and where it
/// has; and in the open, before [`slip`] takes its share. Each leaned by
/// how much it likes the RC Bomb. Mine.
const SEND_SAFE: f32 = 1.4;
const SEND_QUIET: f32 = 0.18;
const SEND_QUIET_GOING: f32 = 0.01;
const SEND_OPEN: f32 = 0.4;

/// How long a bot means to walk to somewhere safe to send its car from, in
/// seconds of running: thrown between these each time it looks, more the
/// more it likes the car. Further than that, it sends it from wherever is
/// quiet. Mine.
const PATIENCE: (f32, f32) = (14.0, 40.0);

/// How long a place thrown to go to is kept to, in seconds, and how long
/// after finding none it looks again. Mine.
const SPOT_KEPT: (f32, f32) = (25.0, 50.0);
const SPOT_AGAIN: (f32, f32) = (5.0, 12.0);

/// How far the car sees, in metres from it, thrown for each car (the
/// driver sees as far as it looks about, [`LOOKS`]). Mine.
const CAR_SIGHT: (f32, f32) = (22.0, 34.0);

/// How long a driver goes between looks about for what to drive its car
/// at, in seconds, thrown each time; and, with no island to go onto, before
/// it looks for one again. Mine (each look is a few ways found over the
/// map, not a thing for every frame).
const LOOK_AGAIN: (f32, f32) = (0.3, 0.7);
const ISLAND_AGAIN: (f32, f32) = (1.5, 3.0);

/// How far round the middle of the map, about its centre, a car with
/// nothing to chase and no island in reach is sent on at each look, in
/// radians, thrown (half that where that is no ground). Mine: about a
/// sixth of the way round, so that it passes the ends of the bridges and
/// whoever is at the pads and the stall.
const CRUISE_TURN: (f32, f32) = (0.8, 1.3);

/// How near someone of another team that can get at it may come before a
/// driver lets go of the stick or blows the car up, in metres, thrown for
/// each car, the better player the readier. Mine.
const ALARM: (f32, f32) = (6.0, 13.0);

/// How long a driver dares stand at the stick in the open, in seconds
/// (anywhere safer, the car's whole clock, its alarm minding whoever
/// comes). Mine.
const DARES_OPEN: (f32, f32) = (4.0, 10.0);

/// What a blast is worth to a driver ([`blast_worth`]), the weights mine:
/// each of the other teams caught; more for one on planks (Hajun:
/// "especially explode at someone who is on a bridge", the 5 m hole taking
/// the planks under them) and for one it would kill; a sentry; an anchor,
/// more for one it would break; and their anchor with a sentry or with
/// someone of theirs by it, which Hajun put first ("their anchor +
/// sentries together or anchor + enemy defenders or just enemy
/// defenders").
const WORTH_PERSON: f32 = 1.0;
const WORTH_ON_PLANKS: f32 = 0.9;
const WORTH_KILL: f32 = 0.4;
const WORTH_SENTRY: f32 = 0.5;
const WORTH_ANCHOR: f32 = 0.6;
const WORTH_BREAKS: f32 = 0.9;
const WORTH_ANCHOR_SENTRY: f32 = 0.9;
const WORTH_ANCHOR_PERSON: f32 = 0.3;

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// ([`Squad::car_tally`]): counts the brain alone can make (why it did a
/// thing), the game's own tally having the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// Cars sent off, by where from ([`sent_from`]'s kinds: home, behind
    /// cover, elsewhere with nobody near, the open).
    pub sent: [u32; 4],
    /// What each was driven at as it set out (as its driver first chose),
    /// and what it was driven at as its driver blew it up ([`mark_kind`]'s
    /// kinds: someone on a bridge, someone on their own island, someone
    /// elsewhere, a sentry, an anchor, nothing yet).
    pub set_out: [u32; 6],
    pub blew_at: [u32; 6],
    /// How many times a car's driver changed what it drove it at, from one
    /// thing to another.
    pub changed: u32,
    /// How many frames a car out was told to stand where it was, by why:
    /// its driver had let go of the stick ([`Run`]'s alarm, hit, or as
    /// long as it dares), or it had found nowhere to drive it (no way to
    /// anything, the middle, an island, nor round the middle). For the
    /// counting (since 2026-12-16, Hajun's car that stood on his team's
    /// bridge on the volcano until its clock blew it up).
    pub stood: [u32; 2],
    /// Since then ([`ROAMS`], [`DRIVES_ON`]): how many times a driver
    /// pressed at the stick drove on; how many places cars were sent about
    /// to; how many times a car held short was jumped, and given up on
    /// where it went.
    pub drove_on: u32,
    pub roamed: u32,
    pub jumped: u32,
    pub held: u32,
}

/// What a bot keeps in mind for this part.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    /// Where it means to send its car from, of which kind (0 home, 1
    /// behind cover), until when it keeps to that; or when it looks again
    /// for one, having found none worth the walk.
    spot: Option<(Vec2, usize, f32)>,
    look_again: f32,
    /// The run of the car it has out, thrown as it sent it.
    run: Option<Run>,
}

/// One car's run, thrown as it is sent ([`Squad::send_car`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Run {
    /// How long its driver dares stand at the stick, in seconds: the whole
    /// clock but where it was sent from the open ([`sent_from`]).
    dares: f32,
    /// How near someone of another team that can get at it may come.
    alarm: f32,
    /// How far the car sees.
    sight: f32,
    /// What share of the best blast in sight it waits for, and how much
    /// it hopes for while its clock is young (more than a lone anchor is
    /// worth, for a patient one).
    greed: f32,
    hope: f32,
    /// How much a person caught is worth to it, by how much it is one for
    /// a fight, against an anchor's and a sentry's, by its wits.
    people: f32,
    things: f32,
    /// Whether the car has been to the middle yet; the island it means to
    /// go onto with nobody to chase.
    middled: bool,
    island: Option<u8>,
    /// When it looks again for an island to go onto, having found none.
    island_looked: f32,
    /// Which way round the middle it goes with nothing to chase and no
    /// island in reach (1 or -1).
    round: f32,
    /// Whether what it was driven at as it set out has been counted.
    counted: bool,
    /// Where it goes about to with nothing to chase and nowhere else to
    /// go ([`ROAMS`]), and until when it keeps to that; and where it has
    /// gone about, the last few.
    roam: Option<(Vec2, f32)>,
    been: [Option<Vec2>; 4],
}

impl Run {
    /// A car's run, thrown as `bot` sends it from a place of the kind
    /// `from` ([`sent_from`]): how long it dares stand at the stick (the
    /// car's whole clock at home or behind cover), how near it lets anyone
    /// come, how far its car sees, how much of the best blast it waits for
    /// (a better player a little more) and how much it hopes for, and how
    /// it weighs people against anchors and sentries, by its temper.
    fn thrown(dice: &mut Dice, bot: &Bot, from: usize) -> Self {
        let competence = bot.competence;
        let dares = if from <= 2 { f32::INFINITY } else { dice.around(DARES_OPEN.0, DARES_OPEN.1) };
        Run {
            dares,
            alarm: dice.around(ALARM.0, ALARM.1) * (0.8 + 0.4 * competence),
            sight: dice.around(CAR_SIGHT.0, CAR_SIGHT.1),
            greed: (dice.around(0.55, 0.95) + 0.1 * (competence - 0.5)).clamp(0.4, 1.0),
            hope: dice.around(0.5, 1.7) * (0.7 + 0.6 * competence),
            people: dice.around(0.8, 1.2) * (0.85 + 0.3 * bot.temper.pvp.clamp(0.0, 1.0)),
            things: dice.around(0.8, 1.2) * (0.85 + 0.3 * bot.temper.wits.clamp(0.0, 1.0)),
            middled: false,
            island: None,
            island_looked: f32::NEG_INFINITY,
            round: if dice.roll() < 0.5 { 1.0 } else { -1.0 },
            counted: false,
            roam: None,
            been: [None; 4],
        }
    }
}

/// Whether the map's lands between its middle and its smaller islands
/// ([`Region::Stone`]) each have a rock on them to send a car from behind:
/// Mars's; not the atoll's islands with an amethyst pad (since
/// 2026-12-17), which are the same kind of land on the way and bare.
fn rocks(nav: &Nav) -> bool {
    nav.layout().map == ArenaMap::Mars
}

/// Where a bot of `team` standing at `here` would send a car from, by the
/// counting's kinds: its own island (0); behind cover (1: on Mars a landing
/// with a rock on it, or anywhere the nearest of another team it sees has
/// no way to over land and planks); elsewhere with nobody of another team
/// within [`QUIET`] (2); and anywhere else (3), which a good player would
/// not. `foes` are the others it sees.
pub(super) fn sent_from(nav: &Nav, team: u8, here: Vec2, foes: &[(usize, Vec3)]) -> usize {
    let region = nav.grid().region(here);
    if region == Some(Region::Team(team)) {
        return 0;
    }
    let nearest = foes.iter().map(|(_, at)| at.xz()).min_by(|a, b| a.distance_squared(here).total_cmp(&b.distance_squared(here)));
    let covered = (matches!(region, Some(Region::Stone(_))) && rocks(nav)) || nearest.is_some_and(|foe| !nav.connected(foe, here));
    if covered {
        1
    } else if nearest.is_none_or(|foe| foe.distance(here) > QUIET) {
        2
    } else {
        3
    }
}

/// What kind of thing `mark` is, where it is now, for counting: someone on
/// a bridge (0), someone on their own island (1), someone elsewhere (2), a
/// sentry (3), an anchor (4), nothing yet (5).
pub(super) fn mark_kind(view: &View, mark: Option<Mark>) -> usize {
    let nav = view.nav;
    match mark {
        Some(Mark::Seat(who)) => {
            let at = view.seats.get(who).map_or(Vec2::ZERO, |seen| seen.at.xz());
            if nav.on_plank(at) || out_over_the_void(nav, at) {
                0
            } else if nav.grid().region(at) == Some(Region::Team(arena_team(who))) {
                1
            } else {
                2
            }
        }
        Some(Mark::Sentry(_)) => 3,
        Some(Mark::Anchor(_)) => 4,
        None => 5,
    }
}

/// How long a way is, from `from` along `path`, in metres.
fn long(from: Vec2, path: &[Vec2]) -> f32 {
    let mut at = from;
    let mut long = 0.0;
    for next in path {
        long += at.distance(*next);
        at = *next;
    }
    long
}

/// Where a bot of `team` standing at `here` could go to send its car from,
/// that it has a way to: its own island, by its middle; and on a map with
/// landings with a rock on each (Mars), the side of each rock away from the
/// nearest of `foes` it sees, or from the middle of the map with none.
/// Each with which kind it is (0 home, 1 behind cover) and how far the way
/// there is.
pub(super) fn shelters(nav: &Nav, team: u8, here: Vec2, foes: &[(usize, Vec3)]) -> Vec<(Vec2, usize, f32)> {
    let mut places = Vec::new();
    let home = nav.heart(Region::Team(team));
    if let Some(way) = nav.path(here, home) {
        places.push((home, 0, long(here, &way)));
    }
    for (which, &stone) in nav.layout().stones.iter().enumerate().filter(|_| BEHIND_THE_ROCK && rocks(nav)) {
        let from = foes
            .iter()
            .map(|(_, at)| at.xz())
            .filter(|at| at.distance(stone) < LOOKS)
            .min_by(|a, b| a.distance_squared(stone).total_cmp(&b.distance_squared(stone)))
            .unwrap_or(Vec2::ZERO);
        let away = (stone - from).normalize_or(stone.normalize_or(Vec2::X));
        // The first ground past the rock, and a step and a half on.
        let past = (1..30).map(|step| stone + away * (step as f32 * 0.5)).find(|at| nav.walkable_at(*at));
        let Some(past) = past.map(|past| past + away * 1.5).filter(|at| nav.walkable_at(*at)) else {
            continue;
        };
        if nav.grid().region(past) != Some(Region::Stone(which as u8)) {
            continue;
        }
        if let Some(way) = nav.path(here, past) {
            places.push((past, 1, long(here, &way)));
        }
    }
    places
}

/// What a blast of a car of `team`'s at `at` would be worth to its driver
/// this moment ([`WORTH_PERSON`] and the rest), whoever and whatever of the
/// other teams it would catch; `people` and `things` the driver's own
/// leanings. Nothing at all where it would catch one of `team`'s own: the
/// never is the caller's.
pub(super) fn blast_worth(view: &View, team: u8, at: Vec3, people: f32, things: f32) -> f32 {
    let nav = view.nav;
    let mut worth = 0.0;
    let mut caught = 0;
    for (other, seen) in view.seats.iter().enumerate().take(ARENA_SEATS) {
        if arena_team(other) == team || !seen.alive || !seen.in_play || seen.unseen || !in_reach_of(at, RC_RADIUS * 0.9, seen.at) {
            continue;
        }
        caught += 1;
        let mut one = WORTH_PERSON;
        if nav.on_plank(seen.at.xz()) || out_over_the_void(nav, seen.at.xz()) {
            one += WORTH_ON_PLANKS;
        }
        if seen.health * crate::bridge_wars::HEALTH <= crate::bridge_wars::black::rc::RC_DAMAGE {
            one += WORTH_KILL;
        }
        worth += one * people;
    }
    let sentries = view
        .sentries
        .iter()
        .filter(|sentry| sentry.standing && sentry.team() != team && in_reach_of(at, RC_RADIUS * 0.9, sentry.at()))
        .count();
    worth += WORTH_SENTRY * sentries as f32 * things;
    for (other, &anchor) in nav.layout().anchors.iter().enumerate() {
        let stands = view.anchors.get(other).copied().unwrap_or(0.0);
        if other == usize::from(team) % ARENA_TEAMS || stands <= 0.0 {
            continue;
        }
        let foot = nav.ground(anchor).unwrap_or(at.y);
        if !reaches_anchor(at, anchor, foot) {
            continue;
        }
        worth += things * (WORTH_ANCHOR + if stands <= crate::bridge_wars::black::rc::RC_DAMAGE { WORTH_BREAKS } else { 0.0 });
        if sentries > 0 {
            worth += WORTH_ANCHOR_SENTRY * things;
        }
        if caught > 0 {
            worth += WORTH_ANCHOR_PERSON;
        }
    }
    worth
}

/// Somewhere for a car at `from` with nothing to chase and nowhere it
/// meant to go to go about to ([`ROAMS`]): of the ends of the bridges (where
/// each run of planks stops, at a hole or at its far end), the ground round
/// it ([`ROAM_RINGS`]) and the middle of each land, whatever it can get to
/// over land and planks that stays and is at least [`ROAM_NEAREST`] off;
/// the further (to [`ROAM_FAR`]) and the nearer to the nearest of `toward`
/// (the other teams' people and anchors) the likelier, and a place it has
/// `been` seldom, thrown; with nowhere as far as that, the ground nearer
/// round it ([`ROAM_CLOSE_RINGS`], [`ROAM_CLOSEST`]). None with nowhere at
/// all.
fn roam_to(nav: &Nav, dice: &mut Dice, from: Vec2, toward: &[Vec2], been: &[Option<Vec2>]) -> Option<Vec2> {
    roam_among(nav, dice, from, toward, been, &ROAM_RINGS, ROAM_NEAREST, true).or_else(|| roam_among(nav, dice, from, toward, been, &ROAM_CLOSE_RINGS, ROAM_CLOSEST, false))
}

/// [`roam_to`]'s look about: the places on `rings` round `from` (and, if
/// `whole`, the bridges' ends and the lands' middles) at least `nearest`
/// off that it can get to, the likeliest as thrown.
#[allow(clippy::too_many_arguments)]
fn roam_among(nav: &Nav, dice: &mut Dice, from: Vec2, toward: &[Vec2], been: &[Option<Vec2>], rings: &[f32], nearest: f32, whole: bool) -> Option<Vec2> {
    let mut places: Vec<Vec2> = Vec::new();
    if whole {
        let planks: Vec<(Vec2, Vec2)> = nav.planks().collect();
        for (index, &(a, b)) in planks.iter().enumerate() {
            if index == 0 || planks[index - 1].1 != a {
                places.push(a);
            }
            if planks.get(index + 1).is_none_or(|next| next.0 != b) {
                places.push(b);
            }
        }
    }
    for &ring in rings {
        for step in 0..8 {
            let way = Vec2::from_angle(step as f32 * std::f32::consts::TAU / 8.0);
            if let Some(there) = nav.nearest_walkable_within(from + way * ring, (ring * 0.4).min(3.0)) {
                places.push(there);
            }
        }
    }
    if whole {
        places.extend(Region::lands(nav.grid().map()).iter().map(|&region| nav.heart(region)));
    }
    places
        .into_iter()
        .filter(|there| there.distance(from) >= nearest && nav.stays_at(*there) && nav.connected(from, *there))
        .map(|there| {
            let far = there.distance(from).min(ROAM_FAR) / ROAM_FAR;
            let nearest = toward.iter().map(|them| them.distance(there)).fold(f32::INFINITY, f32::min);
            let them = if nearest.is_finite() { 1.0 / (1.0 + nearest / 25.0) } else { 0.0 };
            let new = if been.iter().flatten().any(|was| was.distance(there) < ROAM_BEEN) { 0.2 } else { 1.0 };
            ((0.3 + far) * (0.3 + them) * new * dice.around(0.75, 1.3), there)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, there)| there)
}

/// `at` kept as the latest of the places a car has `been`, the oldest let
/// go of.
fn remember(been: &mut [Option<Vec2>; 4], at: Vec2) {
    been.rotate_right(1);
    been[0] = Some(at);
}

/// Where the other teams than `team`'s are, as a car goes about looking
/// for them ([`ROAMS`]): their people it can see, and their anchors that
/// stand.
fn whereabouts(view: &View, team: u8) -> Vec<Vec2> {
    let nav = view.nav;
    let people = view
        .seats
        .iter()
        .enumerate()
        .take(ARENA_SEATS)
        .filter(|(other, seen)| arena_team(*other) != team && seen.alive && seen.in_play && !seen.unseen)
        .map(|(_, seen)| seen.at.xz());
    let anchors = (0..ARENA_TEAMS)
        .filter(|&other| other != usize::from(team) % ARENA_TEAMS && view.anchors.get(other).is_some_and(|&stands| stands > 0.0))
        .map(|other| nav.layout().anchors[other]);
    people.chain(anchors).collect()
}

impl Squad {
    /// What they have done in this part so far ([`Counts`]).
    pub fn car_tally(&self) -> Counts {
        self.black_tally.car
    }

    /// What this part would have `bot` do, offered to its slow layer with
    /// everything else it might ([`Squad::think`]): with an RC Bomb on a
    /// button and nowhere safe under it, out to somewhere safe to send it
    /// from ([`shelters`]: its own island, or behind a rock), the nearer by
    /// its own reckoning, if that is no further than it has the patience
    /// for; as a look about there (`Goal::Scout`), under getting away and
    /// seeing someone off its island, about as keen as on a raid. Mine:
    /// the scores, the patience and the reckoning.
    pub(in crate::bots) fn car_offers(&mut self, bot: &mut Bot, view: &View, offers: &mut Vec<(f32, Goal)>) {
        let (nav, now, seat) = (view.nav, view.elapsed, bot.seat);
        let holds = view.outfits.kit(seat).held(Utility::RcBomb) > 0;
        let driving = view.units.iter().any(|unit| unit.kind == UnitKind::Car && usize::from(unit.owner) == seat);
        if !FROM_SAFETY || !USES_THE_RC_BOMB || !holds || driving {
            bot.black.car.spot = None;
            return;
        }
        let here = bot.body.at.xz();
        let team = arena_team(seat);
        let facts = Facts::of(bot, view);
        if sent_from(nav, team, here, &facts.foes) <= 1 {
            // Safe where it is: sent from here (`send_car`).
            return;
        }
        let keen = bot.persona.carries[9 + place(Utility::RcBomb)].clamp(0.0, 1.0);
        if bot.black.car.spot.is_some_and(|(_, _, until)| now >= until) {
            bot.black.car.spot = None;
        }
        if bot.black.car.spot.is_none() && now >= bot.black.car.look_again {
            let dice = &mut self.black_dice;
            let patience = dice.around(PATIENCE.0, PATIENCE.1) * (0.7 + 0.6 * keen);
            let best = shelters(nav, team, here, &facts.foes)
                .into_iter()
                .map(|(at, kind, far)| (at, kind, far / RUN_SPEED * dice.around(0.75, 1.3)))
                .min_by(|a, b| a.2.total_cmp(&b.2));
            match best {
                Some((at, kind, secs)) if secs <= patience => {
                    bot.black.car.spot = Some((at, kind, now + dice.around(SPOT_KEPT.0, SPOT_KEPT.1)));
                }
                _ => bot.black.car.look_again = now + dice.around(SPOT_AGAIN.0, SPOT_AGAIN.1),
            }
        }
        if let Some((at, _, _)) = bot.black.car.spot
            && here.distance(at) > 1.5
            && view.seats.get(seat).is_none_or(|me| me.health >= 0.45)
        {
            let score = 0.58 + 0.14 * keen + self.black_dice.around(0.0, 0.08);
            offers.push((score, Goal::Scout(at)));
        }
    }

    /// Whether the bot sends its RC car off now ([`Squad::rc`], with
    /// [`FROM_SAFETY`]): on the ground with ground in front of it for the
    /// car, by how safe the place is ([`sent_from`]): at home or behind
    /// cover readily, somewhere quiet now and then (seldom while it means
    /// to go somewhere safer), and in the open as a slip. **Never** with
    /// someone of another team who can get at it within half as far as it
    /// feels safe (or 4 m, whoever), nor with nowhere for the car to go: no
    /// way from where it comes out to the middle of the map or to anyone of
    /// another team. Its run is thrown here ([`Run`]).
    pub(super) fn send_car(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<Use> {
        let (nav, now) = (view.nav, view.elapsed);
        let here = bot.body.at.xz();
        let team = arena_team(bot.seat);
        let front = here + ahead(bot.body.yaw) * RC_AHEAD;
        if nav.grid().height(here).is_none()
            || nav.on_plank(here)
            || !nav.stays_at(front)
            || bot.laying.is_some()
            || matches!(bot.goal, Goal::Retreat | Goal::Lay(..))
        {
            return None;
        }
        // (Whoever it has darted for its car, asleep where the car can get
        // to: since 2026-12-16, `combos::DART_THEN_CAR`. They get at
        // nobody meanwhile.)
        let sleeper = self.car_for_a_sleeper(bot, view).filter(|(_, at, _)| nav.connected(front, *at));
        let near = facts
            .foes
            .iter()
            .filter(|(seat, _)| sleeper.is_none_or(|(on, ..)| *seat != on))
            .filter(|(_, at)| at.xz().distance(here) < 4.0 || nav.connected(at.xz(), here))
            .map(|(_, at)| at.xz().distance(here))
            .fold(f32::INFINITY, f32::min);
        if near < (nerves.rc_safe * 0.5).max(4.0) {
            return None;
        }
        let from = sent_from(nav, team, here, &facts.foes);
        let keen = 0.6 + 0.8 * bot.persona.carries[9 + place(Utility::RcBomb)].clamp(0.0, 1.0);
        let going = bot.black.car.spot.is_some();
        let rate = match from {
            // (Someone who can get at it within what it calls quiet, or
            // its base to see to: seen off first, mostly, and the car kept
            // for after.)
            0 | 1 if near > QUIET && !matches!(bot.goal, Goal::Defend | Goal::Guard) => SEND_SAFE,
            0 | 1 => SEND_SAFE * 0.1,
            2 if going => SEND_QUIET_GOING,
            2 => SEND_QUIET,
            _ => SEND_OPEN * slip(bot.competence),
        } * keen
            * sleeper.map_or(1.0, |(.., boost)| boost)
            // (The less ready for a dart it holds, but at home: since
            // later on 2026-12-16, `combos::SECONDS_WAIT`.)
            * self.waits_for(bot, view, Utility::RcBomb, matches!(bot.goal, Goal::Defend | Goal::Guard));
        if self.black_dice.roll() >= dt * rate {
            return None;
        }
        // Somewhere for the car to go.
        let middle = [Region::Core, Region::Middle].into_iter().map(|region| nav.heart(region)).find(|heart| nav.connected(front, *heart));
        let someone = view.seats.iter().enumerate().take(ARENA_SEATS).any(|(other, seen)| {
            arena_team(other) != team && seen.alive && seen.in_play && !seen.unseen && nav.connected(front, seen.at.xz())
        });
        if middle.is_none() && !someone {
            bot.black.again[place(Utility::RcBomb)] = now + self.black_dice.around(2.0, 6.0);
            return None;
        }
        let run = Run::thrown(&mut self.black_dice, bot, from);
        bot.black.car.run = Some(run);
        bot.black.car.spot = None;
        self.black_tally.car.sent[from] += 1;
        bot.black.wheel = Some(Wheel::new(now, sleeper.map(|(on, ..)| Mark::Seat(on))));
        if let Some((on, ..)) = sleeper {
            self.combo_used(bot, Utility::RcBomb, Some(on), now);
        }
        Some(Use::Rc)
    }

    /// The bot's RC car, while it has one out ([`Squad::drive`], with
    /// [`DRIVES_TO_THE_MIDDLE`]): it stands where it is and drives, saying
    /// where the car goes this frame and whether it blows up
    /// (`Order::rc`). What it drives at is looked for again a few times a
    /// second among what the car and its driver see: whoever of another
    /// team, their sentries, and an anchor near the car, each by what a
    /// blast there would be worth ([`blast_worth`]) against how long the car
    /// would take to get there, thrown; the car having a way there within
    /// what is left of its clock. With nothing to drive at: toward the
    /// middle of the map, and from there onto an island of another team's
    /// that a way joins, to its anchor; and since 2026-12-16 ([`ROAMS`]),
    /// with none of that to be had, about whatever it can get to, toward
    /// the others ([`roam_to`]), jumped when held short and then sent
    /// elsewhere: never left standing. It blows up where a blast is worth
    /// as much as it waits for ([`Run::greed`], [`Run::hope`]), or with
    /// anything in its blast once its clock is all but out, its health
    /// going, or it has got no nearer for a while. **Never with one of its
    /// own team in the blast.** Hit, or with someone of another team who
    /// can get at it come within its alarm, or having stood at the stick as
    /// long as it dares: blown up where it is with anything in the blast, and
    /// otherwise blown up or driven on as it is thrown, thought again at the
    /// next blow or in a moment ([`DRIVES_ON`]; until then, blown up or let
    /// go, the car left standing, and let go from then on).
    pub(super) fn drive_car(&mut self, bot: &mut Bot, view: &View, dt: f32, order: &mut Order) -> Option<Vec2> {
        let (now, seat, nav) = (view.elapsed, bot.seat, view.nav);
        let Some(car) = view.units.iter().find(|unit| unit.kind == UnitKind::Car && usize::from(unit.owner) == seat) else {
            if bot.black.wheel.as_ref().is_some_and(|wheel| now - wheel.since > 0.5) {
                bot.black.wheel = None;
                bot.black.car.run = None;
            }
            return None;
        };
        let team = arena_team(seat);
        let facts = Facts::of(bot, view);
        let here = bot.body.at.xz();
        let body = car.at();
        let at = body.xz();
        let mut wheel = bot.black.wheel.take().unwrap_or(Wheel::new(now, None));
        // A car it did not mean to send (out of a box): thrown now, as
        // from wherever it stands.
        let mut run = match bot.black.car.run {
            Some(run) => run,
            None => Run::thrown(&mut self.black_dice, bot, sent_from(nav, team, here, &facts.foes)),
        };
        let own = own_in_reach(at, here, facts.mate);
        let worth_here = if own { 0.0 } else { blast_worth(view, team, body, run.people, run.things) };
        let left = RC_SECS - (now - wheel.since);
        // At the stick it cannot fight: hit, someone who can get at it come
        // near, or stood there as long as it dares. Driving on (since
        // 2026-12-16, [`DRIVES_ON`]), it thinks again at a fresh blow, and
        // of the rest once it may again.
        let hit = bot.hurt_at > wheel.since && (!DRIVES_ON || bot.hurt_at > wheel.decided);
        let near = facts.foes.iter().any(|(_, foe)| {
            let away = foe.xz().distance(here);
            away < 4.0 || (away < run.alarm && nav.connected(foe.xz(), here))
        });
        let dared = now - wheel.since > run.dares;
        let pressed = hit || ((near || dared) && (!DRIVES_ON || now >= wheel.again));
        if wheel.hit.is_none() && pressed {
            let wits = bot.temper.wits;
            let rate = match (DRIVES_ON, hit) {
                (false, _) => 0.3 + 0.45 * wits,
                (true, true) => BLOWS_HIT.0 + BLOWS_HIT.1 * wits,
                (true, false) => BLOWS_PRESSED.0 + BLOWS_PRESSED.1 * wits,
            };
            let blows = !own && (worth_here > 0.0 || self.black_dice.roll() < rate);
            wheel.decided = now;
            if blows || !DRIVES_ON {
                wheel.hit = Some(blows);
                // (Driving on, where it was going is kept, should its bomb
                // be refused: its driver laid flat that moment.)
                let to = if DRIVES_ON { wheel.path.first().copied() } else { None };
                order.rc = Some(Drive { to, blow: blows, ..Drive::default() });
                if blows {
                    self.black_tally.car.blew_at[mark_kind(view, wheel.mark)] += 1;
                }
            } else {
                wheel.again = now + self.black_dice.around(PRESSED_AGAIN.0, PRESSED_AGAIN.1);
                self.black_tally.car.drove_on += 1;
            }
        }
        // (Its bomb refused, it is driven again.)
        if DRIVES_ON && wheel.hit == Some(true) && now - wheel.decided > 0.4 {
            wheel.hit = None;
        }
        if wheel.hit.is_some() {
            self.black_tally.car.stood[0] += 1;
            bot.black.wheel = Some(wheel);
            bot.black.car.run = Some(run);
            return None;
        }
        // Where what it drives at is now.
        let spot = |mark: Mark| match mark {
            Mark::Seat(who) => view.seats.get(who).filter(|seen| seen.alive && seen.in_play && !seen.unseen).map(|seen| seen.at),
            Mark::Sentry(id) => view.sentries.iter().find(|sentry| sentry.id == id && sentry.standing).map(|sentry| sentry.at()),
            Mark::Anchor(other) => {
                let other = usize::from(other) % ARENA_TEAMS;
                let anchor = nav.layout().anchors[other];
                (view.anchors[other] > 0.0).then(|| Vec3::new(anchor.x, nav.ground(anchor).unwrap_or(body.y), anchor.y))
            }
        };
        // Where the car can get to by what it drives at, for a blast there:
        // by an anchor, the ground beside it, which may be the side away
        // from a sentry by it (mine, 2026-12-14: weighing the anchor's own
        // middle had cars blow up on the far side of it).
        let by = |there: Vec3| match nav.nearest_walkable_within(there.xz(), 2.0) {
            Some(to) => Vec3::new(to.x, nav.ground(to).unwrap_or(there.y), to.y),
            None => there,
        };
        // The middle of the map, for the car to go out to first.
        let middle = [Region::Core, Region::Middle].into_iter().map(|region| nav.heart(region)).find(|heart| nav.connected(at, *heart));
        if middle.is_none_or(|middle| at.distance(middle) < 14.0) || matches!(nav.grid().region(at), Some(Region::Core | Region::Middle)) && at.length() < 45.0 {
            run.middled = true;
        }
        // (What it drove at gone: dead, out of sight, broken.)
        let gone = wheel.mark.is_some_and(|mark| spot(mark).is_none());
        let mut best = 0.0f32;
        let was_going = wheel.path.last().copied();
        if now >= wheel.looked_at || gone || (wheel.path.is_empty() && now >= run.island_looked) {
            wheel.looked_at = now + self.black_dice.around(LOOK_AGAIN.0, LOOK_AGAIN.1);
            let reach = left.max(0.0) * RC_SPEED * 0.92;
            // What the car or its driver sees of the other teams.
            let sees = |there: Vec3| there.xz().distance(at) < run.sight || there.xz().distance(here) < LOOKS;
            let mut marks: Vec<(Mark, Vec3)> = Vec::new();
            for (other, seen) in view.seats.iter().enumerate().take(ARENA_SEATS) {
                if arena_team(other) != team && seen.alive && seen.in_play && !seen.unseen && sees(seen.at) {
                    marks.push((Mark::Seat(other), seen.at));
                }
            }
            for sentry in view.sentries.iter().filter(|sentry| sentry.standing && sentry.team() != team && sees(sentry.at())) {
                marks.push((Mark::Sentry(sentry.id), sentry.at()));
            }
            for other in (0..ARENA_TEAMS).filter(|&other| other != usize::from(team) % ARENA_TEAMS) {
                if let Some(there) = spot(Mark::Anchor(other as u8))
                    && (there.xz().distance(at) < run.sight || run.island == Some(other as u8))
                {
                    marks.push((Mark::Anchor(other as u8), there));
                }
            }
            // Each by what a blast there is worth, and how soon the car
            // would be there, thrown; the nearest few looked for a way to.
            // (Whoever it darted for it, asleep, the more: since
            // 2026-12-16, `combos::DART_THEN_CAR`.)
            let sleeper = self.car_for_a_sleeper(bot, view);
            let mut scored: Vec<(f32, f32, Mark, Vec3)> = marks
                .into_iter()
                .filter(|(_, there)| !own_in_reach(there.xz(), here, facts.mate))
                .map(|(mark, there)| {
                    let worth = blast_worth(view, team, by(there), run.people, run.things);
                    let secs = there.xz().distance(at) / RC_SPEED;
                    let kept = if wheel.mark == Some(mark) { 1.25 } else { 1.0 };
                    let combo = sleeper.filter(|(on, ..)| mark == Mark::Seat(*on)).map_or(1.0, |(.., boost)| boost);
                    (worth * kept * combo * self.black_dice.around(0.8, 1.25) / (1.0 + secs / 6.0), worth, mark, there)
                })
                .filter(|(_, worth, _, there)| *worth > 0.0 && there.xz().distance(at) <= reach)
                .collect();
            scored.sort_by(|a, b| b.0.total_cmp(&a.0));
            let from = nav.nearest_walkable_within(at, 1.5).unwrap_or(at);
            let mut chosen = None;
            for &(_, worth, mark, there) in scored.iter().take(3) {
                let to = by(there).xz();
                if let Some(path) = nav.path(from, to).filter(|path| long(from, path) <= reach) {
                    chosen = Some((mark, worth, path));
                    break;
                }
            }
            let was = wheel.mark;
            match chosen {
                Some((mark, worth, path)) => {
                    wheel.mark = Some(mark);
                    wheel.path = path;
                    best = worth;
                }
                None => {
                    // Nobody to chase: out to the middle, then onto an
                    // island a way joins that it can get to or nearly, the
                    // nearer the likelier; with none, round the middle, the
                    // way it was thrown to go, past the ends of the
                    // bridges.
                    wheel.mark = None;
                    let to = if run.middled {
                        if run.island.is_none_or(|island| view.anchors[usize::from(island) % ARENA_TEAMS] <= 0.0) && now >= run.island_looked {
                            run.island_looked = now + self.black_dice.around(ISLAND_AGAIN.0, ISLAND_AGAIN.1);
                            run.island = (0..ARENA_TEAMS)
                                .filter(|&other| other != usize::from(team) % ARENA_TEAMS)
                                .filter_map(|other| {
                                    let anchor = nav.nearest_walkable_within(nav.layout().anchors[other], 3.0)?;
                                    let path = nav.path(from, anchor)?;
                                    // (One a little out of its clock's
                                    // reach too, half as likely: it may
                                    // well get out onto the bridge to it,
                                    // where people cross.)
                                    let far = long(from, &path);
                                    (far <= reach * 1.4).then(|| (other as u8, far * self.black_dice.around(0.7, 1.4) * if far <= reach { 1.0 } else { 2.0 }))
                                })
                                .min_by(|a, b| a.1.total_cmp(&b.1))
                                .map(|(other, _)| other);
                        }
                        let mut round = || {
                            let turn = run.round * self.black_dice.around(CRUISE_TURN.0, CRUISE_TURN.1);
                            [turn, turn * 0.5].into_iter().find_map(|turn| {
                                let ahead = Vec2::from_angle(turn).rotate(at);
                                nav.nearest_walkable_within(ahead, 6.0).filter(|there| nav.connected(at, *there))
                            })
                        };
                        match run.island {
                            Some(island) => nav.nearest_walkable_within(nav.layout().anchors[usize::from(island) % ARENA_TEAMS], 3.0),
                            None => round(),
                        }
                    } else {
                        middle
                    };
                    wheel.path = to.and_then(|to| nav.path(from, to)).unwrap_or_default();
                    // Nowhere it meant to go that it can get to, or there
                    // already, or as good as (round the middle of a land
                    // small enough to be about where it is): about whatever
                    // it can, never standing (since 2026-12-16, [`ROAMS`]).
                    if ROAMS && (wheel.path.is_empty() || long(from, &wheel.path) < ROAM_THERE) {
                        let kept = run
                            .roam
                            .filter(|&(spot, until)| now < until && spot.distance(at) > ROAM_THERE && nav.connected(from, spot))
                            .map(|(spot, _)| spot);
                        let spot = kept.or_else(|| {
                            if let Some((was, _)) = run.roam.take() {
                                remember(&mut run.been, was);
                            }
                            remember(&mut run.been, at);
                            let spot = roam_to(nav, &mut self.black_dice, from, &whereabouts(view, team), &run.been)?;
                            run.roam = Some((spot, now + self.black_dice.around(ROAM_KEPT.0, ROAM_KEPT.1)));
                            self.black_tally.car.roamed += 1;
                            Some(spot)
                        });
                        wheel.path = spot.and_then(|spot| nav.path(from, spot)).unwrap_or_default();
                    }
                }
            }
            if !run.counted {
                run.counted = true;
                self.black_tally.car.set_out[mark_kind(view, wheel.mark)] += 1;
            }
            self.black_tally.car.changed += u32::from(was.is_some() && wheel.mark.is_some() && was != wheel.mark);
            // (With nothing to chase, somewhere else to go is as new as
            // someone else: since 2026-12-16, [`ROAMS`].)
            let elsewhere = match (wheel.path.last(), was_going) {
                (Some(going), Some(was_going)) => going.distance(was_going) > 1.0,
                (going, was_going) => going.is_some() != was_going.is_some(),
            };
            if wheel.mark != was || ROAMS && wheel.mark.is_none() && elsewhere {
                wheel.stuck = (now, f32::INFINITY);
            }
        } else if let Some(there) = wheel.mark.and_then(spot) {
            best = blast_worth(view, team, by(there), run.people, run.things);
        }
        let had_a_way = !wheel.path.is_empty();
        let mut reached = None;
        while let Some(next) = wheel.path.first().copied().filter(|next| next.distance(at) < 0.8) {
            reached = Some(next);
            wheel.path.remove(0);
        }
        // (Come to the end of its way with nothing to chase: on the next
        // frame somewhere else, and on at the end of this one meanwhile;
        // since 2026-12-16, [`ROAMS`].)
        let reached = reached.filter(|_| ROAMS && had_a_way && wheel.path.is_empty() && wheel.mark.is_none());
        if reached.is_some() {
            wheel.looked_at = now;
        }
        let target = wheel.mark.and_then(spot).map(|there| there.xz());
        let to = wheel.path.first().copied().or(target).or(reached);
        // Held short of where it goes (since 2026-12-16, [`ROAMS`]): jumped,
        // as a person would at a step, and then sent somewhere else, where
        // it was going kept as somewhere it has been.
        let mut jump = false;
        if ROAMS {
            if at.distance(wheel.moved.1) > HELD_MOVED || to.is_none_or(|to| to.distance(at) <= 1.0) {
                wheel.moved = (now, at);
            }
            let held = now - wheel.moved.0;
            if held > HELD_JUMP && now - wheel.jumped > HELD_JUMP_AGAIN {
                jump = true;
                wheel.jumped = now;
                self.black_tally.car.jumped += 1;
            }
            if held > HELD_GIVE_UP {
                if let Some((was, _)) = run.roam.take() {
                    remember(&mut run.been, was);
                }
                if let Some(there) = target.or(wheel.path.last().copied()) {
                    remember(&mut run.been, there);
                }
                wheel.mark = None;
                wheel.path.clear();
                wheel.looked_at = now;
                wheel.moved = (now, at);
                run.island = None;
                run.island_looked = now + self.black_dice.around(ISLAND_AGAIN.0, ISLAND_AGAIN.1);
                self.black_tally.car.held += 1;
            }
        }
        // Getting no nearer for a while: something else, or blown up there
        // with something in its blast.
        let away = target.or(wheel.path.last().copied()).map_or(0.0, |there| there.distance(at));
        if away < wheel.stuck.1 - 0.5 {
            wheel.stuck = (now, away);
        }
        let stuck = now - wheel.stuck.0 > 1.5 + nerves_patience(&run);
        if stuck {
            wheel.mark = None;
            wheel.path.clear();
            wheel.stuck = (now, f32::INFINITY);
            run.island = None;
            // (And on the next frame, somewhere else: [`ROAMS`].)
            if ROAMS {
                wheel.looked_at = now;
            }
        }
        let failing = car.health < car.full * 0.5 && car.last_hit.is_some();
        let ending = left < 0.6 + 0.4 * self.black_dice.roll();
        // (What it hopes for is what it could still find; at what it drove
        // at, what it found.)
        let at_mark = target.is_some_and(|there| there.distance(at) < 2.0);
        let want = if at_mark { run.greed * best } else { (run.greed * best).max(run.hope * left / RC_SECS) };
        let blow = !own && worth_here > 0.0 && (worth_here >= want - 1e-3 || failing || ending || stuck);
        if blow {
            self.black_tally.car.blew_at[mark_kind(view, wheel.mark)] += 1;
        }
        order.rc = Some(Drive { to, blow, jump, ..Drive::default() });
        self.black_tally.driven += 1;
        self.black_tally.car.stood[1] += u32::from(to.is_none());
        let off = at - here;
        if off.length() > 0.5 {
            bot.face = Some(heading(off));
        }
        let _ = dt;
        bot.black.wheel = Some(wheel);
        bot.black.car.run = Some(run);
        Some(Vec2::ZERO)
    }
}

/// How much further than its blast reaches a driver keeps its car from
/// itself and its teammate before blowing it up, in metres: a step's slack
/// for their moving and for what it sees of them being late (mine).
const OWN_SLACK: f32 = 0.6;

/// Whether a blast at `at` would reach, or all but reach, the driver
/// standing at `here` or its teammate (`mate`, as [`Facts`] has them): as
/// the game's blast reaches a body ([`in_reach_of`]: its radius and the
/// body's), and [`OWN_SLACK`] more.
fn own_in_reach(at: Vec2, here: Vec2, mate: Option<(usize, Vec3)>) -> bool {
    let reach = RC_RADIUS + crate::nav::BODY + OWN_SLACK;
    at.distance(here) < reach || mate.is_some_and(|(_, mate)| mate.xz().distance(at) < reach)
}

/// How long past a second and a half a car may get no nearer what it is
/// driven at before its driver gives that up: the more patient it is for a
/// better blast, the longer.
fn nerves_patience(run: &Run) -> f32 {
    0.5 + run.greed
}
