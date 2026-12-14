//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the EMP, the Graveyard, the Knight and the Life Grip: when one of the computer's players uses each
//! (`docs/bridge-wars.md`, the entry of that day). Whatever this part adds
//! to the brain is here: its numbers, its helpers, and what a bot keeps in
//! mind for it ([`State`]).
//!
//! His words for it, whole:
//!
//! > - for emp: use it before raiding someones base to disable their
//! >   sentries/anchor lasers, or where there is a lot of sentries anywhere
//! >   on the map like more than 2, and u are unavailable to break them
//! >   directly cuz of another person in the area.
//! > - for graveyard: use it both defensively and offensively, defensively
//! >   when someone raiding ur base or they chasing u when ur low hp, or
//! >   offensively when u raid a base u can summon it at the center of their
//! >   island, or even offensively just anywhere in the map when ur fighting
//! >   and ur mid to high hp.
//! > - for knight: use it both defensively and offensively, usually before u
//! >   fight or during the fight, not before u go to a sapphire island to
//! >   just collect resource, use both in raids or just normal pvp, or even
//! >   defensively when someone raid u, but u should try to not waste it
//! >   once u activated it so engage in fight while its active, unless ur
//! >   low hp.
//! > - for life grip: use it when ur in a fight and u want teammate support
//! >   to fight the battle, or use it when u are the only defender in ur base
//! >   and there is an invader and u need help to neutralize the enemy raider
//! >   and ur in ur base, or use it offensively too to bring ur teammate to go
//! >   on the raid with u.
//!
//! Each of his cases is a moment the bot knows it is in, and a rate for it
//! by who the bot is and how well it plays, thrown against each frame, as
//! everything of the Black Market's is (`black.rs`'s head): the same moment
//! taken sooner by one, later by another, now and then not at all.

#[allow(unused_imports)]
use super::super::*;
#[allow(unused_imports)]
use super::*;

use crate::bridge_wars::black::knight::KNIGHT_SECS;

/// Which of the four a use is of, for [`State::last`] and [`Counts`].
pub(super) const EMP: usize = 0;
pub(super) const GRAVEYARD: usize = 1;
pub(super) const KNIGHT: usize = 2;
pub(super) const GRIP: usize = 3;

/// Why a bot pressed its EMP, case by case of Hajun's words
/// ([`Counts::emp`]): coming up to an island it raids, with their sentries
/// or their anchor's laser for the ring; three or more sentries of another
/// team's about it with someone of theirs there, so that it cannot break
/// them one by one; anything else of another team's in its ring (the
/// first session's: a sentry, a laser, a trap it saw, their blindness
/// trap); and a slip, nothing in the ring at all.
pub const EMP_CASES: [&str; 4] = ["before a raid", "many sentries", "something in its ring", "a slip"];
/// Why a bot threw its Graveyard ([`Counts::graveyard`]): someone raiding
/// its base (on its island, at its anchor, or coming ashore over a
/// bridge); someone after it with it hurt; on a raid, by their anchor or
/// pad; in a fight anywhere, whole enough; and a slip, with nobody in the
/// zombies' sight.
pub const GRAVEYARD_CASES: [&str; 5] = ["its base raided", "chased and hurt", "raiding", "in a fight", "a slip"];
/// Why a bot called its Knight ([`Counts::knight`]): on a raid; in a fight
/// or going to one (hunting, seeing someone off, someone on it); at home
/// with a raider; hurt with someone on it; the careful, alone far from
/// home; and a slip, nobody about.
pub const KNIGHT_CASES: [&str; 6] = ["on a raid", "in a fight", "at home with a raider", "hurt", "alone far from home", "a slip"];
/// Why a bot pulled its teammate to it with the Life Grip
/// ([`Counts::grip`]): falling into the void; lying flat or held among
/// another team (the first session's saves); laid on the road by a bus;
/// to it in its fight, for support; home, it the only defender there with
/// an invader; to a raid it is going in on; and a slip, a teammate in no
/// trouble and nothing for them to do.
pub const GRIP_CASES: [&str; 7] = ["falling", "in trouble", "on the road", "to its fight", "home to defend", "to a raid", "a slip"];

