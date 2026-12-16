//! Stand-ins for people, scripted, to measure the computer's players by
//! (since 2026-12-06; Hajun, 2026-12-05: "i tried playing knockoff with
//! various bots and i think the knock off's bots are very unskilled
//! throughout the tiers ... me and my friend both reached grandmaster in
//! short time"). Tests only: nothing of the game plays by any of this.
//!
//! Each stand-in sits in seat 0 against three of the computer's players at
//! one level, for some hundreds of games, and plays one way always
//! ([`Who`]): the one Hajun describes, the careful one, the corner-sitter,
//! the full-charger, and a sensible one who looks a move ahead. How often
//! each wins says how hard the computer is to beat by that way of playing;
//! and what the computer's players did at every reveal is counted beside it
//! ([`Counted`]): moves thrown away, knock offs all but certain taken or
//! left, small moves on small ice, and how hard they went at a person
//! standing beside them.
//!
//! `cargo test -p roundtown_net stand_ins -- --ignored --nocapture`, two
//! hundred games a stand-in and level, or as many as `RT_GAMES` says, from
//! the seed 5000 or the one `RT_FROM` says; `RT_WHO=hajun` for one stand-in
//! alone, `RT_LEVEL=Grandmaster` for one level alone; `RT_READY=0.3` has the
//! stand-in press Ready that many seconds into each aim (from 1.5 to 4.0,
//! thrown, otherwise); `RT_SHOW=1` prints the
//! first forty all but certain knock offs, nobody else near, that the
//! computer's players passed up.

use super::*;

/// The clock a game here begins by.
const CLOCK: f64 = 1_795_000_000.0;

/// How long everyone walks about before the game, in seconds: the table's
/// countdown, everyone having come in together.
const BEFORE: f32 = 5.0;

/// How fast a person walks, in metres a second.
const WALK: f32 = 7.0;

/// Ice no bigger than a disc this far out, in metres, is small: where a
/// timid move saves nobody (Hajun: "at like turn 6 or 7 when the map is so
/// small where it doesnt make sense to just do a small charge but rather
/// full charge").
const SMALL: f32 = 4.6;

/// Someone this near, in metres, is beside you (Hajun: "if im right next to
/// a bot"); and this near, right up against you: a body and a bit between
/// the two.
const BESIDE: f32 = 4.0;
const AGAINST: f32 = 2.5;

/// From no further than this, in metres, the one Hajun describes charges
/// at full power: near enough that whoever is charged at has no time to be
/// anywhere else.
const CHARGE: f32 = 3.6;

/// The ice in one turn, as a stand-in and the counting ask it: this turn's,
/// and what will be left of it once the turn is over.
struct Ice<'a> {
    floe: &'a Arc<Floe>,
    turn: u16,
}

impl Ice<'_> {
    /// Whether the turn is the last there is: nothing is left after it.
    fn last(&self) -> bool {
        self.turn >= LAST_TURN
    }

    /// Whether `at` is on the ice there is this turn.
    fn on_now(&self, at: Vec2) -> bool {
        self.floe.holds(at, self.turn)
    }

    /// Whether whoever ends the turn's slide at `at` is still in the game
    /// once the ice has broken: on what is left; or, in the last turn, when
    /// nothing is, on the ice there is (whoever is on it then goes in last).
    fn stays(&self, at: Vec2) -> bool {
        if self.last() { self.on_now(at) } else { self.floe.holds(at, self.turn + 1) }
    }

    /// The turn whose ice will be left once this one is over (in the last
    /// turn, this one's: what there is).
    fn after(&self) -> u16 {
        if self.last() { self.turn } else { self.turn + 1 }
    }

    /// How far in from the edge of what will be left `at` is, in metres (in
    /// the last turn, of what there is).
    fn depth_after(&self, at: Vec2) -> f32 {
        self.floe.depth(at, self.after())
    }

    /// The middle of what will be left, and how deep it is there (in the
    /// last turn, of what there is).
    fn middle_after(&self) -> Vec2 {
        self.floe.middle(self.after())
    }

    fn deepest_after(&self) -> f32 {
        self.floe.deepest(self.after())
    }

    /// The outline of what will be left (in the last turn, of what there
    /// is).
    fn rim_after(&self) -> Vec<Vec2> {
        self.floe.rim_in(self.after()).to_vec()
    }

    /// How big the ice is this turn: as big as the disc this far out, in
    /// metres.
    fn across(&self) -> f32 {
        AREA_RADIUS * self.floe.across(self.turn)
    }

    /// The turn's slide played out from `start` with `launches`.
    fn play(&self, start: &[Option<Vec2>], launches: &[Vec2]) -> Ending {
        Slide::play_out(start, launches, self.floe, self.turn)
    }

    /// Where `seat` comes to rest sliding `way` with `power` while everyone
    /// else stands still; none in the sea.
    fn alone(&self, start: &[Option<Vec2>], seat: usize, way: Vec2, power: u8) -> Option<Vec2> {
        let mut launches = vec![Vec2::ZERO; start.len()];
        launches[seat] = launch(way, power);
        self.play(start, &launches).at[seat]
    }
}

/// Which way a stand-in plays.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Who {
    /// The one Hajun describes: stands beside one of the computer's players,
    /// sidesteps its charge, then charges it at full power; and on small ice
    /// always full power at the nearest.
    Hajun,
    /// Always ends well inside what will be left, by the smallest move that
    /// does.
    Careful,
    /// Sits in a corner of the ice, as far from everyone as there is.
    Corner,
    /// Full power at the nearest, every turn.
    Charger,
    /// Looks one move ahead: of a few dozen moves, the one that comes out
    /// best against a few things the others may do.
    Sensible,
}

impl Who {
    const ALL: [Who; 5] = [Who::Hajun, Who::Careful, Who::Corner, Who::Charger, Who::Sensible];

    fn name(self) -> &'static str {
        match self {
            Who::Hajun => "hajun",
            Who::Careful => "careful",
            Who::Corner => "corner",
            Who::Charger => "charger",
            Who::Sensible => "sensible",
        }
    }
}

/// A stand-in at play: who, whether it sidestepped last turn (the one
/// Hajun describes charges the turn after), and its own dice.
struct Person {
    who: Who,
    dodged: bool,
    dice: Dice,
}

impl Person {
    fn new(who: Who, seed: u64) -> Self {
        Self {
            who,
            dodged: false,
            dice: Dice::new(seed ^ 0x5045_5253_4F4E),
        }
    }

