//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is dynamite and the fireball: which bridges are worth a stick, and what a fireball is thrown for
//! (`docs/bridge-wars.md`, the entry of that day). Whatever this part adds
//! to the brain is here: its numbers, its helpers, and what a bot keeps in
//! mind for it ([`State`]).
//!
//! His words, whole: "not black market but for dynamite: dont use it on
//! tiny bridges, cuz its so wasteful, use it on longer bridges, especially
//! bridges of other ppl's main island to the center island or the sapphire
//! to player island bridges, but only when u see an enemy on that bridge:
//! dont just use it even when noone is on the bridge", and "for fireball:
//! u can use it as engagement fight like now, but u could also use it
//! defensively when ur low hp and someone is chasing u, and especially more
//! if theyre chasing u on a bridge so u can fireball backwards at them so
//! the bridge behind u breaks or u can also use it offensively when raiding
//! a base, or use it at rc cars or multiple graveyard zombies".
//!
//! A stick of dynamite (`Squad::intend`, `Squad::worth_blowing`): **never at
//! a bridge with nobody of another team out on it that the bot sees, and
//! never at one shorter than its own least ([`LONG_ENOUGH`])**: "dont" is a
//! never. A long bridge of his two kinds is thrown at more readily than any
//! other long bridge ([`READY`]). The errands that cut a way with nobody on
//! it are turned off ([`UNMANNED_STICKS`]).
//!
//! A fireball ([`Squad::fire_case`]): as it engages, as it always was; and
//! now four more cases, each a rate thrown against each frame, by who the
//! bot is and how well it plays ([`FIRE_RATES`], [`Leanings`]): hurt and
//! chased, back at whoever is after it; chased over a bridge, back at the
//! planks between it and them; raiding a base, at whoever keeps it and at
//! its sentries; and at an RC car coming at it or its teammate, or at two
//! or more of a Graveyard's zombies together. **Never at planks it or its
//! teammate stands on** ([`Squad::spares`]), and never the way home of
//! its team unless that is what saves it, and then by a throw.

#[allow(unused_imports)]
use super::*;
use crate::bridge_wars::black::rc::RC_SPEED;
use crate::bridge_wars::units::UnitKind;
use crate::bridge_wars::{BLAST_RADIUS, FIREBALL_AHEAD, FIREBALL_HEIGHT, FIREBALL_PLANKS, FIREBALL_REACH, FIREBALL_SPEED};

/// Whether a stick of dynamite is ever thrown at a bridge with nobody on
/// it, to leave a team no way over: the errand that goes out to another
/// team's way and cuts it where it leaves the middle ([`Squad::way_to_cut`]
/// and its offer in `think`), one out looking about that cuts a bridge it
/// has come to the end of ([`Squad::cut_off`]), and one on a raid that burns
/// the bridge home of the people whose anchor it is at
/// ([`Squad::burn_behind`]). Off since 2026-12-14 (Hajun: "only when u see
/// an enemy on that bridge: dont just use it even when noone is on the
/// bridge"); the three stay in the code, "remove" meaning turn off. Until
/// then nine sticks in ten went so, on bridges nobody was on.
pub(super) const UNMANNED_STICKS: bool = false;

/// Whether a stick is thrown only at a bridge with someone of another team
/// out on it, over no land, that the bot sees as it throws (since
/// 2026-12-14, Hajun: "but only when u see an enemy on that bridge"): a
/// never, whatever else it is thrown for ([`Squad::worth_blowing`]).
pub(super) const ONLY_AT_SOMEONE: bool = true;

/// Whether a stick is thrown only at a bridge as long as the bot's own
/// least ([`LONG_ENOUGH`]), counted as the metres of every plank that would
/// come down with it, the blast's and the falling's after (since
/// 2026-12-14, Hajun: "dont use it on tiny bridges, cuz its so wasteful,
/// use it on longer bridges"): a never.
pub(super) const LONG_BRIDGES_ONLY: bool = true;

/// The least metres of planks a bridge has to come to for a bot to throw
/// a stick at it, thrown for each bot each life between these two, mostly
/// about the middle, a little less for those who like to see people fall
/// and for schemers and a little more for the careful
/// ([`Squad::long_enough`]). The 22 to 38 are mine (the integrator's
/// proposal, kept): the short ways, a stone step's 14 m, the 21.6 m in to
/// the island in the void, a hole mended, a landing's hop on Mars, are
/// left alone by everyone, the middling ones (the middle to a smaller
/// island on Mars, 25 m) by most, and a team's way to the middle, 44 m on
/// the town's map and 48 on Mars, by nobody.
pub(super) const LONG_ENOUGH: (f32, f32) = (22.0, 38.0);