/// Whether each of his cases of 2026-12-14 is on (each one's own switch;
/// off, that case is as it was before that day, or not there):
///
/// * the EMP pressed coming up to an island it raids, with their sentries
///   or their anchor's laser for the ring ("use it before raiding someones
///   base to disable their sentries/anchor lasers");
/// * the EMP pressed among three or more sentries of another team's with
///   someone of theirs about ("where there is a lot of sentries anywhere on
///   the map like more than 2, and u are unavailable to break them
///   directly cuz of another person in the area"), and less readily by one
///   or two it could break by hand with nobody about (mine);
pub(super) const EMP_BEFORE_A_RAID: bool = true;
pub(super) const EMP_AMONG_SENTRIES: bool = true;
/// * the Graveyard thrown at whoever raids its base, at them and not
///   beside its anchor ("defensively when someone raiding ur base"); in a
///   fight anywhere only with half its health or so ("anywhere in the map
///   when ur fighting and ur mid to high hp");
pub(super) const GRAVEYARD_AT_RAIDERS: bool = true;
pub(super) const GRAVEYARD_WHOLE_IN_A_FIGHT: bool = true;
/// * the Knight never called for a trip for resources with nobody to
///   fight ("not before u go to a sapphire island to just collect
///   resource"); and, called, its owner looking for the fight while it
///   lives and it is not hurt ("u should try to not waste it once u
///   activated it so engage in fight while its active, unless ur low hp",
///   [`Squad::summons_offers`]);
pub(super) const KNIGHT_NOT_FOR_RESOURCES: bool = true;
pub(super) const KNIGHT_NOT_WASTED: bool = true;
/// * the Life Grip pulling its teammate to its fight, home to it the only
///   defender, and to a raid it is going in on ("use it when ur in a fight
///   and u want teammate support to fight the battle, or use it when u are
///   the only defender in ur base and there is an invader ... or use it
///   offensively too to bring ur teammate to go on the raid with u").
pub(super) const GRIP_TO_ITS_FIGHT: bool = true;
pub(super) const GRIP_HOME: bool = true;
pub(super) const GRIP_TO_A_RAID: bool = true;