    /// Where it walks to before the game, from `me`, the others being at
    /// `others`.
    fn stand(&self, floe: &Floe, me: Vec2, others: &[Vec2]) -> Vec2 {
        let heart = floe.middle(FIRST_TURN);
        match self.who {
            Who::Hajun => {
                // Beside the nearest of them, a body and a half off.
                let Some(&near) = others.iter().min_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me))) else {
                    return me;
                };
                near + (me - near).normalize_or(Vec2::X) * 1.8
            }
            Who::Careful | Who::Sensible => heart,
            Who::Corner => {
                let them = others.iter().copied().sum::<Vec2>() / others.len().max(1) as f32;
                let corner = floe.rim().iter().copied().max_by(|a, b| a.distance_squared(them).total_cmp(&b.distance_squared(them))).unwrap_or(heart);
                corner + (heart - corner).normalize_or_zero() * 1.5
            }
            Who::Charger => me,
        }
    }

    /// Its aim this turn, in `seat`, everyone standing where `stand` has
    /// them: which way and how hard.
    fn aim(&mut self, ice: &Ice, seat: usize, stand: &[Option<Vec2>]) -> (Vec2, u8) {
        let Some(here) = stand[seat] else {
            return (Vec2::ZERO, 0);
        };
        let foes: Vec<Vec2> = (0..stand.len()).filter(|&other| other != seat).filter_map(|other| stand[other]).collect();
        let Some(&near) = foes.iter().min_by(|a, b| a.distance_squared(here).total_cmp(&b.distance_squared(here))) else {
            return (Vec2::ZERO, 0);
        };
        let at_them = (near - here).normalize_or(Vec2::X);
        match self.who {
            Who::Charger => (at_them, MOST_POWER),
            Who::Hajun => {
                if ice.across() <= SMALL || ice.last() {
                    self.dodged = false;
                    return (at_them, MOST_POWER);
                }
                let far = near.distance(here);
                if self.dodged {
                    // The charge, at whoever is near enough to be sure of;
                    // nobody is: up beside the nearest instead.
                    self.dodged = false;
                    if far <= CHARGE {
                        return (at_them, MOST_POWER);
                    }
                    return toward(ice, stand, seat, near - at_them * 1.6, MOST_POWER, 0.5);
                }
                if far <= BESIDE {
                    // Out of its way: a step to one side or the other, a
                    // little forward or back of square, whichever comes out
                    // best if they charge.
                    self.dodged = true;
                    let charges = charges_at(stand, seat);
                    let mut best = (f32::MIN, (Vec2::ZERO, 0));
                    for side in [at_them.perp(), -at_them.perp()] {
                        for lean in [-0.5f32, 0.0, 0.5] {
                            let way = Vec2::from_angle(lean).rotate(side);
                            for power in 1..=3 {
                                let worth = worth(ice, stand, seat, way, power, &charges);
                                if worth > best.0 {
                                    best = (worth, (way, power));
                                }
                            }
                        }
                    }
                    return best.1;
                }
                // Nobody near: up beside the nearest.
                toward(ice, stand, seat, near - at_them * 1.6, MOST_POWER, 0.5)
            }
            Who::Careful => {
                if ice.last() {
                    return (Vec2::ZERO, 0);
                }
                let want = 1.5f32.min(0.6 * ice.deepest_after());
                if ice.depth_after(here) >= want {
                    return (Vec2::ZERO, 0);
                }
                let way = (ice.middle_after() - here).normalize_or(Vec2::X);
                for power in 1..=MOST_POWER {
                    if let Some(end) = ice.alone(stand, seat, way, power)
                        && ice.stays(end)
                        && ice.depth_after(end) >= want
                    {
                        return (way, power);
                    }
                }
                toward(ice, stand, seat, ice.middle_after(), MOST_POWER, 0.0)
            }
            Who::Corner => {
                let them = foes.iter().copied().sum::<Vec2>() / foes.len() as f32;
                let middle = ice.middle_after();
                let corner = ice.rim_after().into_iter().max_by(|a, b| a.distance_squared(them).total_cmp(&b.distance_squared(them))).unwrap_or(middle);
                let corner = corner + (middle - corner).normalize_or_zero() * 1.0f32.min(0.5 * ice.deepest_after());
                if here.distance(corner) < 1.2 && ice.stays(here) && ice.depth_after(here) >= 0.4 {
                    return (Vec2::ZERO, 0);
                }
                toward(ice, stand, seat, corner, MOST_POWER, 0.4)
            }
            Who::Sensible => sensible(ice, stand, seat, &mut self.dice),
        }
    }
}

/// The move from where `seat` stands toward `target`, no harder than
/// `most`, that ends nearest it on ice that stays, at least `deep` in from
/// its edge (no deeper than the ice is); or, none ending so, the one that
/// ends furthest in.
fn toward(ice: &Ice, stand: &[Option<Vec2>], seat: usize, target: Vec2, most: u8, deep: f32) -> (Vec2, u8) {
    let Some(here) = stand[seat] else {
        return (Vec2::ZERO, 0);
    };
    let deep = deep.min(0.8 * ice.deepest_after());
    let way = (target - here).normalize_or_zero();
    let mut best: Option<(f32, u8)> = None;
    let mut deepest: (f32, u8) = (ice.depth_after(here), 0);
    for power in 0..=most {
        let end = if power == 0 || way == Vec2::ZERO { Some(here) } else { ice.alone(stand, seat, way, power) };
        let Some(end) = end else { continue };
        let in_by = ice.depth_after(end);
        if in_by > deepest.0 {
            deepest = (in_by, power);
        }
        if ice.stays(end) && in_by >= deep {
            let off = end.distance(target);
            if best.is_none_or(|(least, _)| off < least) {
                best = Some((off, power));
            }
        }
    }
    let power = best.map_or(deepest.1, |(_, power)| power);
    (way, power)
}

/// The power that just brings a slide up against someone `far` off.
fn touching(far: f32) -> u8 {
    ((far - 2.0 * BODY).max(0.0) / METRES_A_POWER).ceil() as u8
}