/// Whether a long bridge of Hajun's two kinds is thrown at more readily
/// than any other long bridge (since 2026-12-14, Hajun: "especially bridges
/// of other ppl's main island to the center island or the sapphire to
/// player island bridges"): with it off, every long bridge with someone on
/// it is thrown at as soon as the bot would, as before. With it on, too, a
/// bot on a smaller island thinks twice of a bridge off it only if the
/// bridge is its way home ([`Going::strands`]; until then of any bridge
/// off land not its own nor the middle, which kept it from his second
/// kind). Mine.
pub(super) const READIER_FOR_HIS_TWO: bool = true;

/// How ready a bot is to throw at a long bridge with someone of another
/// team on it, as odds each time it would: one of his two kinds, and any
/// other, about these, a little more for those who like to see people
/// fall, for schemers and for the better players ([`Squad::readiness`]).
/// Having thought better of it, it thinks again a few seconds on. A way
/// two other teams fight over is worth less to cut. Mine.
pub(super) const READY: [f32; 2] = [0.85, 0.35];

/// How far ahead of an end of a bridge out over the void the land it heads
/// for is looked for, in metres ([`Going::lands_of`]): a team's way to the
/// middle is 44 to 51 m on the town's map and 48 on Mars. Mine.
pub(super) const HEADS_FOR: f32 = 60.0;

/// How much likelier than not a bot is to throw a stick at its own
/// island's bridge with someone of another team coming over it, when it
/// would have before ([`Squad::worth_blowing`]): a long bridge, not of his
/// two kinds, all the same, so less ready than for those. Mine, with
/// [`READIER_FOR_HIS_TWO`].
pub(super) const OWN_ISLAND: f32 = 0.55;

/// Whether a bot waits, to throw its stick, for someone of another team
/// to be out on the bridge far enough from the land at either end of it
/// that the fall would take them with it ([`Squad::far_enough_out`]):
/// thrown at someone a step from the shore, it leaves them ashore and the
/// bridge gone, a stick all but wasted (Hajun: "cuz its so wasteful"). How
/// far is thrown each time it looks, between [`FAR_OUT`]'s two, the
/// better players waiting a little longer. Mine.
pub(super) const WAITS_FOR_THEM: bool = true;
pub(super) const FAR_OUT: (f32, f32) = (2.0, 6.5);

/// Whether a fireball is thrown back at whoever is after the bot, hurt
/// (since 2026-12-14, Hajun: "u could also use it defensively when ur low
/// hp and someone is chasing u").
pub(super) const FIRE_CHASED: bool = true;

/// Whether, hurt and chased over a bridge, it throws back at the planks
/// between it and whoever is after it, so that the bridge behind it
/// breaks ("and especially more if theyre chasing u on a bridge so u can
/// fireball backwards at them so the bridge behind u breaks"): a hole of 5
/// m round where the ball bursts, which nobody jumps without a leap potion.
pub(super) const FIRE_BRIDGE: bool = true;

/// Whether, raiding a base, it throws at whoever keeps it and at a sentry
/// of theirs, as it comes ashore ("or u can also use it offensively when
/// raiding a base").
pub(super) const FIRE_RAID: bool = true;
/// And, raiding a base, at a Knight that guards it on their island (since
/// later on 2026-12-15, mine, the Knight guarding its owner's anchor since
/// then: `bridge_wars::black::knight::GUARDS`), as at a sentry of theirs.
pub(super) const FIRE_GUARDS: bool = true;

/// Whether it throws at an RC car of another team's coming at it or its
/// teammate ("or use it at rc cars").
pub(super) const FIRE_CARS: bool = true;

/// Whether it throws at two or more of another team's Graveyard zombies
/// together, which one blast reaches ("or multiple graveyard zombies").
/// Since 2026-12-15, the zombies going a minute after their throw
/// (`black::graveyard::GHOULS_GO`), never at those that flicker, about to
/// go of themselves ([`GHOULS_NEARLY_GONE`], mine: a person seeing them
/// flicker spends no fireball on them).
pub(super) const FIRE_GHOULS: bool = true;
/// Whether a zombie in its last [`crate::bridge_wars::black::graveyard::FLICKER_SECS`]
/// is left alone by [`FIRE_GHOULS`] (since 2026-12-15).
pub(super) const GHOULS_NEARLY_GONE: bool = true;

/// How often a second a bot in each case throws, thrown against each frame
/// it is in it, as so many times its own leaning ([`Leanings::keen`]):
/// hurt and chased, chased over a bridge (the readiest: "especially
/// more"), raiding, at a car (which is on it in a second), and at zombies.
/// Mine.
pub(super) const FIRE_RATES: [f32; 5] = [1.5, 3.0, 1.0, 3.0, 1.5];

/// How long after any fireball of its own a bot throws again for one of the
/// cases of 2026-12-14, in seconds, thrown each time ([`Dice::around`]):
/// one thrown to engage waits as it always did ([`Skill::throw_every`]),
/// but one that saves its life does not wait six seconds for it. Mine.
pub(super) const FIRE_AGAIN: (f32, f32) = (1.0, 2.5);