/// How much further than its ring the nearest of their sentries and
/// their anchor's laser may be, in metres, for a bot coming up to an
/// island it raids to press its EMP: thrown between these once a life.
/// Its ring goes with it 8 s and what it reaches is off 13 s from the
/// press, so pressed this far out it reaches them a second or two later,
/// before their laser's 10 m does it (the brief's: "not from the far end of
/// the bridge, not after it has been shot twice"). Mine.
const EMP_LEAD: (f32, f32) = (5.0, 22.0);
/// How many sentries of another team's in its ring a bot counts as "a
/// lot", thrown about these once a life (Hajun: "like more than 2"): three
/// for about five bots in six, four for the rest, two for none. Mine.
/// (2.4 to 3.6 until the checker's mend of 2026-12-14: about the middle,
/// 3.0, so that half the bots wanted four, where this said three for
/// most.)
const EMP_MANY: (f32, f32) = (2.2, 3.4);
/// How far from the sentries in its ring, or from itself, someone of
/// theirs is "in the area", so that it cannot break them one by one, in
/// metres. Mine.
pub(super) const EMP_AREA: f32 = 16.0;
/// What share of the rate of pressing an EMP by something in its ring is
/// left when that is a sentry or two it could break by hand, with nobody
/// of theirs about (mine: a good player punches them, and keeps the ring).
pub(super) const EMP_BY_HAND: f32 = 0.35;
/// And what share is left when it is fewer sentries than it counts "a lot"
/// with someone of theirs about, and nothing else, off a raid: not one of
/// Hajun's two, so the less ready (mine), and one more of them coming into
/// the ring as it goes may make it his.
pub(super) const EMP_A_FEW: f32 = 0.5;
/// How much of its own ring must be left, in seconds, for a bot not to
/// press its EMP again (what its ring reaches is off already), thrown
/// between these once a life. Mine.
const EMP_AGAIN: (f32, f32) = (0.3, 2.5);
/// How readily, so often a second at the most, a bot presses its EMP
/// coming up to the island it raids, and among a lot of sentries with
/// someone of theirs about ([`Squad::emp`]'s two of 2026-12-14), before how
/// well it reads a game leans it. Mine: as ready as the first session's by
/// two or three things in its ring, for it has a moment to do it in.
pub(super) const EMP_KEEN: [f32; 2] = [2.5, 3.0];
/// How much the readier to raid a team with something for its ring a bot
/// that holds an EMP is, for each such thing up to three
/// ([`Squad::emp_pays`]). Mine.
pub(super) const EMP_PAYS: f32 = 0.15;
/// The share of its health from which a bot counts itself "mid to high
/// hp" for a Graveyard in a fight, thrown between these once a life.
/// Mine.
const GRAVEYARD_MID: (f32, f32) = (0.35, 0.55);
/// How readily, so often a second at the most, a bot throws its
/// Graveyard at whoever raids its base, on a raid, and in a fight
/// anywhere ([`Squad::graveyard`] since 2026-12-14), before who it is
/// leans it. Mine (the first session's were 1.0 beside its anchor, 0.8 on
/// a raid and 0.3 in a fight, with 6 games in 10 that came by one throwing
/// it).
pub(super) const GRAVEYARD_KEEN: [f32; 3] = [1.6, 1.0, 0.8];
/// How far a bot whose Knight lives goes after someone of another team it
/// sees, in metres, thrown between these once a life. Mine.
const KNIGHT_CHASE: (f32, f32) = (28.0, 55.0);
/// How readily, so often a second at the most, a bot calls its Knight on
/// a raid, at home with someone of another team's on its island, going to
/// a fight (hunting, seeing someone off), and in a fight wherever it is
/// ([`Squad::knight`] since 2026-12-14), before who it is leans it. Mine
/// (the first session's: 0.6, none, 0.5 and 0.3).
pub(super) const KNIGHT_KEEN: [f32; 4] = [0.8, 0.9, 0.8, 0.6];
/// How far off its teammate must be for a bot to pull them to its fight,
/// in metres (nearer, they come of themselves); what share of their
/// health they must have to be pulled into one, or to a raid; and how
/// long after it steps ashore on a raid it pulls them, in seconds: each
/// thrown between these once a life. Mine.
const GRIP_FAR: (f32, f32) = (10.0, 26.0);
const GRIP_HALE: (f32, f32) = (0.45, 0.75);
const GRIP_RAID_AFTER: (f32, f32) = (0.3, 4.0);
/// How readily, so often a second at the most, a bot pulls its teammate
/// to its fight, home to it, and to a raid ([`Squad::grip`]'s three of
/// 2026-12-14), before what leans each (how well it reads a game, how
/// many of the other teams wait where they would come down). Mine: about
/// the readiness of a save of a teammate in trouble (1.2), home the
/// readiest.
pub(super) const GRIP_KEEN: [f32; 3] = [0.8, 2.0, 1.6];
/// For how long after it pulls them to a raid is the time, in seconds,
/// past the moment thrown ([`GRIP_RAID_AFTER`]). Mine.
pub(super) const GRIP_RAID_FOR: f32 = 12.0;

/// A bot's own numbers for this part, thrown once a life the first time
/// any is wanted ([`Squad::summons_numbers`]): one bot's "a lot of
/// sentries" is another's "a few".
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Numbers {
    pub(super) emp_lead: f32,
    pub(super) emp_many: f32,
    pub(super) emp_again: f32,
    pub(super) mid: f32,
    pub(super) chase: f32,
    pub(super) grip_far: f32,
    pub(super) grip_hale: f32,
    pub(super) grip_after: f32,
}

/// What a bot keeps in mind for this part.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    /// The last use of each of the four it asked for this life, in
    /// [`EMP`], [`GRAVEYARD`], [`KNIGHT`], [`GRIP`]'s order: why (an index
    /// of that thing's `*_CASES`) and when. For measuring what came of
    /// each, by whole games ([`Squad::summons_case`]).
    pub(super) last: [Option<(u8, f32)>; 4],
    /// Its numbers for this part, once thrown.
    numbers: Option<Numbers>,
}

/// How a pull of a bot's teammate to where it stands looks to it this
/// frame ([`Squad::grip`]'s new cases): whether it is in a fight itself;
/// whether the teammate is, or is at another team's standing anchor;
/// whether there is a raider on its own island; whether the teammate is on
/// their own island; and how many of the other teams stand by where they
/// would come down.
pub(super) struct Pull {
    pub(super) fights: bool,
    pub(super) mate_fights: bool,
    pub(super) mate_at_an_anchor: bool,
    pub(super) raided: bool,
    pub(super) mate_home: bool,
    pub(super) waiting: usize,
}