/// What the others may do in a turn, as a person who has played a few games
/// reckons, each with how much it counts: a launch for every seat (`seat`'s
/// own none). Everyone stands; everyone makes for the middle of what will be
/// left; everyone goes at whoever is nearest them, a little past and well
/// past; everyone goes at `seat`; whoever is nearest `seat` goes at it as
/// hard as there is.
fn reckoned(ice: &Ice, stand: &[Option<Vec2>], seat: usize) -> Vec<(f32, Vec<Vec2>)> {
    let seats = stand.len();
    if stand[seat].is_none() {
        return Vec::new();
    }
    let middle = ice.middle_after();
    let foes: Vec<(usize, Vec2)> = (0..seats).filter(|&other| other != seat).filter_map(|other| stand[other].map(|at| (other, at))).collect();
    let mut all = vec![(1.0, vec![Vec2::ZERO; seats])];
    let mut inward = vec![Vec2::ZERO; seats];
    for &(foe, at) in &foes {
        inward[foe] = launch(middle - at, ((at.distance(middle) / METRES_A_POWER).round() as u8).clamp(1, 3));
    }
    all.push((1.0, inward));
    for (counts, extra) in [(1.0, 2), (0.7, 5)] {
        let mut charge = vec![Vec2::ZERO; seats];
        for &(foe, at) in &foes {
            let target = (0..seats)
                .filter(|&other| other != foe)
                .filter_map(|other| stand[other])
                .min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)));
            if let Some(target) = target {
                charge[foe] = launch(target - at, (touching(target.distance(at)) + extra).min(MOST_POWER));
            }
        }
        all.push((counts, charge));
    }
    all.extend(charges_at(stand, seat).into_iter().skip(1));
    all
}

/// What the others may do in a turn that a sidestep is for: everyone
/// stands; everyone goes at `seat`, a few steps of power past reaching it;
/// and whoever is nearest it goes at it as hard as there is.
fn charges_at(stand: &[Option<Vec2>], seat: usize) -> Vec<(f32, Vec<Vec2>)> {
    let seats = stand.len();
    let Some(here) = stand[seat] else {
        return Vec::new();
    };
    let foes: Vec<(usize, Vec2)> = (0..seats).filter(|&other| other != seat).filter_map(|other| stand[other].map(|at| (other, at))).collect();
    let mut all = vec![(1.0, vec![Vec2::ZERO; seats])];
    let mut at_it = vec![Vec2::ZERO; seats];
    for &(foe, at) in &foes {
        at_it[foe] = launch(here - at, (touching(here.distance(at)) + 3).min(MOST_POWER));
    }
    all.push((0.7, at_it));
    if let Some(&(nearest, at)) = foes.iter().min_by(|a, b| a.1.distance_squared(here).total_cmp(&b.1.distance_squared(here))) {
        let mut charged = vec![Vec2::ZERO; seats];
        charged[nearest] = launch(here - at, MOST_POWER);
        all.push((0.5, charged));
    }
    all
}

/// What the move `way` at `power` is worth to `seat` over `reckoned`: for
/// each thing the others may do, as much as that counts, one for ending on
/// ice that stays, and then half for each of the others who does not and a
/// little for how far in from the edge it ends.
fn worth(ice: &Ice, stand: &[Option<Vec2>], seat: usize, way: Vec2, power: u8, reckoned: &[(f32, Vec<Vec2>)]) -> f32 {
    let mut worth = 0.0;
    for (counts, others) in reckoned {
        let mut launches = others.clone();
        launches[seat] = launch(way, power);
        let ending = ice.play(stand, &launches);
        let on = |who: usize| ending.at[who].is_some_and(|at| ice.stays(at));
        let Some(at) = ending.at[seat].filter(|_| on(seat)) else {
            continue;
        };
        let gone = (0..stand.len()).filter(|&foe| foe != seat && stand[foe].is_some() && !on(foe)).count() as f32;
        worth += counts * (1.0 + 0.5 * gone + 0.15 * (ice.depth_after(at).clamp(0.0, 2.0) / 2.0));
    }
    worth
}

/// The sensible one's move: of staying, sixteen ways round at six powers,
/// the way to the middle of what will be left, and straight at each of the
/// others at every power, one of those that come out all but best over what
/// the others may do ([`reckoned`], [`worth`]), thrown between them, as a
/// person is not a machine.
fn sensible(ice: &Ice, stand: &[Option<Vec2>], seat: usize, dice: &mut Dice) -> (Vec2, u8) {
    let Some(here) = stand[seat] else {
        return (Vec2::ZERO, 0);
    };
    let mut moves: Vec<(Vec2, u8)> = vec![(Vec2::ZERO, 0)];
    for k in 0..16 {
        let way = Vec2::from_angle(TAU * k as f32 / 16.0);
        moves.extend((1..=6).map(|power| (way, power)));
    }
    let to_middle = (ice.middle_after() - here).normalize_or_zero();
    if to_middle != Vec2::ZERO {
        moves.extend((1..=6).map(|power| (to_middle, power)));
    }
    for other in 0..stand.len() {
        if let Some(there) = stand[other].filter(|_| other != seat) {
            let at = (there - here).normalize_or(Vec2::X);
            moves.extend((1..=MOST_POWER).map(|power| (at, power)));
        }
    }
    let reckoned = reckoned(ice, stand, seat);
    let worths: Vec<f32> = moves.iter().map(|&(way, power)| worth(ice, stand, seat, way, power, &reckoned)).collect();
    let best = worths.iter().copied().fold(f32::MIN, f32::max);
    let good: Vec<usize> = (0..moves.len()).filter(|&which| worths[which] >= best - 0.12).collect();
    moves[good[((dice.roll() * good.len() as f32) as usize).min(good.len() - 1)]]
}