/// How much faster than nothing someone has to be coming at a bot to be
/// after it, in metres a second: a walk's pace of a run's ten. Mine.
const CHASING: f32 = 2.0;

/// How near a fireball's way someone's middle has to be for it to burst on
/// them, in metres: its reach and a body's half-width
/// ([`crate::bridge_wars::Flight::meets`]).
const MEETS: f32 = FIREBALL_REACH + 0.45;

/// What a fireball is thrown for, by the case of Hajun's words it answers
/// (2026-12-14): its number in [`Counts::fireballs`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Fire {
    /// At whoever it fights or is about to, as it always was.
    Engage = 0,
    /// Hurt, back at whoever is after it.
    Chased = 1,
    /// Hurt and chased over a bridge, back at the planks between it and
    /// whoever is after it.
    Bridge = 2,
    /// Raiding a base: at whoever keeps it, or at a sentry of theirs.
    Raid = 3,
    /// At an RC car of another team's coming at it or its teammate.
    Car = 4,
    /// At two or more of a Graveyard's zombies of another team's together.
    Ghouls = 5,
}

/// Why a stick of dynamite was thrown: its number in [`Counts::sticks`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Why {
    /// At someone of another team out on a long bridge of the two kinds
    /// Hajun names: another team's island to the middle, or a smaller
    /// island to a team's island ([`Kind::named`]).
    Named = 0,
    /// At someone of another team out on another long bridge.
    Long = 1,
    /// At someone of another team coming over its own island's bridge.
    Ours = 2,
    /// At nobody: the bridge home of the people whose anchor it is at
    /// ([`Squad::burn_behind`]).
    Burnt = 3,
    /// At nobody: another team's way, gone out to or come to the end of
    /// ([`Squad::way_to_cut`], [`Squad::cut_off`]).
    Cut = 4,
}

/// Which bridge a stick would bring down, by the land its planks come
/// ashore on, as the team of whoever throws it sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    /// Another team's island to the middle (on Mars, to the landing before
    /// it, which is its way to the middle).
    TheirsToMiddle,
    /// A smaller island to another team's island.
    SapphireToTheirs,
    /// The middle to a smaller island (on Mars, over the landing with a
    /// rock on it).
    MiddleToSapphire,
    /// The ring to the island in the void or one of the stone steps round
    /// it, and the hops between them.
    InTheVoid,
    /// One that comes ashore on its own team's island.
    Ours,
    /// Anything else.
    Other,
}

impl Kind {
    /// What `lands` (the land a bridge's planks come ashore on) make of
    /// it, to someone of `team`.
    pub(super) fn of(lands: &[Region], team: u8) -> Kind {
        let any = |wanted: fn(&Region) -> bool| lands.iter().any(wanted);
        if lands.contains(&Region::Team(team)) {
            return Kind::Ours;
        }
        let theirs = lands.iter().any(|land| matches!(land, Region::Team(other) if *other != team));
        let middle = any(|land| matches!(land, Region::Middle | Region::Landing(_)));
        // (The volcano's rows of small islands, from a smaller island in
        // to the ring, are of the way between the two, every bridge of
        // them; since later on 2026-12-14. And the atoll's sandbars, on
        // the way from a team's island to a smaller island; since
        // 2026-12-17.)
        let sapphire = any(|land| matches!(land, Region::Sapphire(_) | Region::Chain(_) | Region::Bar(_)));
        if theirs && middle {
            Kind::TheirsToMiddle
        } else if theirs && sapphire {
            Kind::SapphireToTheirs
        } else if sapphire && any(|land| matches!(land, Region::Middle | Region::Stone(_) | Region::Chain(_))) {
            Kind::MiddleToSapphire
        } else if any(|land| matches!(land, Region::Core | Region::Step(_))) {
            Kind::InTheVoid
        } else {
            Kind::Other
        }
    }

    /// Whether it is one of the two kinds Hajun names (2026-12-14:
    /// "especially bridges of other ppl's main island to the center island
    /// or the sapphire to player island bridges").
    pub(super) fn named(self) -> bool {
        matches!(self, Kind::TheirsToMiddle | Kind::SapphireToTheirs)
    }
}

/// The bridge a blast `at`, reaching `radius`, would bring down
/// ([`Nav::would_blast`] and, for a stick, [`Nav::cascade`]): every plank
/// of it as its two rungs, how many metres of planks that is, and the land
/// they come ashore on, or head for ([`Going::lands_of`]). Nothing if it
/// would take no plank.
pub(super) struct Going {
    pub(super) planks: Vec<(Vec2, Vec2)>,
    pub(super) metres: f32,
    pub(super) lands: Vec<Region>,
}