impl Pull {
    pub(super) fn of(bot: &Bot, view: &View, facts: &Facts, mate: Vec3, front: Vec2) -> Self {
        let nav = view.nav;
        let layout = nav.layout();
        let team = arena_team(bot.seat);
        let mine = usize::from(team) % ARENA_TEAMS;
        let there = mate.xz();
        let home = Region::Team(team);
        let on_land = |at: Vec3| nav.grid().region(at.xz()) == Some(home) && !nav.on_plank(at.xz()) && at.y > -1.0;
        Self {
            fights: facts.about(bot.body.at.xz(), 8.0) > 0,
            mate_fights: facts.about(there, 10.0) > 0,
            mate_at_an_anchor: (0..ARENA_TEAMS).any(|other| other != mine && view.anchors[other] > 0.0 && layout.anchors[other].distance(there) < 4.5),
            raided: facts.foes.iter().any(|(_, at)| on_land(*at) || (view.anchors[mine] > 0.0 && at.xz().distance(layout.anchors[mine]) < 12.0)),
            mate_home: nav.grid().region(there) == Some(home),
            waiting: facts.about(front, 6.0),
        }
    }
}

/// Where a Graveyard is thrown at someone standing at `foe`, from a bot at
/// `here` (since 2026-12-14): on them, or, nearer than a throw comes down,
/// just past them on the same line, so that its ring takes them in; at the
/// furthest a throw goes toward one a little further off (its zombies see
/// 14 m). None for one further than that.
pub(super) fn graveyard_at(here: Vec2, foe: Vec2) -> Option<Vec2> {
    let off = foe - here;
    let far = off.length();
    let way = off.normalize_or(Vec2::X);
    if far > DYNAMITE_FURTHEST + 3.0 {
        return None;
    }
    Some(here + way * far.clamp(DYNAMITE_NEAREST + 0.5, DYNAMITE_FURTHEST - 0.3))
}

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// ([`Squad::summons_tally`]): counts the brain alone can make (why it did a
/// thing), the game's own tally having the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// How many times one asked to use each of the four, by why: each an
    /// index of its `*_CASES`.
    pub emp: [u32; 4],
    pub graveyard: [u32; 5],
    pub knight: [u32; 6],
    pub grip: [u32; 7],
}

impl Squad {
    /// What they have done in this part so far ([`Counts`]).
    pub fn summons_tally(&self) -> Counts {
        self.black_tally.summons
    }