/// What the computer's players did, counted at every reveal of the games
/// of one stand-in at one level.
#[derive(Clone, Debug, Default)]
struct Counted {
    /// Every move one of the computer's made.
    moves: u32,
    /// Those that left it in the sea or on ice that went, however that came
    /// about; those of them it had aimed there itself (alone on the ice it
    /// would have ended so too); and of those again, the ones for nothing:
    /// it touched nobody, and nobody stood near the line it took.
    ended_badly: u32,
    aimed_badly: u32,
    for_nothing: u32,
    /// Knock offs that were all but certain (a move of its own that puts
    /// someone in whether they stand, make for the middle or step aside,
    /// and leaves it on the ice), and those it took.
    offered: u32,
    taken: u32,
    /// Its turns with one or more of those, and those in which it took one.
    offered_turns: u32,
    taken_turns: u32,
    /// Those offered with nobody else within 5 m of whoever it would knock
    /// off, and those of them taken.
    offered_alone: u32,
    taken_alone: u32,
    /// Those passed up; of them, those that would have knocked them off and
    /// left it on had it gone, everyone else doing what they did; and those
    /// that would have put it in.
    passed_up: u32,
    passed_up_would: u32,
    passed_up_in: u32,
    /// Those taken that knocked them off as the turn went, leaving it on.
    taken_worked: u32,
    /// Of its moves at someone on small ice, those that would have left
    /// them on the ice had everyone stood: shoves.
    small_shoves: u32,
    /// Its moves on small ice, by power: none, 1 to 3, 4 to 7, 8 to 10.
    small_ice: [u32; 4],
    /// Of those, the moves at someone (within 20 degrees of them), and the
    /// rest (out of the way, for the middle, standing still).
    small_at: [u32; 4],
    small_rest: [u32; 4],
    /// Its moves with the person beside it ([`BESIDE`]), by power as above;
    /// those of them aimed at the person, by power as above; and those that
    /// were a full charge at the person.
    beside: [u32; 4],
    beside_at: [u32; 4],
    beside_charged: u32,
    /// Every power it chose beside the person, 0 to 10.
    beside_powers: [u32; 11],
    /// The same with the person right up against it ([`AGAINST`]): all its
    /// moves, and those aimed at the person, by power as above.
    against: [u32; 4],
    against_at: [u32; 4],
    /// Since 2026-12-10 (Hajun: "the ai's tend to generally be a bit too
    /// violent(?) and full charge too much", and "they tend to full charge
    /// toward heads on direction at the opposing player's initial spot"):
    /// every power it chose, 0 to 10; its moves within 20 degrees of
    /// someone, any power; and its full charges ([`FULL_CHARGE`] and up) at
    /// someone, the one whose way it went nearest, within 60 degrees, by how
    /// far off they stood (up to [`CLOSE`], to [`MIDDLING`], further) and
    /// how far off the straight line to them it went (up to 5 degrees, head
    /// on; 5 to 20; more).
    powers: [u32; 11],
    at_people: u32,
    charges: [[u32; 3]; 3],
    /// Of those full charges, by how far off the straight line as above:
    /// those that hit anyone, those that knocked anyone off, and those that
    /// left it in.
    charge_hit: [u32; 3],
    charge_off: [u32; 3],
    charge_in: [u32; 3],
}

/// A move this hard or harder is a full charge, as the counting has it.
const FULL_CHARGE: usize = 9;

/// Someone this near is close, and this near not far, in metres, as the
/// full charges are counted.
const CLOSE: f32 = 3.0;
const MIDDLING: f32 = 6.0;

impl Counted {
    /// Another's counts added to these.
    fn add(&mut self, other: &Counted) {
        self.moves += other.moves;
        self.ended_badly += other.ended_badly;
        self.aimed_badly += other.aimed_badly;
        self.for_nothing += other.for_nothing;
        self.offered += other.offered;
        self.taken += other.taken;
        self.offered_turns += other.offered_turns;
        self.taken_turns += other.taken_turns;
        self.offered_alone += other.offered_alone;
        self.taken_alone += other.taken_alone;
        self.passed_up += other.passed_up;
        self.passed_up_would += other.passed_up_would;
        self.passed_up_in += other.passed_up_in;
        self.taken_worked += other.taken_worked;
        self.small_shoves += other.small_shoves;
        self.beside_charged += other.beside_charged;
        for band in 0..4 {
            self.small_ice[band] += other.small_ice[band];
            self.small_at[band] += other.small_at[band];
            self.small_rest[band] += other.small_rest[band];
            self.beside[band] += other.beside[band];
            self.beside_at[band] += other.beside_at[band];
            self.against[band] += other.against[band];
            self.against_at[band] += other.against_at[band];
        }
        for power in 0..11 {
            self.beside_powers[power] += other.beside_powers[power];
            self.powers[power] += other.powers[power];
        }
        self.at_people += other.at_people;
        for band in 0..3 {
            for off in 0..3 {
                self.charges[band][off] += other.charges[band][off];
            }
            self.charge_hit[band] += other.charge_hit[band];
            self.charge_off[band] += other.charge_off[band];
            self.charge_in[band] += other.charge_in[band];
        }
    }
}

