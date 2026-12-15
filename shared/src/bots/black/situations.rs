//! Task 5 of the Black Market's rework, later on 2026-12-15: what one of
//! the computer's players means to buy at the stall, and how keen it is to
//! go there and buy it, answer the game as it stands as well as who it is
//! (`docs/black-market/1215-situations.md`). Hajun, that day, with all
//! eight sold in every game: "i guess u need to update how the ai uses this
//! item, same for the 8 item always shop - the ai should work with that 8
//! item version rather than 4 random."
//!
//! **Its kind's leanings stay the base** ([`super::super::Persona::carries`]):
//! each of the eight it leans to is weighed up or down by what it sees of
//! the game ([`Reading`]), a case at a time, each behind a switch of its
//! own, and one it leans to not at all is still not at all:
//!
//! * **a guarded island**: another team's island it may raid (the one it
//!   is raiding, else the most guarded of those still in the game) with
//!   their sentries on it, their anchor's laser or their blindness trap,
//!   and their sentries elsewhere, half each: the EMP, the more so the
//!   more there is and the more it is one that goes out; nothing of any of
//!   that anywhere, the EMP down;
//! * **its island threatened**: someone of another team on its island or
//!   at its standing anchor, one coming near it, its anchor hit lately,
//!   someone kept watch on lately, or the island unwatched, its teammate
//!   dead or away and it going out too: the Knight; its anchor broken
//!   with nobody on the island, the Knight down;
//! * **its teammate far off in a fight**: its teammate far from it and
//!   fighting, raiding or seeing someone off their own island: the
//!   Lifeline, the more the further off;
//! * **a game of fights**: one of the kinds keen on a fight (by how good it
//!   is hand to hand, how much it hunts and how bold it is) in a game in
//!   which people have been dying at a rate ([`Fights`]): the Sleep Dart,
//!   the Ground Slam and the Giant Potion;
//! * **bridges and anchors**: long bridges of other teams' about it, or
//!   another team's standing anchor its car could drive to: the RC Bomb;
//!   neither, the RC Bomb down;
//! * **a raid wanting company**: on a raid, or one that goes out with its
//!   raids about to begin, with its teammate not coming along or both of
//!   theirs home: the Graveyard;
//! * **the end coming** (mine, from what the code shows: nothing was bought
//!   at the stall from 14:00 on any map, and a player held some five
//!   skulls as the game ended, in a hundred games a map): as the anchors'
//!   break comes the Sleep Dart, the Ground Slam and the Giant Potion, and
//!   the Knight less, there being less and less of an anchor to guard.
//!
//! **Hajun's rule holds here as everywhere in a bot: nothing is a definite
//! if-then; every threshold is a spread, thrown again.** Every bar a case
//! goes by, and how much a case weighs a thing up, is thrown as the bot
//! makes up its mind ([`Bars`]): with its wish, once a life, and again each
//! time it thinks again at the stall. The two nevers are of what the game
//! would refuse it: a Lifeline with its teammate out of the game, and a
//! Knight while its own guards.
//!
//! What comes of the weights: what it means to buy this life
//! ([`Squad::wish`]) and what it thinks again of when rich
//! ([`Squad::think_again`]) are drawn by its leanings weighed; at the stall,
//! once a visit, something the game calls for now that it can pay for may
//! take the place of what it came for ([`Squad::at_the_stall`]: the bars
//! thrown again, and nothing the game does not call for); and it is keener
//! to go to the stall for a thing the game calls for, and as the end comes
//! with skulls to spend ([`Squad::situation_urge`]). Nothing new is sent:
//! all of it is the brain's.

#[allow(unused_imports)]
use super::super::*;
#[allow(unused_imports)]
use super::*;

use crate::bridge_wars::ANCHORS_BREAK;