impl Going {
    /// What a blast `at` reaching `radius` takes, and, if `falls`, the rest
    /// of the bridge that comes down after it, as a stick's does.
    pub(super) fn of(nav: &Nav, at: Vec2, radius: f32, falls: bool) -> Option<Going> {
        let taken = nav.would_blast(at, radius);
        if taken.is_empty() {
            return None;
        }
        let later = if falls { nav.cascade(&taken) } else { Vec::new() };
        let planks: Vec<(Vec2, Vec2)> = taken
            .iter()
            .copied()
            .chain(later.iter().map(|fall| fall.0))
            .filter_map(|(seat, chain, plank)| {
                let rungs = nav.rungs(seat, chain);
                Some((*rungs.get(usize::from(plank))?, *rungs.get(usize::from(plank) + 1)?))
            })
            .collect();
        let lands = Self::lands_of(nav, &planks);
        let metres = planks.iter().map(|(a, b)| a.distance(*b)).sum();
        Some(Going { planks, metres, lands })
    }

    /// The land a bridge of these `planks` comes ashore on; and, for each
    /// end of it out over the void, joined to no other plank of it, the land
    /// it heads for, the first ahead of that end along its last plank
    /// within [`HEADS_FOR`]: so that a bridge someone is still laying from
    /// their island toward the middle, or one a hole has been blown in, is
    /// the bridge from their island to the middle that it is. Mine.
    pub(super) fn lands_of(nav: &Nav, planks: &[(Vec2, Vec2)]) -> Vec<Region> {
        let grid = nav.grid();
        let mut lands: Vec<Region> = Vec::new();
        let mut add = |land: Region| {
            if !lands.contains(&land) {
                lands.push(land);
            }
        };
        for &(a, b) in planks {
            for (end, from) in [(a, b), (b, a)] {
                if grid.height(end).is_some() {
                    if let Some(land) = grid.region(end) {
                        add(land);
                    }
                    continue;
                }
                let joined = planks.iter().any(|&(c, d)| (c, d) != (a, b) && (c.distance(end) < 0.5 || d.distance(end) < 0.5));
                if joined {
                    continue;
                }
                let way = (end - from).normalize_or_zero();
                if let Some(land) = (1..=HEADS_FOR as usize)
                    .map(|metres| end + way * metres as f32)
                    .find(|ahead| grid.height(*ahead).is_some())
                    .and_then(|ahead| grid.region(ahead))
                {
                    add(land);
                }
            }
        }
        lands
    }

    /// Whether `at` is out on one of its planks, over no land.
    pub(super) fn under(&self, nav: &Nav, at: Vec2) -> bool {
        nav.grid().height(at).is_none() && self.planks.iter().any(|&(a, b)| over_plank(at, a, b))
    }

    /// Whether a stick come down `at` would leave whoever stands `here` no
    /// way to `home` where they had one: worked out on a copy of the map
    /// with the blast taken and the rest of the bridge doomed, which is
    /// out of what is walked between from then ([`Nav::doom`]).
    pub(super) fn strands(nav: &Nav, at: Vec2, here: Vec2, home: Vec2) -> bool {
        if !nav.connected(here, home) {
            return false;
        }
        let mut after = nav.clone();
        let taken = after.blast(at, DYNAMITE_RADIUS);
        let falls = after.cascade(&taken);
        after.doom(&falls, 0);
        !after.connected(here, home)
    }
}

/// How a bot leans to each case of the fireball this life, thrown as it
/// first holds one ([`Squad::fire_leanings`]): under what share of its
/// health it counts itself hurt, about its level's own for backing off
/// ([`Skill::retreat_below`]) and a little over, less for the bold; and
/// how keen it is on each case, as so many times [`FIRE_RATES`], by who it
/// is and how well it plays.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Leanings {
    pub(super) hurt: f32,
    pub(super) keen: [f32; 5],
}

/// What a bot keeps in mind for this part.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    /// Its last fireball: when, for which case ([`Fire`]), and at whom, if
    /// at someone in a seat ([`Squad::blasts_fired`]).
    pub(super) fired: Option<(f32, Fire, Option<usize>)>,
    /// Its last stick: when, and why ([`Why`]).
    pub(super) lobbed: Option<(f32, Why)>,
    /// The least metres of planks it throws a stick at this life
    /// ([`LONG_ENOUGH`]), thrown as it first means to throw one.
    pub(super) long_enough: Option<f32>,
    /// How it leans to each case of the fireball this life ([`Leanings`]).
    pub(super) leanings: Option<Leanings>,
    /// When it may next throw a fireball for one of the cases of
    /// 2026-12-14 ([`FIRE_AGAIN`]); and until when it leaves throwing back
    /// over a bridge alone, having thought better of it.
    pub(super) again_at: f32,
    pub(super) not_back_until: f32,
}