impl Counted {
    /// The reveal of a turn: everyone's start and launch in `round`, on
    /// `floe`; `people[seat]` true for the stand-in's.
    fn reveal(&mut self, round: &KnockRound, floe: &Arc<Floe>, people: &[bool]) {
        let ice = Ice { floe, turn: round.turn };
        let stand: Vec<Option<Vec2>> = round.start.iter().zip(&round.out).map(|(at, out)| at.filter(|_| out.is_none()).map(|(x, z)| Vec2::new(x, z))).collect();
        let launches: Vec<Vec2> = round.launches.iter().map(|&(x, z)| Vec2::new(x, z)).collect();
        if launches.len() != stand.len() {
            return;
        }
        let seats = stand.len();
        let ending = ice.play(&stand, &launches);
        let on = |ending: &Ending, seat: usize| ending.at[seat].is_some_and(|at| ice.stays(at));
        let power_of = |seat: usize| (launches[seat].length_squared() / (2.0 * ICE * METRES_A_POWER)).round().clamp(0.0, 10.0) as usize;
        let band = |power: usize| match power {
            0 => 0,
            1..=3 => 1,
            4..=7 => 2,
            _ => 3,
        };
        let person = (0..seats).find(|&seat| people[seat] && stand[seat].is_some());
        let hits = {
            let mut slide = Slide::new(&stand, &launches, floe, round.turn);
            while !slide.done() {
                slide.step();
            }
            slide.hits().to_vec()
        };
        for bot in 0..seats {
            let Some(here) = stand[bot].filter(|_| !people[bot]) else {
                continue;
            };
            self.moves += 1;
            let power = power_of(bot);
            let way = launches[bot].normalize_or_zero();
            // How hard, how often at someone, and how its full charges go.
            self.powers[power] += 1;
            let foes: Vec<Vec2> = (0..seats).filter(|&other| other != bot).filter_map(|other| stand[other]).collect();
            if power > 0 && foes.iter().any(|&there| way.dot((there - here).normalize_or_zero()) > 0.94) {
                self.at_people += 1;
            }
            if power >= FULL_CHARGE
                && let Some((there, off)) = foes
                    .iter()
                    .map(|&there| (there, way.angle_to((there - here).normalize_or(Vec2::X)).abs().to_degrees()))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                && off <= 60.0
            {
                let far = there.distance(here);
                let band = if far <= CLOSE {
                    0
                } else if far <= MIDDLING {
                    1
                } else {
                    2
                };
                let off = if off <= 5.0 {
                    0
                } else if off <= 20.0 {
                    1
                } else {
                    2
                };
                self.charges[band][off] += 1;
                if hits.iter().any(|hit| hit.seats.0 == bot || hit.seats.1 == bot) {
                    self.charge_hit[off] += 1;
                }
                if (0..seats).any(|other| other != bot && stand[other].is_some() && !on(&ending, other) && ending.by[other] == Some(bot)) {
                    self.charge_off[off] += 1;
                }
                if !on(&ending, bot) {
                    self.charge_in[off] += 1;
                }
            }
            // Thrown away?
            if !on(&ending, bot) {
                self.ended_badly += 1;
                let mut alone = vec![Vec2::ZERO; seats];
                alone[bot] = launches[bot];
                if !on(&ice.play(&stand, &alone), bot) {
                    self.aimed_badly += 1;
                    let reach = reach(power as u8);
                    let near_the_line = (0..seats).filter(|&other| other != bot).filter_map(|other| stand[other]).any(|there| {
                        let along = (there - here).dot(way).clamp(0.0, reach);
                        (here + way * along).distance(there) < 2.0 * BODY + 1.0
                    });
                    if ending.by[bot].is_none() && !near_the_line {
                        self.for_nothing += 1;
                    }
                }
            }
            // All but certain knock offs: offered, and taken.
            let (offered, taken) = (self.offered, self.taken);
            for foe in 0..seats {
                if foe == bot || stand[foe].is_none() {
                    continue;
                }
                let Some(certain) = all_but_certain(&ice, &stand, bot, foe) else {
                    continue;
                };
                self.offered += 1;
                let mut alone = vec![Vec2::ZERO; seats];
                alone[bot] = launches[bot];
                let still = ice.play(&stand, &alone);
                // Gone at with a move that does it if they stand (not merely
                // left standing on ice that goes), or knocked off as it went.
                let took = (!on(&still, foe) && still.by[foe] == Some(bot) && on(&still, bot)) || (!on(&ending, foe) && ending.by[foe] == Some(bot));
                if took {
                    self.taken += 1;
                    if !on(&ending, foe) && ending.by[foe] == Some(bot) && on(&ending, bot) {
                        self.taken_worked += 1;
                    }
                } else {
                    // Passed up: had it gone, everyone else doing what they did.
                    let mut instead = launches.clone();
                    instead[bot] = certain;
                    let then = ice.play(&stand, &instead);
                    self.passed_up += 1;
                    if !on(&then, foe) && on(&then, bot) {
                        self.passed_up_would += 1;
                    } else if !on(&then, bot) {
                        self.passed_up_in += 1;
                    }
                }
                let there = stand[foe].unwrap_or(here);
                let alone = (0..seats).filter(|&other| other != bot && other != foe).filter_map(|other| stand[other]).all(|them| them.distance(there) > 5.0);
                if alone {
                    self.offered_alone += 1;
                    if took {
                        self.taken_alone += 1;
                    } else if std::env::var("RT_SHOW").is_ok() {
                        static SHOWN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                        if SHOWN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 40 {
                            let at = (there - here).normalize_or_zero();
                            let mine = launches[bot];
                            let theirs = launches[foe];
                            let inward = (ice.middle_after() - there).normalize_or_zero();
                            println!(
                                "SHOW turn {} across {:.1} | me {:.1},{:.1} depth {:.1} | foe {:.1},{:.1} depth {:.1} apart {:.1} | mine: power {} off the line {:.0} deg | theirs: power {} inward {:.2} | after: me on {} foe on {} by {:?}",
                                ice.turn,
                                ice.across(),
                                here.x,
                                here.y,
                                ice.depth_after(here),
                                there.x,
                                there.y,
                                ice.depth_after(there),
                                here.distance(there),
                                power_of(bot),
                                if mine.length() > 1e-3 { at.angle_to(mine).to_degrees() } else { 0.0 },
                                power_of(foe),
                                theirs.normalize_or_zero().dot(inward),
                                on(&ending, bot),
                                on(&ending, foe),
                                ending.by[foe]
                            );
                        }
                    }
                }
            }
            if self.offered > offered {
                self.offered_turns += 1;
                if self.taken > taken {
                    self.taken_turns += 1;
                }
            }
            if ice.across() <= SMALL {
                self.small_ice[band(power)] += 1;
                let at_someone = power > 0
                    && (0..seats)
                        .filter(|&other| other != bot)
                        .filter_map(|other| stand[other])
                        .any(|there| way.dot((there - here).normalize_or_zero()) > 0.94);
                if at_someone {
                    self.small_at[band(power)] += 1;
                    let mut alone = vec![Vec2::ZERO; seats];
                    alone[bot] = launches[bot];
                    let still = ice.play(&stand, &alone);
                    let foe = (0..seats)
                        .filter(|&other| other != bot && stand[other].is_some())
                        .max_by(|&a, &b| {
                            let toward = |other: usize| way.dot((stand[other].unwrap_or(here) - here).normalize_or_zero());
                            toward(a).total_cmp(&toward(b))
                        });
                    if foe.is_some_and(|foe| on(&still, foe) && still.by[foe] == Some(bot)) {
                        self.small_shoves += 1;
                    }
                } else {
                    self.small_rest[band(power)] += 1;
                }
            }
            if let Some(person) = person
                && let Some(them) = stand[person]
                && them.distance(here) <= BESIDE
            {
                let at_them = way.dot((them - here).normalize_or_zero()) > 0.94;
                self.beside[band(power)] += 1;
                self.beside_powers[power] += 1;
                if at_them {
                    self.beside_at[band(power)] += 1;
                }
                if power >= 8 && at_them {
                    self.beside_charged += 1;
                }
                if them.distance(here) <= AGAINST {
                    self.against[band(power)] += 1;
                    if at_them {
                        self.against_at[band(power)] += 1;
                    }
                }
            }
        }
    }
}

/// Whether `bot` has a knock off of `foe` that is all but certain: a move
/// straight at them, or a hair to either side, at some power, that puts
/// them in the sea or on ice that goes, and leaves it on ice that stays,
/// whatever of six things they do but one at the most: stand, make for the
/// middle a little or a good deal, step well to either side, or run from it
/// (everyone else standing).
fn all_but_certain(ice: &Ice, stand: &[Option<Vec2>], bot: usize, foe: usize) -> Option<Vec2> {
    let (Some(here), Some(there)) = (stand[bot], stand[foe]) else {
        return None;
    };
    let seats = stand.len();
    let at = (there - here).normalize_or(Vec2::X);
    let inward = (ice.middle_after() - there).normalize_or_zero();
    let side = at.perp();
    let theirs = [Vec2::ZERO, launch(inward, 2), launch(inward, 4), launch(side, 3), launch(-side, 3), launch(at, 3)];
    for turn in [0.0f32, 0.1, -0.1] {
        let way = Vec2::from_angle(turn).rotate(at);
        for power in 3..=MOST_POWER {
            let mut held = 0;
            for (tried, &their) in theirs.iter().enumerate() {
                let mut launches = vec![Vec2::ZERO; seats];
                launches[bot] = launch(way, power);
                launches[foe] = their;
                let ending = ice.play(stand, &launches);
                let on = |seat: usize| ending.at[seat].is_some_and(|at| ice.stays(at));
                if !on(foe) && on(bot) {
                    held += 1;
                } else if tried == 0 {
                    // Not even against someone standing still.
                    break;
                }
                if tried + 1 - held > 1 {
                    break;
                }
            }
            if held + 1 >= theirs.len() {
                return Some(launch(way, power));
            }
        }
    }
    None
}