/// Whether each case is on, each its own switch; off, what it weighs is
/// wanted by the bot's leaning alone, as until later on 2026-12-15 (the
/// module's words for each; the cases of the brief, which were mine, but
/// the last):
///
/// * the EMP for a guarded island;
/// * the Knight for its island threatened;
/// * the Lifeline to its teammate far off in a fight;
/// * the Sleep Dart, the Ground Slam and the Giant Potion for one keen on
///   a fight in a game of fights;
/// * the RC Bomb for long bridges and an anchor to reach;
/// * the Graveyard for a raid wanting company;
/// * the Sleep Dart, the Ground Slam and the Giant Potion more, and the
///   Knight less, as the anchors' end comes.
pub(super) const EMP_FOR_A_GUARDED_ISLAND: bool = true;
pub(super) const KNIGHT_FOR_A_THREATENED_HOME: bool = true;
pub(super) const LIFELINE_TO_A_FAR_FIGHT: bool = true;
pub(super) const FIGHTS_FOR_THE_FIGHT_KEEN: bool = true;
pub(super) const RC_FOR_BRIDGES_AND_ANCHORS: bool = true;
pub(super) const GRAVEYARD_FOR_COMPANY: bool = true;
pub(super) const FIGHTS_AS_THE_END_COMES: bool = true;

/// Whether the Lifeline is weighed down with the teammate near and at
/// peace: off (mine, on for the first hundred games a map, which had it
/// bought on Mars half as often as before and used in the same share of
/// those, 49% against 50%: a Lifeline is for a moment to come).
pub(super) const LIFELINE_DOWN_AT_PEACE: bool = false;

/// Whether, at the stall, once a visit, something the game calls for that
/// it can pay for may take the place of what it came for
/// ([`Squad::at_the_stall`]): on. Off, it buys what it came for.
pub(super) const CHANGES_ITS_MIND_AT_THE_STALL: bool = true;

/// Whether it is keener to go to the stall for a thing the game calls for
/// now, the more so the more it does ([`Squad::situation_urge`]): on.
pub(super) const KEENER_WHEN_CALLED_FOR: bool = true;

/// Whether it is keener to go to the stall with skulls to spend as the
/// anchors' break comes, from a time thrown for each ([`Bars::late`]): on.
/// Mine (the module's last case).
pub(super) const SPENDS_BEFORE_THE_END: bool = true;

/// Whether any of the cases is on: with none, no bar is thrown, and every
/// die of the stall's is thrown as it was before.
const ANY: bool = EMP_FOR_A_GUARDED_ISLAND
    || KNIGHT_FOR_A_THREATENED_HOME
    || LIFELINE_TO_A_FAR_FIGHT
    || FIGHTS_FOR_THE_FIGHT_KEEN
    || RC_FOR_BRIDGES_AND_ANCHORS
    || GRAVEYARD_FOR_COMPANY
    || FIGHTS_AS_THE_END_COMES;

/// The cases, for the whole games' count ([`Counts`]); and which each is.
pub const CASES: [&str; 7] = [
    "a guarded island",
    "its island threatened",
    "its teammate far off in a fight",
    "a game of fights",
    "bridges and anchors",
    "a raid wanting company",
    "the end coming",
];
pub(super) const GUARDED: usize = 0;
pub(super) const THREATENED: usize = 1;
pub(super) const FAR_FIGHT: usize = 2;
pub(super) const FIGHTS: usize = 3;
pub(super) const BRIDGES: usize = 4;
pub(super) const COMPANY: usize = 5;
pub(super) const THE_END: usize = 6;
/// The row of [`Counts`] for what no case called for: its leanings alone.
pub const LEANINGS: usize = CASES.len();