    /// What each of the reasons a bot uses `kind` for is called (one of the
    /// four's `*_CASES`; none for anything else), by the index
    /// [`Squad::summons_case`] and [`Counts`] go by.
    pub fn summons_cases(kind: Utility) -> &'static [&'static str] {
        match kind {
            Utility::Emp => &EMP_CASES,
            Utility::Graveyard => &GRAVEYARD_CASES,
            Utility::Knight => &KNIGHT_CASES,
            Utility::Grip => &GRIP_CASES,
            _ => &[],
        }
    }

    /// Why the computer's player in `seat` last asked to use `kind` (one of
    /// the EMP, the Graveyard, the Knight and the Life Grip) this life, an
    /// index of that thing's `*_CASES`, and when: for the whole games'
    /// tally, to put what came of a use down to why it was made.
    pub fn summons_case(&self, seat: usize, kind: Utility) -> Option<(u8, f32)> {
        let thing = match kind {
            Utility::Emp => EMP,
            Utility::Graveyard => GRAVEYARD,
            Utility::Knight => KNIGHT,
            Utility::Grip => GRIP,
            _ => return None,
        };
        self.bot(seat)?.black.summons.last[thing]
    }

    /// A use of `thing` asked for `case`, at `now`: kept in the bot's mind
    /// and counted.
    pub(super) fn noted(&mut self, bot: &mut Bot, thing: usize, case: usize, now: f32) {
        bot.black.summons.last[thing] = Some((case as u8, now));
        let counts = &mut self.black_tally.summons;
        let row: &mut [u32] = match thing {
            EMP => &mut counts.emp,
            GRAVEYARD => &mut counts.graveyard,
            KNIGHT => &mut counts.knight,
            _ => &mut counts.grip,
        };
        if let Some(count) = row.get_mut(case) {
            *count += 1;
        }
    }

    /// The bot's own numbers for this part, thrown the first time any is
    /// wanted in a life ([`Numbers`]).
    pub(super) fn summons_numbers(&mut self, bot: &mut Bot) -> Numbers {
        if let Some(numbers) = bot.black.summons.numbers {
            return numbers;
        }
        let dice = &mut self.black_dice;
        let numbers = Numbers {
            emp_lead: dice.around(EMP_LEAD.0, EMP_LEAD.1),
            emp_many: dice.around(EMP_MANY.0, EMP_MANY.1),
            emp_again: dice.around(EMP_AGAIN.0, EMP_AGAIN.1),
            mid: dice.around(GRAVEYARD_MID.0, GRAVEYARD_MID.1),
            // (The bolder, the further.)
            chase: dice.around(KNIGHT_CHASE.0, KNIGHT_CHASE.1) * (0.8 + 0.4 * daring(bot.temper.bold)),
            grip_far: dice.around(GRIP_FAR.0, GRIP_FAR.1),
            grip_hale: dice.around(GRIP_HALE.0, GRIP_HALE.1),
            grip_after: dice.around(GRIP_RAID_AFTER.0, GRIP_RAID_AFTER.1),
        };
        bot.black.summons.numbers = Some(numbers);
        numbers
    }

    /// What this part would have `bot` do, offered to its slow layer with
    /// everything else it might ([`Squad::think`]).
    ///
    /// **Its Knight not wasted** (Hajun, 2026-12-14: "u should try to not
    /// waste it once u activated it so engage in fight while its active,
    /// unless ur low hp"): while its Knight lives and it is not hurt, a bot
    /// goes after whoever of another team it sees and can get at within
    /// how far it would go ([`Numbers::chase`]), as it does once the anchors
    /// are gone ([`Goal::Hunt`]), over a pad, a shop or a bridge to lay,
    /// under getting away hurt and seeing someone off its own island; the
    /// keener the more it is one for a fight, the nearer they are, and the
    /// more of its Knight's minute is left. On a raid already it is at a
    /// fight, and is offered nothing. Hurt (under the share of its health
    /// it counts so, `Nerves::shy`, and a little), it may still get away.
    pub(in crate::bots) fn summons_offers(&mut self, bot: &mut Bot, view: &View, offers: &mut Vec<(f32, Goal)>) {
        if !KNIGHT_NOT_WASTED || matches!(bot.goal, Goal::Raid(_) | Goal::Retreat) {
            return;
        }
        let now = view.elapsed;
        let kit = view.outfits.kit(bot.seat);
        if !kit.knighted(now) {
            return;
        }
        // (No dice for a bot that has not called a Knight: its nerves were
        // thrown as it called it, and kept for its life.)
        let shy = bot.black.nerves.map_or(0.35, |nerves| nerves.shy);
        if view.seats[bot.seat].health < shy + 0.1 {
            return;
        }
        let numbers = self.summons_numbers(bot);
        let nav = view.nav;
        let here = bot.body.at.xz();
        let team = arena_team(bot.seat);
        let jump = Self::reach_of_a_jump(RUN_SPEED, bot.body.high);
        let nearest = view
            .seats
            .iter()
            .enumerate()
            .filter(|&(other, seen)| other < ARENA_SEATS && seen.alive && seen.in_play && !seen.unseen && arena_team(other) != team)
            .map(|(_, seen)| seen.at.xz().distance(here))
            .filter(|far| *far <= numbers.chase)
            .fold(f32::INFINITY, f32::min);
        if !nearest.is_finite() {
            return;
        }
        // (Only someone it can get at: the same as hunting goes by.)
        let gettable = view
            .seats
            .iter()
            .enumerate()
            .filter(|&(other, seen)| other < ARENA_SEATS && seen.alive && seen.in_play && !seen.unseen && arena_team(other) != team)
            .any(|(_, seen)| seen.at.xz().distance(here) <= numbers.chase && (nav.connected(here, seen.at.xz()) || nav.crossing(here, seen.at.xz(), jump).is_some()));
        if !gettable {
            return;
        }
        // (Not called off after a while, as a hunt before the anchors are
        // gone is: while its Knight lives it is not one of those hunts.
        // Mine. A hunt barred already, as one that got nowhere is for a
        // few seconds, stays barred: lifting it had bots on the town's map
        // at a bridge's broken end try again and again, 2026-12-14.)
        bot.hunt_until = bot.hunt_until.max(f32::from(kit.knight_until));
        let left = (f32::from(kit.knight_until) - now).clamp(0.0, KNIGHT_SECS) / KNIGHT_SECS;
        let score = 0.8 + 0.06 * bot.temper.pvp + 0.04 * left + 0.04 * (1.0 - nearest / numbers.chase).clamp(0.0, 1.0);
        offers.push((score, Goal::Hunt));
    }
}