/// How the games of one stand-in at one level came out.
#[derive(Clone, Debug, Default)]
struct Cell {
    games: u32,
    /// First alone, and first shared (each such game counted as its share).
    won: u32,
    shared: f32,
    /// Its places added up, from 0, and the turns the games took.
    places: u32,
    turns: u32,
    /// Those it knocked off.
    knock_offs: u32,
    /// How it went out, in the games it did not win alone: slid into the
    /// sea with nobody having hit it; knocked into the sea; on ice that
    /// broke, nobody having hit it; knocked onto ice that broke.
    out_alone: u32,
    out_knocked: u32,
    out_broke: u32,
    out_knocked_broke: u32,
    /// Its knock offs by how they came to be: by its own move, nobody going
    /// into it; standing, knocked into them; moving, and hit as well; and
    /// any the slide played over at the reveal did not foresee.
    knock_offs_how: [u32; 4],
    /// How long each aim it played went on, in seconds.
    aims: Vec<f32>,
    /// Those who ran into it as it stood (nothing having hit it before)
    /// and went off with that their last hit; and those of them it was
    /// credited with.
    ran_into_it: u32,
    ran_into_it_credited: u32,
    /// Its own moves: all of them, and by power, none, 1 to 3, 4 to 7, 8 to
    /// 10.
    own: [u32; 4],
    counted: Counted,
}

impl Cell {
    fn win_share(&self) -> f32 {
        (self.won as f32 + self.shared) / self.games.max(1) as f32
    }
}

/// Where everyone stands as the countdown ends on `floe`: the stand-in
/// walking where its way of playing has it stand, the computer's players
/// doing as they do before a game, for [`BEFORE`] seconds.
fn before_the_game(person: &Person, floe: &Arc<Floe>, seed: u64) -> Vec<Option<Vec2>> {
    let mut everyone: Vec<Option<Vec2>> = (0..4).map(|seat| Some(waiting_spot(seat, floe).0.xz())).collect();
    let mut loiter = Loiter::new(seed);
    for seat in 1..4 {
        loiter.enter(seat, everyone[seat].unwrap(), 0.0);
    }
    let dt = 1.0 / 30.0;
    let mut gone = 0.0;
    while gone < BEFORE {
        gone += dt;
        for seat in 1..4 {
            if let Some((at, _)) = loiter.step(seat, &everyone, &[true, false, false, false], floe, Some(BEFORE - gone), dt) {
                everyone[seat] = Some(at);
            }
        }
        let me = everyone[0].unwrap();
        let others: Vec<Vec2> = (1..4).filter_map(|seat| everyone[seat]).collect();
        let to = person.stand(floe, me, &others);
        let mut next = me + (to - me).clamp_length_max(WALK * dt);
        for &other in &others {
            let apart = next - other;
            if apart.length_squared() < ROOM * ROOM {
                next = other + apart.normalize_or(Vec2::X) * ROOM;
            }
        }
        everyone[0] = Some(floe.nearest_inside(next, FIRST_TURN, STOOD_BACK));
    }
    everyone
}

/// One game: `who` in seat 0 against three of the computer's at `level`
/// (0 Bronze to 1 Grandmaster), thrown from `seed`, added to `cell`.
fn play(who: Who, level: f32, seed: u64, cell: &mut Cell) {
    let floe = Arc::new(Floe::thrown(seed ^ 0xF10E));
    let people = [true, false, false, false];
    let mut person = Person::new(who, seed);
    let standing = before_the_game(&person, &floe, seed);
    let mut game = Game::with_levels(4, &people, &[level; 4], seed, Arc::clone(&floe));
    let mut dice = Dice::new(seed ^ 0x5741_4954);
    let mut events = game.begin(CLOCK, &standing);
    let mut aimed = 0;
    let mut ready_at: Option<f64> = None;
    let mut credited_how: [Option<usize>; 4] = [None; 4];
    let mut aim_from: Option<f64> = None;
    let ready_after: Option<f32> = std::env::var("RT_READY").ok().and_then(|after| after.parse().ok());
    let mut step = 0u32;
    loop {
        for event in &events {
            match event {
                Event::Reveal => {
                    let round = game.round();
                    cell.counted.reveal(&round, &floe, &people);
                    if let Some(from) = aim_from.take() {
                        cell.aims.push((round.since - from) as f32);
                    }
                    // How whoever it will be credited with this turn comes
                    // to be: by its own move, nobody going into it; going
                    // nowhere itself, knocked into them; or both.
                    let stand: Vec<Option<Vec2>> = round.start.iter().zip(&round.out).map(|(at, out)| at.filter(|_| out.is_none()).map(|(x, z)| Vec2::new(x, z))).collect();
                    let launches: Vec<Vec2> = round.launches.iter().map(|&(x, z)| Vec2::new(x, z)).collect();
                    let mut slide = Slide::new(&stand, &launches, &floe, round.turn);
                    while !slide.done() {
                        slide.step();
                    }
                    let ending = slide.ending();
                    // Whoever ran into it as it stood, nothing having hit it
                    // before, and went off with that its last hit: the one
                    // it was until 2026-12-06 credited with.
                    let ice = Ice { floe: &floe, turn: round.turn };
                    let hits = slide.hits();
                    for foe in 1..4 {
                        let Some(last) = hits.iter().rposition(|hit| hit.seats.0 == foe || hit.seats.1 == foe) else {
                            continue;
                        };
                        let first_on_it = hits.iter().position(|hit| hit.seats.0 == 0 || hit.seats.1 == 0);
                        if hits[last].seats == (0, foe) && first_on_it == Some(last) && launches[0] == Vec2::ZERO && !ending.at[foe].is_some_and(|at| ice.stays(at)) {
                            cell.ran_into_it += 1;
                            if ending.by[foe] == Some(0) {
                                cell.ran_into_it_credited += 1;
                            }
                        }
                    }
                    let how = if launches[0] == Vec2::ZERO {
                        1
                    } else if ending.by[0].is_none() {
                        0
                    } else {
                        2
                    };
                    credited_how = [None; 4];
                    for foe in 1..4 {
                        if ending.by[foe] == Some(0) {
                            credited_how[foe] = Some(how);
                        }
                    }
                }
                &Event::Fell { seat, by: Some(0), .. } => {
                    cell.knock_offs += 1;
                    cell.knock_offs_how[credited_how[seat].unwrap_or(3)] += 1;
                }
                Event::Fell { seat: 0, by: None, broke: false } => cell.out_alone += 1,
                Event::Fell { seat: 0, by: Some(_), broke: false } => cell.out_knocked += 1,
                Event::Fell { seat: 0, by: None, broke: true } => cell.out_broke += 1,
                Event::Fell { seat: 0, by: Some(_), broke: true } => cell.out_knocked_broke += 1,
                _ => {}
            }
        }
        if game.outcome().is_some() || step > 400_000 {
            break;
        }
        let now = CLOCK + f64::from(step) / 30.0;
        if game.stage() == KnockStage::Aim && aimed != game.turn() {
            aimed = game.turn();
            if game.in_play_at(0) {
                aim_from = Some(now);
                let round = game.round();
                let stand: Vec<Option<Vec2>> = round.start.iter().map(|at| at.map(|(x, z)| Vec2::new(x, z))).collect();
                let ice = Ice { floe: &floe, turn: round.turn };
                let (way, power) = person.aim(&ice, 0, &stand);
                cell.own[match power {
                    0 => 0,
                    1..=3 => 1,
                    4..=7 => 2,
                    _ => 3,
                }] += 1;
                game.aim(0, way, power);
                // Ready after a moment, as a person is; or as soon as
                // `RT_READY` says, in seconds.
                let thrown = dice.between(1.5, 4.0);
                ready_at = Some(now + f64::from(ready_after.unwrap_or(thrown)));
            }
        }
        if ready_at.is_some_and(|at| now >= at) {
            ready_at = None;
            game.ready(0);
        }
        step += 1;
        events = game.step(CLOCK + f64::from(step) / 30.0);
    }
    let (places, ..) = game.outcome().expect("a game ends");
    cell.games += 1;
    cell.places += u32::from(places[0]);
    cell.turns += u32::from(game.turn());
    if places[0] == 0 {
        let first = places.iter().filter(|&&place| place == 0).count();
        if first == 1 {
            cell.won += 1;
        } else {
            cell.shared += 1.0 / first as f32;
        }
    }
}