impl State {
    /// As the bot dies, `now` seconds into the fight: what of this is
    /// forgotten with that life ([`Squad::died`]): how long a bridge has to
    /// be and how it leans to each case are thrown again for the next.
    pub(super) fn died(&mut self, _now: f32) {
        self.long_enough = None;
        self.leanings = None;
    }
}

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// ([`Squad::blasts_tally`]): counts the brain alone can make (why it did a
/// thing), the game's own tally having the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// Fireballs thrown, by what for ([`Fire`]): engaging, hurt and chased,
    /// chased over a bridge, raiding, at an RC car, at a Graveyard's
    /// zombies.
    pub fireballs: [u32; 6],
    /// Sticks of dynamite thrown, by why ([`Why`]): at someone on a long
    /// bridge of Hajun's two kinds, on another long bridge, on its own
    /// island's; and at nobody, burnt behind a raid, and cut.
    pub sticks: [u32; 5],
    /// Fireballs not thrown back over a bridge, the hole being the way
    /// home of the bot or its teammate.
    pub kept_the_way_home: u32,
}

/// What a fireball thrown from where a bot stands at something means: where
/// it is aimed, which case, at whom if at someone in a seat.
type Aimed = (Vec2, Fire, Option<usize>);

impl Squad {
    /// What they have done in this part so far ([`Counts`]).
    pub fn blasts_tally(&self) -> Counts {
        self.blasts_told
    }

    /// The last fireball the bot in `seat` threw, if it has: when, in
    /// seconds into the fight; what for, as [`Counts::fireballs`] numbers
    /// it; and at whom, if at someone in a seat. For the game's tally to
    /// follow one up.
    pub fn blasts_fired(&self, seat: usize) -> Option<(f32, usize, Option<usize>)> {
        let (at, fire, whom) = self.bot(seat)?.blasts.fired?;
        Some((at, fire as usize, whom))
    }

    /// The last stick of dynamite the bot in `seat` threw, if it has: when,
    /// and why, as [`Counts::sticks`] numbers it.
    pub fn blasts_lobbed(&self, seat: usize) -> Option<(f32, usize)> {
        let (at, why) = self.bot(seat)?.blasts.lobbed?;
        Some((at, why as usize))
    }

    /// A fireball has been thrown, `now`, for `fire`, at whoever is in
    /// `whom` if anyone: and none for the cases of 2026-12-14 for a moment
    /// ([`FIRE_AGAIN`]).
    pub(super) fn blasts_fire(&mut self, bot: &mut Bot, now: f32, fire: Fire, whom: Option<usize>) {
        bot.blasts.fired = Some((now, fire, whom));
        bot.blasts.again_at = now + self.dice.around(FIRE_AGAIN.0, FIRE_AGAIN.1);
        self.blasts_told.fireballs[fire as usize] += 1;
    }

    /// A stick of dynamite has been thrown, `now`, for `why`.
    pub(super) fn blasts_lob(&mut self, bot: &mut Bot, now: f32, why: Why) {
        bot.blasts.lobbed = Some((now, why));
        self.blasts_told.sticks[why as usize] += 1;
    }

    /// The least metres of planks a bridge has to come to for `bot` to
    /// throw a stick at it, this life ([`LONG_ENOUGH`]): thrown the first
    /// time it is asked.
    pub(super) fn long_enough(&mut self, bot: &mut Bot) -> f32 {
        if let Some(least) = bot.blasts.long_enough {
            return least;
        }
        let lean = -4.0 * (bot.temper.shoves - 1.0) - 3.0 * (bot.persona.schemes - 0.5) + 3.0 * (bot.temper.minds - 1.0);
        let least = (self.dice.around(LONG_ENOUGH.0, LONG_ENOUGH.1) + lean).clamp(LONG_ENOUGH.0, LONG_ENOUGH.1);
        bot.blasts.long_enough = Some(least);
        least
    }

    /// The land a bridge of these `planks` (each its two rungs) comes ashore
    /// on, or heads for out over the void, as the computer's players see
    /// it: for the game's tally to say which bridge a stick brought down.
    pub fn blasts_lands(nav: &Nav, planks: &[(Vec2, Vec2)]) -> Vec<Region> {
        Going::lands_of(nav, planks)
    }

    /// Whether someone of another team than `bot`'s is out on the bridge a
    /// stick come down `at` would bring down, far enough from the land at
    /// either end of it for the fall to take them ([`WAITS_FOR_THEM`]): so
    /// far, in a straight line, from every rung of it on land, thrown each
    /// time it looks.
    pub(super) fn far_enough_out(&mut self, bot: &Bot, view: &View, at: Vec2) -> bool {
        let nav = view.nav;
        let Some(bridge) = Going::of(nav, at, DYNAMITE_RADIUS, true) else {
            return false;
        };
        let team = arena_team(bot.seat);
        let shores: Vec<Vec2> = bridge.planks.iter().flat_map(|&(a, b)| [a, b]).filter(|end| nav.grid().height(*end).is_some()).collect();
        let out = view
            .seats
            .iter()
            .enumerate()
            .filter(|&(other, seen)| other < ARENA_SEATS && seen.alive && !seen.unseen && arena_team(other) != team && bridge.under(nav, seen.at.xz()))
            .map(|(_, seen)| shores.iter().map(|shore| shore.distance(seen.at.xz())).fold(f32::INFINITY, f32::min))
            .fold(0.0f32, f32::max);
        out >= self.dice.around(FAR_OUT.0, FAR_OUT.1) + bot.competence
    }