/// Between what each bar is thrown, each time it makes up its mind
/// ([`Bars`]). Every pair mine.
///
/// How many things of another team's to switch off make an island well
/// guarded, a sentry, a laser or a blindness trap each;
const MANY: (f32, f32) = (1.5, 3.5);
/// how much of its anchor's health gone is its anchor hit;
const HIT: (f32, f32) = (0.04, 0.25);
/// how near its island one of another team is coming, in metres;
const COMING: (f32, f32) = (20.0, 45.0);
/// how far off its teammate is far, in metres;
const FAR: (f32, f32) = (25.0, 60.0);
/// how many deaths a minute are a game of fights (some five a minute on
/// the town's map, seven on Mars, in a hundred games of the computer
/// alone);
const A_MINUTE: (f32, f32) = (2.5, 6.0);
/// how long a bridge of another team's is a long one, in metres;
const LONG: (f32, f32) = (20.0, 40.0);
/// how long before its raids begin it has one in mind, in seconds;
const LEAD: (f32, f32) = (0.0, 90.0);
/// from when the end is coming, in seconds into the fight (the anchors
/// break at 14:00, `ANCHORS_BREAK`);
const LATE: (f32, f32) = (600.0, 780.0);
/// how much a case weighs a thing up at the most, as so many times its
/// leaning over the one;
const UP: (f32, f32) = (0.8, 2.5);
/// how much a thing is weighed down that there is nothing for, and from
/// when, in seconds into the fight (what is not there in a game's first
/// minutes says nothing of what will be: no island has a laser at the
/// start, nor a bridge of anyone's stood);
const DOWN: (f32, f32) = (0.25, 0.65);
const SETTLED: (f32, f32) = (60.0, 240.0);
/// how much keener on the stall a case makes it at the most, and the end
/// coming;
const KEEN: (f32, f32) = (0.04, 0.14);
const LATE_KEEN: (f32, f32) = (0.05, 0.2);
/// and how much more it holds to what it came to the stall for than to
/// anything else the game calls for there.
const STAYS: (f32, f32) = (1.2, 2.2);

/// How long the deaths of a game are remembered by ([`Fights`]), in
/// seconds: what is two minutes old counts a third.
const FIGHTS_KEPT: f32 = 120.0;

/// How far from the stall a bot must have gone to come to it again, to
/// make up its mind there again, in metres.
const LEFT_THE_STALL: f32 = 20.0;

/// How far from the bot the middle of another team's bridge may be to be
/// one about it, in metres: as far as a car is driven, near enough (its
/// cars went 115 m at the mean on the town's map, 2026-12-14).
const BRIDGES_ABOUT: f32 = 80.0;

/// How much a case must weigh a thing up to be counted as why it was
/// wished: a sixth and some.
const WHY_ABOVE: f32 = 1.15;

/// The bars a bot goes by, thrown with its wish and again each time it
/// thinks again at the stall (the pairs above).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Bars {
    many: f32,
    hit: f32,
    coming: f32,
    far: f32,
    a_minute: f32,
    long: f32,
    lead: f32,
    late: f32,
    up: [f32; CASES.len()],
    down: f32,
    settled: f32,
    keen: f32,
    late_keen: f32,
    stays: f32,
}

/// What a bot keeps in mind for this part, forgotten as it dies.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    /// Its bars, once thrown.
    bars: Option<Bars>,
    /// Why it means to buy each of the nine, by the case that weighed it
    /// up most as it was wished: none, its leanings alone.
    why: [Option<u8>; 9],
    /// Whether it has made up its mind at the stall on this visit.
    visit: bool,
}

/// What the game as it stands comes to for each of the nine, for a bot
/// ([`Squad::reading`]): how much its leaning to each is weighed (one, as
/// it was; under, weighed down; nothing, a never), the case that weighs
/// each up most and by how much, and how strongly the game calls for each,
/// from 0 to 1, but as the end comes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Reading {
    pub(super) weight: [f32; 9],
    why: [Option<u8>; 9],
    most: [f32; 9],
    called: [f32; 9],
    /// Whether the game has gone on long enough for what is not there to
    /// weigh a thing down ([`SETTLED`]).
    settled: bool,
}

impl Reading {
    /// Nothing weighed: as it was before.
    fn plain() -> Self {
        Self { weight: [1.0; 9], why: [None; 9], most: [1.0; 9], called: [0.0; 9], settled: false }
    }

    /// `kind` weighed up by `case` as strongly as `strength` (0 to 1) has
    /// it, as much as `bars` throw for that case; or, with `nothing` for
    /// it at all, weighed down once the game has settled.
    fn weigh(&mut self, kind: Utility, case: usize, strength: f32, bars: &Bars, nothing: bool) {
        let place = place(kind);
        if nothing {
            if self.settled {
                self.weight[place] *= bars.down;
            }
            return;
        }
        if strength <= 0.0 {
            return;
        }
        let by = 1.0 + bars.up[case] * strength.min(1.0);
        self.weight[place] *= by;
        if by >= WHY_ABOVE && by > self.most[place] {
            self.most[place] = by;
            self.why[place] = Some(case as u8);
        }
        if case != THE_END {
            self.called[place] = self.called[place].max(strength.min(1.0));
        }
    }