/// The levels played against: Bronze, Gold, Diamond and Grandmaster.
const LEVELS: [(&str, f32); 4] = [("Bronze", 0.0), ("Gold", 2.0 / 6.0), ("Diamond", 4.0 / 6.0), ("Grandmaster", 1.0)];

/// `part` of `whole`, in hundredths.
fn share(part: u32, whole: u32) -> f32 {
    100.0 * part as f32 / whole.max(1) as f32
}

/// `counts` as shares of their sum, in hundredths, and the sum.
fn shares(counts: &[u32; 4]) -> String {
    let all: u32 = counts.iter().sum();
    format!("{:>3.0} {:>3.0} {:>3.0} {:>3.0} of {:>5}", share(counts[0], all), share(counts[1], all), share(counts[2], all), share(counts[3], all), all)
}

#[test]
fn whoever_runs_into_the_careful_one_standing_and_goes_off_is_not_its() {
    // It stands still three turns in four and otherwise makes the smallest
    // move well inside what will be left. Whoever runs into it as it stands
    // and goes off is nobody's (since 2026-12-06: its, until then), and by
    // its own moves it knocks next to nobody off; what it is credited with
    // is whoever it is knocked into (A into B into C: C is B's, which the
    // fix of that day kept). 0.19 to 0.29 knock offs a game until then,
    // 0.12 to 0.17 since (the stand-ins, 300 games a level). 120 games
    // since 2026-12-16, not 60: with the computer's players out near the
    // edge before the game (`loiter::SPREADS`), its own moves put one off a
    // little more often, 26 games in 1,500 at Gold against 17 before (from
    // the seeds 20000, 30000 and 40000), still far under the bar's one in
    // twenty; but the first 60 held 4 of them, over it. In 120, 4 of the
    // allowed 6 (2 before).
    let mut cell = Cell::default();
    for seed in 7000..7120 {
        play(Who::Careful, 2.0 / 6.0, seed, &mut cell);
    }
    let [own, knocked, both, unforeseen] = cell.knock_offs_how;
    println!(
        "{} knock offs in {} games: {own} by its own move, {knocked} knocked into them, {both} both, {unforeseen} unforeseen; {} ran into it standing and went off, {} of them its",
        cell.knock_offs, cell.games, cell.ran_into_it, cell.ran_into_it_credited
    );
    assert!(cell.ran_into_it > 0 && cell.ran_into_it_credited == 0, "{} ran into it, {} credited", cell.ran_into_it, cell.ran_into_it_credited);
    assert!(own * 20 <= cell.games && unforeseen == 0, "{:?} in {} games", cell.knock_offs_how, cell.games);
    assert!(cell.knock_offs * 4 <= cell.games, "{} knock offs in {} games", cell.knock_offs, cell.games);
}