    /// How ready `bot` is to throw a stick at a long bridge of `kind` with
    /// someone of another team on it, as odds each time it would
    /// ([`READY`]).
    pub(super) fn readiness(bot: &Bot, kind: Kind) -> f32 {
        let lean = 0.1 * (bot.temper.shoves - 1.0) + 0.1 * bot.persona.schemes + 0.1 * bot.competence;
        if kind.named() { (READY[0] + lean).clamp(0.6, 0.98) } else { (READY[1] + lean).clamp(0.15, 0.6) }
    }

    /// How `bot` leans to each case of the fireball this life
    /// ([`Leanings`]): thrown the first time it is asked.
    pub(super) fn fire_leanings(&mut self, bot: &mut Bot) -> Leanings {
        if let Some(leanings) = bot.blasts.leanings {
            return leanings;
        }
        let (temper, competence, persona) = (bot.temper, bot.competence, bot.persona);
        let hurt = (bot.skill.retreat_below + self.dice.around(0.0, 0.25) - 0.1 * (temper.bold - 1.0)).clamp(0.2, 0.65);
        let keen = [
            // Hurt and chased: the careful and the better players.
            self.dice.around(0.4, 1.6) * (0.7 + 0.3 * competence + 0.3 * (temper.minds - 1.0)),
            // Chased over a bridge: those who read a game, and schemers.
            self.dice.around(0.5, 1.5) * (0.7 + 0.3 * competence + 0.3 * temper.wits + 0.2 * persona.schemes),
            // Raiding: those good in a fight, and the bold.
            self.dice.around(0.4, 1.6) * (0.6 + 0.4 * temper.pvp + 0.2 * (temper.bold - 1.0)),
            // A car: the better players see it for what it is.
            self.dice.around(0.5, 1.5) * (0.6 + 0.4 * competence + 0.3 * temper.wits),
            // Zombies: the better players.
            self.dice.around(0.4, 1.6) * (0.6 + 0.4 * competence),
        ]
        .map(|keen| keen.max(0.05));
        let leanings = Leanings { hurt, keen };
        bot.blasts.leanings = Some(leanings);
        leanings
    }

    /// Where a fireball thrown from `from` toward `at` bursts, across the
    /// ground: on the first it meets of another team than `team`'s,
    /// someone standing, a unit or a sentry, or at the end of its range
    /// ([`crate::bridge_wars::Flight`]), as the game flies it.
    pub(super) fn burst_on(view: &View, team: u8, from: Vec3, at: Vec2) -> Vec2 {
        let way = (at - from.xz()).normalize_or_zero();
        let start = from.xz() + way * FIREBALL_AHEAD;
        let ball = from.y + FIREBALL_HEIGHT;
        let level = |feet: Vec3| ball >= feet.y - 0.2 && ball <= feet.y + 2.0;
        let bodies = view
            .seats
            .iter()
            .enumerate()
            .filter(|&(other, seen)| seen.alive && arena_team(other) != team)
            .map(|(_, seen)| seen.at)
            .chain(view.units.iter().filter(|unit| unit.team() != team).map(|unit| unit.at()))
            .chain(view.sentries.iter().filter(|sentry| sentry.standing && sentry.team() != team).map(|sentry| sentry.at()));
        let met = bodies
            .filter(|feet| level(*feet))
            .filter_map(|feet| {
                let off = feet.xz() - start;
                let along = off.dot(way);
                let across = off.perp_dot(way).abs();
                (across <= MEETS && (0.0..=FIREBALL_RANGE + MEETS).contains(&along)).then(|| (along - (MEETS * MEETS - across * across).max(0.0).sqrt()).max(0.0))
            })
            .fold(FIREBALL_RANGE, f32::min);
        start + way * met
    }

    /// Whether a fireball bursting `burst` takes no plank from under `here`,
    /// where the bot stands, or under any of `mates`, each out over the
    /// void ([`FIREBALL_PLANKS`]): **never at planks it or its teammate
    /// stands on**. And the planks it would take.
    pub(super) fn spares(nav: &Nav, burst: Vec2, here: Vec2, mates: &[Vec2]) -> (bool, Option<Going>) {
        let Some(going) = Going::of(nav, burst, FIREBALL_PLANKS, false) else {
            return (true, None);
        };
        let spared = !going.under(nav, here) && !mates.iter().any(|mate| going.under(nav, *mate));
        (spared, Some(going))
    }