    /// `kind` not at all: the game would refuse it.
    fn never(&mut self, kind: Utility) {
        self.weight[place(kind)] = 0.0;
    }

    /// Why `kind` would be wished now: the case that weighs it up most,
    /// or none.
    pub(super) fn why(&self, kind: Utility) -> Option<u8> {
        self.why[place(kind)]
    }
}

/// How many have died in the game lately, all the players together,
/// for a game of fights ([`FIGHTS`]): each death counted as it is seen,
/// and what is older the less ([`FIGHTS_KEPT`]). Watched once a frame
/// with the rest ([`Squad::watch`]); no dice.
#[derive(Clone, Debug, Default)]
pub(in crate::bots) struct Fights {
    alive: [bool; ARENA_SEATS],
    heat: f32,
    at: f32,
}

impl Fights {
    /// Whoever was standing a frame ago and is not now has died.
    pub(in crate::bots) fn watch(&mut self, view: &View) {
        let now = view.elapsed;
        let mut died = 0u32;
        for (seat, was) in self.alive.iter_mut().enumerate() {
            let alive = view.seats.get(seat).is_some_and(|seen| seen.alive);
            died += u32::from(*was && !alive);
            *was = alive;
        }
        if died > 0 {
            self.heat = self.now(now) + died as f32;
            self.at = now;
        }
    }

    /// How many have died lately, at `now`.
    fn now(&self, now: f32) -> f32 {
        self.heat * (-(now - self.at).max(0.0) / FIGHTS_KEPT).exp()
    }

    /// How many a minute, lately.
    fn a_minute(&self, now: f32) -> f32 {
        self.now(now) / (FIGHTS_KEPT / 60.0)
    }
}

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// (`black::Tally::situations`): of each of the nine, in
/// [`Utility::BLACK`]'s order, how many were wished and how many bought,
/// by the case that weighed them up most then ([`CASES`], and last
/// [`LEANINGS`], none); how many wishes had each weighed down or out; how
/// many times one made up its mind at the stall, and of those how many it
/// changed it; and how many of its thoughts of going to the stall were
/// keener for a case, and for the end coming.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    pub wished: [[u32; 9]; CASES.len() + 1],
    pub bought: [[u32; 9]; CASES.len() + 1],
    pub weighed_down: [u32; 9],
    pub ruled_out: [u32; 9],
    pub at_the_stall: u32,
    pub changed: u32,
    pub changed_to: [u32; 9],
    pub keener: u32,
    pub late: u32,
}

impl Squad {
    /// What the game as it stands had them buy so far ([`Counts`]).
    pub fn situations_tally(&self) -> Counts {
        self.black_tally.situations
    }