#[test]
#[ignore]
fn stand_ins_against_the_computer() {
    let count: u64 = std::env::var("RT_GAMES").ok().and_then(|count| count.parse().ok()).unwrap_or(200);
    let from: u64 = std::env::var("RT_FROM").ok().and_then(|from| from.parse().ok()).unwrap_or(5000);
    let only = std::env::var("RT_WHO").ok();
    let only_at = std::env::var("RT_LEVEL").ok();
    let mut by_level: Vec<Counted> = vec![Counted::default(); LEVELS.len()];
    let mut beside_hajun: Vec<Counted> = vec![Counted::default(); LEVELS.len()];
    println!("who      | level       | games | wins (share) | place | turns | knock offs a game | out: slid off alone, knocked in, ice broke, knocked onto going ice | its moves: still 1-3 4-7 8-10 | its knock offs: own move, knocked into them, both, unforeseen");
    for who in Who::ALL {
        if only.as_deref().is_some_and(|only| only != who.name()) {
            continue;
        }
        for (at, &(level, competence)) in LEVELS.iter().enumerate() {
            if only_at.as_deref().is_some_and(|only| only != level) {
                continue;
            }
            let mut cell = Cell::default();
            for seed in from..from + count {
                play(who, competence, seed, &mut cell);
            }
            println!(
                "{:<8} | {:<11} | {:>5} | {:>4} ({:>4.1}%) | {:>5.2} | {:>5.1} | {:>5.2} | {:>3.0}% {:>3.0}% {:>3.0}% {:>3.0}% | {} | {:?}",
                who.name(),
                level,
                cell.games,
                cell.won,
                100.0 * cell.win_share(),
                cell.places as f32 / cell.games as f32,
                cell.turns as f32 / cell.games as f32,
                cell.knock_offs as f32 / cell.games as f32,
                share(cell.out_alone, cell.games),
                share(cell.out_knocked, cell.games),
                share(cell.out_broke, cell.games),
                share(cell.out_knocked_broke, cell.games),
                shares(&cell.own),
                cell.knock_offs_how,
            );
            if std::env::var("RT_READY").is_ok() && !cell.aims.is_empty() {
                let mut aims = cell.aims.clone();
                aims.sort_by(f32::total_cmp);
                let at = |share: f32| aims[((aims.len() - 1) as f32 * share) as usize];
                println!("            {} aims it played: half over by {:.2} s, nine in ten by {:.2} s, all by {:.2} s", aims.len(), at(0.5), at(0.9), at(1.0));
            }
            by_level[at].add(&cell.counted);
            if who == Who::Hajun {
                beside_hajun[at].add(&cell.counted);
            }
        }
    }
    println!("the computer's players by level, every stand-in's games together (shares in hundredths):");
    println!("level       | moves | ended off | aimed off | for nothing | all but certain: offered, taken | turns with one: offered, one taken | nobody else within 5 m: offered, taken | small ice: still 1-3 4-7 8-10");
    for (at, &(level, _)) in LEVELS.iter().enumerate() {
        let all = &by_level[at];
        println!(
            "{:<11} | {:>5} | {:>8.1}% | {:>8.1}% | {:>10.2}% | {:>5}, {:>5} ({:>3.0}%)             | {:>5}, {:>5} ({:>3.0}%)                | {:>5}, {:>5} ({:>3.0}%)                    | {}",
            level,
            all.moves,
            share(all.ended_badly, all.moves),
            share(all.aimed_badly, all.moves),
            share(all.for_nothing, all.moves),
            all.offered,
            all.taken,
            share(all.taken, all.offered),
            all.offered_turns,
            all.taken_turns,
            share(all.taken_turns, all.offered_turns),
            all.offered_alone,
            all.taken_alone,
            share(all.taken_alone, all.offered_alone),
            shares(&all.small_ice),
        );
    }
    println!("all but certain knock offs passed up: had it gone, the others doing what they did, how many would have knocked them off and left it on, and how many would have put it in");
    for (at, &(level, _)) in LEVELS.iter().enumerate() {
        let all = &by_level[at];
        println!(
            "{:<11} | passed up {:>5} | would have worked {:>5} ({:>3.0}%) | would have put it in {:>5} ({:>3.0}%) | taken {:>5}, worked {:>5} ({:>3.0}%)",
            level,
            all.passed_up,
            all.passed_up_would,
            share(all.passed_up_would, all.passed_up),
            all.passed_up_in,
            share(all.passed_up_in, all.passed_up),
            all.taken,
            all.taken_worked,
            share(all.taken_worked, all.taken)
        );
    }
    println!("on small ice, its moves by power, still 1-3 4-7 8-10: those at someone, and the rest");
    for (at, &(level, _)) in LEVELS.iter().enumerate() {
        let all = &by_level[at];
        println!(
            "{:<11} | at someone: {} | the rest: {} | shoves {} ({:.0}% of those at someone)",
            level,
            shares(&all.small_at),
            shares(&all.small_rest),
            all.small_shoves,
            share(all.small_shoves, all.small_at.iter().sum())
        );
    }
    println!("with a person beside it (within {BESIDE} m), and right up against it (within {AGAINST} m): its moves by power, still 1-3 4-7 8-10; and those of them aimed at the person");
    println!("level       | beside: all                | beside: at the person      | full charges at them | against: all               | against: at the person");
    for (at, &(level, _)) in LEVELS.iter().enumerate() {
        let all = &by_level[at];
        println!(
            "{:<11} | {} | {} | {:>19.0}% | {} | {}",
            level,
            shares(&all.beside),
            shares(&all.beside_at),
            share(all.beside_charged, all.beside.iter().sum()),
            shares(&all.against),
            shares(&all.against_at),
        );
        println!("            powers beside a person, 0 to 10: {:?}", all.beside_powers);
    }
    println!("the same in the games of the one Hajun describes alone:");
    for (at, &(level, _)) in LEVELS.iter().enumerate() {
        let all = &beside_hajun[at];
        println!(
            "{:<11} | {} | {} | {:>19.0}% | {} | {}",
            level,
            shares(&all.beside),
            shares(&all.beside_at),
            share(all.beside_charged, all.beside.iter().sum()),
            shares(&all.against),
            shares(&all.against_at),
        );
        println!("            powers beside the person, 0 to 10: {:?}", all.beside_powers);
    }
    println!(
        "how hard, and its full charges ({FULL_CHARGE} and up) at someone: by how far off they stood (up to {CLOSE} m, to {MIDDLING}, further), each by how far off the straight line to them (head on, to 5 degrees; 5 to 20; more); and of all, by that, how many hit anyone, knocked anyone off, left it in"
    );
    println!("level       | moves | at someone | full charges | up to {CLOSE} m        | to {MIDDLING} m          | further           | head on: hit, off, in | 5-20: hit, off, in | more: hit, off, in");
    for (at, &(level, _)) in LEVELS.iter().enumerate() {
        let all = &by_level[at];
        let full: u32 = all.powers[FULL_CHARGE..].iter().sum();
        let band = |band: usize| {
            let row = all.charges[band];
            format!("{:>4} {:>4} {:>4} {:>3.0}%", row[0], row[1], row[2], share(row[0], row.iter().sum()))
        };
        let out = |off: usize| {
            let all_of: u32 = (0..3).map(|band| all.charges[band][off]).sum();
            format!("{:>3.0} {:>3.0} {:>3.0} of {:>4}", share(all.charge_hit[off], all_of), share(all.charge_off[off], all_of), share(all.charge_in[off], all_of), all_of)
        };
        println!(
            "{:<11} | {:>5} | {:>9.1}% | {:>11.1}% | {} | {} | {} | {}  | {} | {}",
            level,
            all.moves,
            share(all.at_people, all.moves),
            share(full, all.moves),
            band(0),
            band(1),
            band(2),
            out(0),
            out(1),
            out(2),
        );
        println!("            powers, 0 to 10: {:?}", all.powers);
    }
}