    /// Whether a hole a fireball bursting `burst` makes would part the bot
    /// at `here` or any of `mates` from its team's island, `home`, where
    /// they could get there before ([`Nav::connected`]): worked out on a
    /// copy of the map with the hole in it.
    pub(super) fn parts_from_home(nav: &Nav, burst: Vec2, here: Vec2, mates: &[Vec2], home: Vec2) -> bool {
        let joined: Vec<Vec2> = std::iter::once(here).chain(mates.iter().copied()).filter(|at| nav.connected(*at, home)).collect();
        if joined.is_empty() {
            return false;
        }
        let mut after = nav.clone();
        after.blast(burst, FIREBALL_PLANKS);
        joined.iter().any(|at| !after.connected(*at, home))
    }

    /// What `bot`, with a fireball on a button, throws it at this frame for
    /// one of the cases of 2026-12-14 (Hajun: "u could also use it
    /// defensively when ur low hp and someone is chasing u, and especially
    /// more if theyre chasing u on a bridge so u can fireball backwards at
    /// them so the bridge behind u breaks or u can also use it offensively
    /// when raiding a base, or use it at rc cars or multiple graveyard
    /// zombies"), if any: where it is aimed, which case, at whom. Each case
    /// is a rate thrown against each frame the bot is in it
    /// ([`FIRE_RATES`], [`Leanings`]), so that no two bots throw at the same
    /// moment, and some not at all; and whatever the case, never where the
    /// ball would take a plank from under it or its teammate
    /// ([`Squad::spares`]), nor, unless it is hurt badly and throws for
    /// it, the way home of either ([`Squad::parts_from_home`]). Being as it
    /// was in a fight is the caller's ([`Fire::Engage`]).
    pub(super) fn fire_case(&mut self, bot: &mut Bot, view: &View, dt: f32) -> Option<Aimed> {
        let now = view.elapsed;
        if now < bot.blasts.again_at || !bot.body.free(view.nav) {
            return None;
        }
        let nav = view.nav;
        let seat = bot.seat;
        let team = arena_team(seat);
        let from = bot.body.at;
        let here = from.xz();
        let health = view.seats.get(seat).map_or(1.0, |me| me.health);
        let mates: Vec<Vec2> = view
            .seats
            .iter()
            .enumerate()
            .filter(|&(other, seen)| other != seat && other < ARENA_SEATS && seen.alive && arena_team(other) == team)
            .map(|(_, seen)| seen.at.xz())
            .collect();
        let leanings = self.fire_leanings(bot);
        // (Of the height a ball thrown from here meets anyone at.)
        let level = |feet: Vec3| feet.y >= from.y - 1.0 && feet.y <= from.y + 1.2;
        let rolls = |dice: &mut Dice, case: usize| dice.roll() < FIRE_RATES[case] * leanings.keen[case] * dt;

        // An RC car of another team's coming at it or its teammate: at
        // where it will be as the ball gets there. (This and the zombies
        // below are thrown on the Black Market's own dice, as everything
        // about its things is, so that a game with one of them in it throws
        // the game's dice as it would have.)
        if FIRE_CARS {
            let car = view
                .units
                .iter()
                .filter(|unit| unit.kind == UnitKind::Car && unit.team() != team && !unit.unseen && level(unit.at()))
                .filter_map(|unit| {
                    let there = unit.at().xz();
                    let away = there.distance(here);
                    if !(2.5..=FIREBALL_RANGE - 0.5).contains(&away) {
                        return None;
                    }
                    let ahead = Vec2::new(-unit.body.yaw.sin(), -unit.body.yaw.cos());
                    let coming = std::iter::once(here).chain(mates.iter().copied()).any(|at| {
                        let off = at - there;
                        off.length() < 14.0 && ahead.dot(off.normalize_or_zero()) > 0.7
                    });
                    coming.then(|| (away, there + ahead * RC_SPEED * 0.8 * (away / FIREBALL_SPEED)))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, at)) = car
                && rolls(&mut self.black_dice, 3)
                && Self::spares(nav, Self::burst_on(view, team, from, at), here, &mates).0
            {
                return Some((at, Fire::Car, None));
            }
        }

        // Hurt, and someone after it: back at them; and, over a bridge,
        // the readier, at the planks between.
        if (FIRE_CHASED || FIRE_BRIDGE) && health < leanings.hurt {
            let chaser = view
                .seats
                .iter()
                .enumerate()
                .filter(|&(other, seen)| other < ARENA_SEATS && seen.alive && !seen.unseen && !seen.flat && seen.held.is_none() && arena_team(other) != team && level(seen.at))
                .filter_map(|(other, seen)| {
                    let there = seen.at.xz();
                    let away = there.distance(here);
                    let towards = self.tracks.get(other).filter(|track| track.known).map_or(0.0, |track| track.velocity.dot((here - there).normalize_or_zero()));
                    ((1.5..=FIREBALL_RANGE - 1.0).contains(&away) && towards >= CHASING).then_some((away, other, there))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, chaser, there)) = chaser {
                let over = out_over_the_void(nav, there);
                let (fire, case) = if over { (Fire::Bridge, 1) } else { (Fire::Chased, 0) };
                let wanted = if over { FIRE_BRIDGE } else { FIRE_CHASED };
                if wanted && now >= bot.blasts.not_back_until && rolls(&mut self.dice, case) {
                    let burst = Self::burst_on(view, team, from, there);
                    let (spared, going) = Self::spares(nav, burst, here, &mates);
                    let home = self.spots(nav)[usize::from(team) % ARENA_TEAMS].heart;
                    // The way home of either of them it may cut only hurt
                    // badly, and then by a throw, bolder the likelier.
                    let saves = || health < leanings.hurt * 0.6;
                    let parts = going.is_some() && Self::parts_from_home(nav, burst, here, &mates, home);
                    let dares = !parts || (saves() && self.dice.roll() < (0.5 + 0.3 * (bot.temper.bold - 1.0)).clamp(0.2, 0.8));
                    if spared && dares {
                        // (Over a bridge it is the hole that it is for: a
                        // ball that takes no plank is one thrown back.)
                        let fire = if fire == Fire::Bridge && going.is_none() { Fire::Chased } else { fire };
                        return Some((there, fire, Some(chaser)));
                    }
                    if parts {
                        self.blasts_told.kept_the_way_home += 1;
                    }
                    bot.blasts.not_back_until = now + self.dice.around(1.0, 3.0);
                }
            }
        }

        // Two or more of another team's Graveyard zombies together: at the
        // nearest of them that has another within a blast of it.
        if FIRE_GHOULS {
            let ghouls: Vec<Vec3> = view
                .units
                .iter()
                .filter(|unit| unit.kind == UnitKind::Ghoul && unit.team() != team && !unit.unseen && unit.health > 0.0 && level(unit.at()))
                .filter(|unit| !GHOULS_NEARLY_GONE || unit.lasts.is_none_or(|lasts| lasts > crate::bridge_wars::black::graveyard::FLICKER_SECS))
                .map(|unit| unit.at())
                .collect();
            let bunched = ghouls
                .iter()
                .filter(|ghoul| (2.0..=FIREBALL_RANGE - 1.0).contains(&ghoul.xz().distance(here)))
                .filter(|ghoul| ghouls.iter().filter(|other| other.xz().distance(ghoul.xz()) <= BLAST_RADIUS * 0.8).count() >= 2)
                .min_by(|a, b| a.xz().distance_squared(here).total_cmp(&b.xz().distance_squared(here)));
            if let Some(ghoul) = bunched
                && rolls(&mut self.black_dice, 4)
                && Self::spares(nav, Self::burst_on(view, team, from, ghoul.xz()), here, &mates).0
            {
                return Some((ghoul.xz(), Fire::Ghouls, None));
            }
        }

        // Raiding a base, coming ashore or on it: at whoever keeps it, on
        // their island, or at a sentry of theirs.
        if FIRE_RAID
            && let Goal::Raid(victim) = bot.goal
        {
            let layout = nav.layout();
            let island = layout.islands[usize::from(victim) % ARENA_TEAMS];
            if here.distance(island) < layout.island_radius + 10.0 {
                let theirs = Region::Team(victim);
                let keepers = view
                    .seats
                    .iter()
                    .enumerate()
                    .filter(|&(other, seen)| other < ARENA_SEATS && arena_team(other) == victim && seen.alive && !seen.unseen && level(seen.at))
                    .filter(|(_, seen)| nav.grid().height(seen.at.xz()).is_some() && nav.grid().region(seen.at.xz()) == Some(theirs))
                    .map(|(other, seen)| (seen.at.xz(), Some(other)));
                let sentries = view
                    .sentries
                    .iter()
                    .filter(|sentry| sentry.standing && sentry.team() == victim && level(sentry.at()))
                    .map(|sentry| (sentry.at().xz(), None));
                let guards = view
                    .units
                    .iter()
                    .filter(|_| FIRE_GUARDS && crate::bridge_wars::black::knight::GUARDS)
                    .filter(|unit| unit.kind == UnitKind::Knight && unit.team() == victim && !unit.unseen && unit.health > 0.0 && level(unit.at()))
                    .filter(|unit| nav.grid().region(unit.at().xz()) == Some(theirs))
                    .map(|unit| (unit.at().xz(), None));
                let target = keepers
                    .chain(sentries)
                    .chain(guards)
                    .filter(|(at, _)| (3.0..=FIREBALL_RANGE - 1.5).contains(&at.distance(here)))
                    .min_by(|a, b| a.0.distance_squared(here).total_cmp(&b.0.distance_squared(here)));
                if let Some((at, whom)) = target
                    && rolls(&mut self.dice, 2)
                {
                    let burst = Self::burst_on(view, team, from, at);
                    let (spared, going) = Self::spares(nav, burst, here, &mates);
                    let home = self.spots(nav)[usize::from(team) % ARENA_TEAMS].heart;
                    if spared && (going.is_none() || !Self::parts_from_home(nav, burst, here, &mates, home)) {
                        return Some((at, Fire::Raid, whom));
                    }
                }
            }
        }
        None
    }
}