    /// The cases, by their numbers in [`Counts`] ([`CASES`]; the row after
    /// them, [`LEANINGS`], is what no case called for).
    pub fn situation_cases() -> &'static [&'static str] {
        &CASES
    }

    /// Throws the bot's bars afresh ([`Bars`]); nothing with every case
    /// off.
    pub(in crate::bots) fn throw_bars(&mut self, bot: &mut Bot) {
        if !ANY {
            return;
        }
        // (Of their own: `Squad::situation_dice`.)
        let dice = &mut self.situation_dice;
        bot.black.situations.bars = Some(Bars {
            many: dice.around(MANY.0, MANY.1),
            hit: dice.around(HIT.0, HIT.1),
            coming: dice.around(COMING.0, COMING.1),
            far: dice.around(FAR.0, FAR.1),
            a_minute: dice.around(A_MINUTE.0, A_MINUTE.1),
            long: dice.around(LONG.0, LONG.1),
            lead: dice.around(LEAD.0, LEAD.1),
            late: dice.around(LATE.0, LATE.1),
            up: std::array::from_fn(|_| dice.around(UP.0, UP.1)),
            down: dice.around(DOWN.0, DOWN.1),
            settled: dice.around(SETTLED.0, SETTLED.1),
            keen: dice.around(KEEN.0, KEEN.1),
            late_keen: dice.around(LATE_KEEN.0, LATE_KEEN.1),
            stays: dice.around(STAYS.0, STAYS.1),
        });
    }

    /// What the game as it stands comes to for the bot, case by case
    /// ([`Reading`]), by the bars it last threw: nothing weighed before it
    /// has thrown any. No dice.
    pub(super) fn reading(&self, bot: &Bot, view: &View) -> Reading {
        let mut read = Reading::plain();
        let Some(bars) = bot.black.situations.bars else {
            return read;
        };
        let now = view.elapsed;
        read.settled = now >= bars.settled;
        let nav = view.nav;
        let layout = nav.layout();
        let seat = bot.seat;
        let team = arena_team(seat);
        let mine = usize::from(team) % ARENA_TEAMS;
        let here = bot.body.at.xz();
        let kit = view.outfits.kit(seat);
        let seen = |other: usize| view.seats.get(other).copied().unwrap_or_default();
        let in_play = |other_team: usize| (0..ARENA_SEATS).any(|other| usize::from(arena_team(other)) == other_team && seen(other).in_play);
        let foes: Vec<Vec3> = (0..ARENA_SEATS)
            .filter(|&other| arena_team(other) != team)
            .map(seen)
            .filter(|them| them.alive && them.in_play && !them.unseen)
            .map(|them| them.at)
            .collect();
        let standing = view.anchors[mine] > 0.0;
        let others: Vec<usize> = (0..ARENA_TEAMS).filter(|&other| other != mine && in_play(other)).collect();
        let goes_out = bot.role == Role::Runner || bot.out || matches!(bot.goal, Goal::Raid(_) | Goal::Hunt);
        let mate_seat = mate_of(seat);
        let mate = seen(mate_seat);
        let mate_bot = self.bots.get(mate_seat).and_then(Option::as_ref).filter(|_| mate.in_play);
        let ashore = |at: Vec2, on: u8| summons::ashore_on(nav, at, on);

        // A guarded island: the EMP.
        if EMP_FOR_A_GUARDED_ISLAND {
            let guarded = |victim: usize| -> f32 {
                let sentries = view
                    .sentries
                    .iter()
                    .filter(|sentry| sentry.standing && usize::from(sentry.team()) == victim && ashore(sentry.at().xz(), victim as u8))
                    .count();
                let theirs = view.outfits.teams[victim];
                let laser = view.anchors[victim] > 0.0 && theirs.laser > 0;
                (sentries + usize::from(laser) + usize::from(theirs.traps > 0)) as f32
            };
            let loose = view
                .sentries
                .iter()
                .filter(|sentry| sentry.standing && sentry.team() != team && !ashore(sentry.at().xz(), sentry.team()))
                .count() as f32;
            let aimed = match bot.goal {
                Goal::Raid(victim) if others.contains(&(usize::from(victim) % ARENA_TEAMS)) => guarded(usize::from(victim) % ARENA_TEAMS),
                _ => others.iter().map(|&victim| guarded(victim)).fold(0.0, f32::max),
            };
            let things = aimed + 0.5 * loose;
            let strength = (things / bars.many).min(1.0) * if goes_out { 1.0 } else { 0.5 };
            read.weigh(Utility::Emp, GUARDED, strength, &bars, things <= 0.0);
        }

        // Its island threatened: the Knight.
        if KNIGHT_FOR_A_THREATENED_HOME {
            if crate::bridge_wars::black::knight::GUARDS && kit.knight_until != 0 {
                read.never(Utility::Knight);
            } else {
                let anchor = layout.anchors[mine];
                let heart = nav.heart(Region::Team(team));
                let raided = foes.iter().any(|at| ashore(at.xz(), team) || (standing && at.xz().distance(anchor) < 12.0));
                let coming = foes.iter().any(|at| at.xz().distance(layout.islands[mine]) < bars.coming && nav.connected(at.xz(), heart));
                let most = anchor_most(ANCHOR_HEALTH, &view.outfits.teams[mine]).max(1.0);
                let lost = if standing { (1.0 - view.anchors[mine] / most).max(0.0) } else { 0.0 };
                let watched = |at: Vec3| ashore(at.xz(), team) || at.xz().distance(anchor) < 15.0;
                let mate_home = mate.alive && mate.in_play && watched(mate.at);
                let unwatched = !mate_home && (goes_out || !watched(bot.body.at));
                let strength = if raided {
                    1.0
                } else if !standing {
                    0.0
                } else if coming {
                    0.7
                } else if lost >= bars.hit {
                    0.5 + (lost / 0.5).min(1.0) * 0.5
                } else if bot.vigil.is_some() {
                    0.6
                } else if unwatched {
                    0.35
                } else {
                    0.0
                };
                read.weigh(Utility::Knight, THREATENED, strength, &bars, !standing && !raided);
            }
        }

        // Its teammate far off in a fight: the Lifeline.
        if LIFELINE_TO_A_FAR_FIGHT {
            if !mate.in_play || (!mate.alive && !standing) {
                read.never(Utility::Grip);
            } else if mate.alive {
                let at = mate.at.xz();
                let far = at.distance(here);
                let fighting = foes.iter().any(|foe| foe.xz().distance(at) < 12.0) || (mate.health < 0.7 && foes.iter().any(|foe| foe.xz().distance(at) < 25.0));
                let raiding = others.iter().any(|&victim| ashore(at, victim as u8)) || mate_bot.is_some_and(|them| matches!(them.goal, Goal::Raid(_)));
                let defending = ashore(at, team) && !ashore(here, team) && foes.iter().any(|foe| ashore(foe.xz(), team));
                let busy = fighting || raiding || defending;
                let strength = if busy { ((far - 0.5 * bars.far) / bars.far).clamp(0.0, 1.0) } else { 0.0 };
                // (Weighed down too with the teammate near and at peace, for
                // the first hundred games a map: a Lifeline is for a moment
                // to come, which that says nothing of, and on Mars it was
                // bought half as often and used as often as bought;
                // `LIFELINE_DOWN_AT_PEACE`, off.)
                let at_peace = LIFELINE_DOWN_AT_PEACE && !busy && far < bars.far;
                read.weigh(Utility::Grip, FAR_FIGHT, strength, &bars, at_peace);
            }
        }

        // One keen on a fight in a game of fights: the Sleep Dart, the
        // Ground Slam, the Giant Potion.
        if FIGHTS_FOR_THE_FIGHT_KEEN {
            let keen = 0.45 * bot.temper.pvp + 0.35 * bot.persona.hunts.clamp(0.0, 1.0) + 0.2 * daring(bot.temper.bold);
            let keen = ((keen - 0.35) / 0.45).clamp(0.0, 1.0);
            let heat = (2.0 * self.black_fights.a_minute(now) / bars.a_minute - 1.0).clamp(0.0, 1.0);
            for kind in [Utility::Dart, Utility::Slam, Utility::Giant] {
                read.weigh(kind, FIGHTS, keen * heat, &bars, false);
            }
        }

        // Long bridges of other teams' about, or an anchor to drive to: the
        // RC Bomb.
        if RC_FOR_BRIDGES_AND_ANCHORS {
            let long = nav
                .bridges()
                .filter(|&(by, metres, middle)| arena_team(usize::from(by)) != team && metres >= bars.long && middle.distance(here) < BRIDGES_ABOUT)
                .count();
            let from = nav.heart(Region::Team(team));
            let reach = others.iter().any(|&victim| {
                let theirs = nav.heart(Region::Team(victim as u8));
                view.anchors[victim] > 0.0 && (nav.connected(here, theirs) || nav.connected(from, theirs))
            });
            let strength = (long as f32 / 2.0).min(1.0).max(if reach { 0.35 } else { 0.0 });
            read.weigh(Utility::RcBomb, BRIDGES, strength, &bars, long == 0 && !reach);
        }

        // A raid wanting company: the Graveyard.
        if GRAVEYARD_FOR_COMPANY {
            let soon = match bot.goal {
                Goal::Raid(_) => 1.0,
                _ if bot.role == Role::Runner && now >= bot.raids_from - bars.lead => 0.8,
                _ if bot.out && now >= bot.keeper_from - bars.lead => 0.5,
                _ => 0.0,
            };
            let along = mate_bot.is_some_and(|them| match (bot.goal, them.goal) {
                (Goal::Raid(mine), Goal::Raid(theirs)) => mine == theirs,
                (_, Goal::Raid(_)) => true,
                _ => false,
            });
            let alone = !mate.in_play || !mate.alive;
            let both_home = match bot.goal {
                Goal::Raid(victim) => {
                    let victim = usize::from(victim) % ARENA_TEAMS;
                    (0..ARENA_SEATS)
                        .filter(|&other| usize::from(arena_team(other)) == victim)
                        .filter(|&other| seen(other).alive && ashore(seen(other).at.xz(), victim as u8))
                        .count()
                        >= 2
                }
                _ => false,
            };
            let company: f32 = if along { 0.2 } else if alone { 1.0 } else { 0.8 };
            let company = (company + if both_home { 0.3 } else { 0.0 }).min(1.0);
            let anchors = others.iter().any(|&victim| view.anchors[victim] > 0.0);
            read.weigh(Utility::Graveyard, COMPANY, if anchors { soon * company } else { 0.0 }, &bars, false);
        }

        // The end coming: the fight's things more, the Knight less.
        if FIGHTS_AS_THE_END_COMES {
            let ramp = ((now - bars.late) / (ANCHORS_BREAK - bars.late).max(1.0)).clamp(0.0, 1.0);
            if ramp > 0.0 {
                for kind in [Utility::Dart, Utility::Slam, Utility::Giant] {
                    read.weigh(kind, THE_END, ramp, &bars, false);
                }
                read.weight[place(Utility::Knight)] *= 1.0 - ramp * (1.0 - bars.down);
            }
        }
        read
    }

    /// Counts a wish's weighing ([`Counts`]): what it weighed down and
    /// ruled out.
    pub(super) fn weighed(&mut self, read: &Reading) {
        for (place, weight) in read.weight.iter().enumerate() {
            if *weight <= 0.0 {
                self.black_tally.situations.ruled_out[place] += 1;
            } else if *weight < 0.99 {
                self.black_tally.situations.weighed_down[place] += 1;
            }
        }
    }

    /// The bot means to buy `kind` for `why` ([`Reading::why`]): kept in
    /// mind, and counted.
    pub(in crate::bots) fn wished(&mut self, bot: &mut Bot, kind: Utility, why: Option<u8>) {
        let place = place(kind);
        bot.black.situations.why[place] = why;
        self.black_tally.situations.wished[why.map_or(LEANINGS, usize::from)][place] += 1;
    }

    /// Someone of the computer's has bought `ware`: counted by why it
    /// meant to ([`Counts::bought`]).
    pub(in crate::bots) fn situations_bought(&mut self, seat: usize, ware: Ware) {
        let Ware::Utility(kind) = ware else {
            return;
        };
        if !kind.black() {
            return;
        }
        let Some(bot) = self.bots.get(seat).and_then(Option::as_ref) else {
            return;
        };
        let place = place(kind);
        let row = bot.black.situations.why[place].map_or(LEANINGS, usize::from);
        self.black_tally.situations.bought[row][place] += 1;
    }

    /// Gone far enough from the stall, it may make up its mind there
    /// again the next time it comes.
    pub(in crate::bots) fn leave_the_stall(bot: &mut Bot, view: &View) {
        if bot.black.situations.visit && bot.body.at.xz().distance(view.nav.layout().black_market) > LEFT_THE_STALL {
            bot.black.situations.visit = false;
        }
    }

    /// At the stall's stand to buy `ware`, once a visit (the shop goal's,
    /// `Goal::Shop`, before it looks the stall over): it makes up its mind afresh, its bars thrown
    /// again, among what it could buy there and then (sold, leaned to, not
    /// ruled out, with a button for it and paid for), what it came for
    /// held to by its own throw ([`STAYS`]) and anything else only if the
    /// game calls for it now. What it picks, it buys first: in the place in
    /// its wish of what it came for, which goes after it if it was there
    /// already, and is put out of mind if not. Nothing, and it buys what it
    /// came for. With [`CHANGES_ITS_MIND_AT_THE_STALL`] off, always that.
    pub(in crate::bots) fn at_the_stall(&mut self, bot: &mut Bot, view: &View, ware: Ware) -> Ware {
        if !CHANGES_ITS_MIND_AT_THE_STALL || !ANY || bot.black.situations.visit {
            return ware;
        }
        let (Ware::Utility(came_for), Some(stock)) = (ware, view.stock) else {
            return ware;
        };
        let Some(came) = bot.black.wish.iter().position(|(kind, _)| *kind == came_for) else {
            return ware;
        };
        bot.black.situations.visit = true;
        self.black_tally.situations.at_the_stall += 1;
        self.throw_bars(bot);
        let read = self.reading(bot, view);
        let Some(bars) = bot.black.situations.bars else {
            return ware;
        };
        let seat = bot.seat;
        let kit = view.outfits.kit(seat);
        let team = view.outfits.team(seat);
        let purse = view.purses.get(seat).copied().unwrap_or_default();
        let keeps = stall::keeps_now(bot, view);
        let leanings = &bot.persona.carries[9..];
        let wish = &bot.black.wish;
        let open: Vec<(Utility, f32)> = stock
            .iter()
            .copied()
            .filter(|kind| joined(*kind) && *kind != Utility::LuckyBox && kit.slot_for(*kind).is_some())
            .filter(|kind| *kind == came_for || read.why(*kind).is_some())
            .filter(|kind| wish.iter().find(|(wished, _)| wished == kind).is_none_or(|(_, many)| kit.held(*kind) < *many))
            .filter(|kind| {
                price(Ware::Utility(*kind), &kit, &team).is_some_and(|(item, cost)| {
                    let keeps = if item == Item::Amethyst { keeps } else { 0 };
                    purse[item.index()] >= cost.saturating_add(keeps)
                })
            })
            .map(|kind| (kind, leanings[place(kind)] * read.weight[place(kind)] * if kind == came_for { bars.stays } else { 1.0 }))
            .filter(|(_, odds)| *odds > 0.0)
            .collect();
        if open.len() < 2 || !open.iter().any(|(kind, _)| *kind == came_for) {
            return ware;
        }
        let dice = &mut self.situation_dice;
        let mut left = dice.roll() * open.iter().map(|(_, odds)| odds).sum::<f32>();
        let (chosen, _) = *open
            .iter()
            .find(|(_, odds)| {
                left -= odds;
                left < 0.0
            })
            .unwrap_or(&open[open.len() - 1]);
        if chosen == came_for {
            return ware;
        }
        let leaning = leanings[place(chosen)];
        match bot.black.wish.iter().position(|(kind, _)| *kind == chosen) {
            Some(later) => bot.black.wish.swap(came, later),
            None => {
                let many = match chosen {
                    Utility::Dart => 1 + (dice.roll() * leaning * 4.0) as u8,
                    Utility::Slam | Utility::Emp | Utility::Grip if dice.roll() < leaning => 2,
                    _ => 1,
                }
                .min(crate::bridge_wars::most_held(chosen).max(1));
                bot.black.wish[came] = (chosen, many);
            }
        }
        self.black_tally.situations.changed += 1;
        self.black_tally.situations.changed_to[place(chosen)] += 1;
        self.wished(bot, chosen, read.why(chosen));
        bot.set_goal(Goal::Shop(Ware::Utility(chosen)), view.elapsed);
        Ware::Utility(chosen)
    }

    /// How much keener on going to the stall to buy `ware` the bot is for
    /// the game as it stands: by how strongly a case calls for it
    /// ([`KEENER_WHEN_CALLED_FOR`]) and how near the anchors' break is, from
    /// its own time ([`SPENDS_BEFORE_THE_END`]), each by its own throw. No
    /// dice.
    pub(in crate::bots) fn situation_urge(&mut self, bot: &Bot, view: &View, ware: Ware) -> f32 {
        let (Ware::Utility(kind), Some(bars)) = (ware, bot.black.situations.bars) else {
            return 0.0;
        };
        let mut urge = 0.0;
        if KEENER_WHEN_CALLED_FOR {
            let called = self.reading(bot, view).called[place(kind)];
            if called > 0.0 {
                urge += bars.keen * called;
                self.black_tally.situations.keener += 1;
            }
        }
        if SPENDS_BEFORE_THE_END {
            let ramp = ((view.elapsed - bars.late) / (ANCHORS_BREAK - bars.late).max(1.0)).clamp(0.0, 1.0);
            if ramp > 0.0 {
                urge += bars.late_keen * ramp;
                self.black_tally.situations.late += 1;
            }
        }
        urge
    }
}
