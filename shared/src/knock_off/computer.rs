//! The computer's players in Knock Off (Hajun: "fill with ai like
//! bridgewars"): each one of six kinds ([`PERSONAS`]), playing the whole game
//! by it, the server's online and the device's own offline. Made to play
//! better on 2026-12-06 (Hajun, 2026-12-05: "i think the knock off's bots
//! are very unskilled throughout the tiers ... me and my friend both reached
//! grandmaster in short time"; and "even tho im making them better, it
//! should still be a bit random and probabilities rather than deterministic,
//! especially regarding risk/reward ratio, for each decision, so that it
//! isnt always going for the middle risk/reward ratio but somtime more
//! risky, sometime less risky").
//!
//! **What it weighs.** Each turn one lays out some dozens of moves
//! ([`Mind::plan`]): standing still; at each of the others at the very power
//! that knocks them off if they stand ([`least_power`]) and a step or two
//! more, as hard as there is, and on ice that is not small a shove; at
//! where it guesses each will go; for the middle of what will be left;
//! aside or back out of the way of the two nearest; and ways all round. It
//! reckons what each of the others may do, each thing as likely as where
//! they stand and what they have been seen to do this game make it
//! ([`reckon`], [`Habits`]): stand; make for the middle (the likelier the
//! nearer the edge of what will be left they stand); step out of the way of
//! whoever is nearest them (the likelier the nearer); go at someone (whoever
//! is near them and near the edge the likeliest, itself as likely again as
//! its kind expects; the further off, the less likely), as hard as they have
//! been seen to, or some way past reaching them and now and then as hard as
//! there is; or anything; nothing that would leave them in the sea by
//! themselves but now and then; and what they did after what they did last
//! time counts too. It plays every move out as the game will ([`Slide`]),
//! alone (everyone standing) and against a number of guesses at the whole
//! turn, its own hand off in each by as much as its hand is, and scores how
//! each came out ([`judge`]): a knock off is the unit; going in itself costs
//! two, times how careful it is this time, and whoever it takes with it
//! counts for nothing, it being out (counting them, as it did at first, had
//! the computer's players throw themselves at each other, and lose to any
//! careful person); standing well inside what will be left and clear of the
//! others is worth a little.
//!
//! **How it chooses.** How bold it is is thrown afresh for every decision,
//! within its kind's range and now and then anywhere at all ([`Temper`]):
//! what going in costs it, and the chance of a knock off it wants of a
//! move that would leave it in the sea or on going ice if it touched
//! nobody, go by it. A move that would, with less of a chance than that, it
//! never makes: nobody slides off for nothing. Of the rest it takes one of
//! the good ones by chance, the better likelier, and misses by a little, as
//! its hand is. On small ice it never shoves: at someone it goes as hard as
//! knocks them off, or not at all.
//!
//! **Its level** (`rank::Tier::competence`, since 2026-11-30) is how well
//! it sees, never how much of a machine it is ([`Sight`]): at Grandmaster
//! it thinks of every move above and of the knock off that is there, reads
//! twenty guesses at the turn with four on the ice, goes by what each has
//! done this game, and its hand is steady; at Bronze it thinks of half the
//! moves and of the knock off six times in ten, reads four guesses, goes by
//! what anyone would do, and its hand shakes.
//!
//! **Its kind**: the hunter goes at people; the sniper picks off whoever
//! stands nearest the edge, and seldom misses; the dodger keeps well in and
//! out of the way; the counter reckons who will come at it and is not
//! there, or meets them; the feinter does what it has done least, so that
//! nobody reads it; the wildcard is any of them from one turn to the next.
//! And each stands where its kind would before the game ([`super::Loiter`]).
//!
//! **Nothing a computer player does is a definite if-then** (Hajun: "if
//! some thing becomes a definite if-then, then its not a real human, but a
//! program"): how bold it is is thrown every turn, and its other numbers
//! about its kind's; what it reckons the others do is thrown; which move it
//! takes is thrown; how far it misses by is thrown.
//!
//! It thinks while everyone aims, [`THINK_A_SECOND`] slides a second by the
//! game's clock ([`Mind::ponder`]), so that no step of the game holds much
//! of it, and how far it has got at any moment is the same however the
//! steps fall; it makes up its mind at a moment thrown for it once it has
//! thought everything through ([`Mind::decides_at`]), or as the aim ends
//! with what it has by then ([`Mind::decide`]); someone leaving before
//! that, it thinks again without them ([`Mind::replan`]).

use std::f32::consts::TAU;
use std::sync::Arc;

use bevy::math::Vec2;

use super::{AREA_RADIUS, BODY, Floe, ICE, LAST_TURN, METRES_A_POWER, MOST_POWER, as_before, launch, speed};
use crate::bots::Dice;
use crate::knock_off::{Ending, Slide};

/// What a knock off is worth to one of the computer's players as it weighs
/// its moves: the unit of the rest. Each of the others put in moves it up
/// about half a place, whenever it comes.
const KO: f32 = 1.0;
/// Being the one left, on top of the knock off that leaves it so: first
/// pays the most.
const WIN: f32 = 0.3;
/// Standing well inside what will be left, at the most; leaving each of the
/// others near its edge, at the most; and ending right up against someone
/// still in, at the most. All mine, to tune by whole games.
const SAFE: f32 = 0.45;
const HEM: f32 = 0.1;
const CROWD: f32 = 0.3;
/// How many knock offs going in itself costs ([`GONE`]), times how careful
/// it is this time: at its most careful, and at its boldest. As a
/// sensible person weighs it, being on the ice is worth two knock offs,
/// however many are left (mine, by whole games: against the many left it
/// had them too careful, against the few too rash).
const RISK: (f32, f32) = (2.2, 0.45);
const GONE: f32 = 2.0;
/// How often its boldness is thrown from anywhere at all, not its kind's
/// range: a careful kind is sometimes rash, and a rash one careful.
const ANY_BOLDNESS: f32 = 0.12;
/// How many of its moves it plays out a second of the game's clock while
/// everyone aims, each a slide: a whole turn's thinking in a second or two,
/// and never much of it in one step of the game.
pub(super) const THINK_A_SECOND: f64 = 600.0;
/// How many times through its moves it plays out before it chooses, at the
/// least, however soon the aim ends: alone, and against one guess.
const LEAST_PASSES: usize = 2;
/// Ice no bigger than a disc this far out, in metres, is small: a shove that
/// knocks nobody off saves nobody there (Hajun, of his own play: "at like
/// turn 6 or 7 when the map is so small where it doesnt make sense to just
/// do a small charge but rather full charge"). Thrown from the one to the
/// other for each decision, mostly about 4.6, about a turn's shrinking
/// either way ([`Temper::small`], since 2026-12-06: every threshold a
/// spread).
const SMALL: (f32, f32) = (4.0, 5.2);
/// How near the line of a move someone has to stand, past touching, for the
/// move to be made at them, in metres: thrown for each decision, mostly about
/// a metre ([`Temper::aimed`], since 2026-12-06). A move that would leave it
/// in alone is made only at someone ([`Temper::need`]).
const AIMED: (f32, f32) = (0.6, 1.4);
/// How far below the best move, in heats, a move may come and still be
/// taken now and then.
const GOOD: f32 = 4.0;
/// Every kind's heat, as so many times its own (mine, by whole games: at
/// its kinds' own, the good moves were taken too seldom against a careful
/// person).
const HEAT: f32 = 0.5;
/// How many ways all round it weighs going, besides those at anyone or for
/// anything (each at three powers).
const RING: usize = 8;

/// A full charge at someone (since 2026-12-10, Hajun: "when it does decide
/// to be violent and full charge, they tend to full charge toward heads on
/// direction at the opposing player's initial spot, but i think it should
/// try to more do it at a angle rather than head on, as if its like
/// predicting a player to go a certain direction, so that it will collide
/// at the mutual angular distance at full charge, rather than expecting the
/// opposing player to also go head on at them, especially if they are not
/// super close to each other"): straight at where they stand it weighs
/// always if they stand within a distance thrown between these, in metres
/// middle to middle, for each of them, and further off only so often, the
/// more often the likelier it reckons they stand still (by what it has seen
/// of them this game, as it guesses at them, [`Habits::odds`]), and so too
/// its other moves of power 9 or 10 straight at them ([`FULL_FROM`]); and
/// one thrown ahead of them, at where they will be once it has slid as far
/// as they are then ([`lead`]), for one of the things it reckons they may
/// do but stand still, thrown by how likely it reckons each. One that comes
/// within [`LEAD_APART`] of the straight one, in radians, is that one again.
const CLOSE_ENOUGH: (f32, f32) = (2.4, 3.8);
const STRAIGHT_FAR: f32 = 0.25;
const LEAD_APART: f32 = 0.05;
/// How much less it leans to a move as hard as there is, or a step short of
/// it ([`FULL_FROM`]), than to the rest, in knock offs: thrown between these
/// for each decision ([`Temper::calm`], since 2026-12-10, Hajun: "the ai's
/// tend to generally be a bit too violent(?) and full charge too much so
/// tone the aggressive probability down very slightly"). Nothing until then,
/// nor since that evening ([`A_LITTLE_CALMER`]).
const CALM: (f32, f32) = (0.06, 0.11);
const FULL_FROM: u8 = MOST_POWER - 1;
/// How finely in time a charge thrown ahead of someone is worked out, in
/// seconds.
const LEAD_STEP: f32 = 0.02;
/// How bold it is, as so many times what its kind and the dice say (since
/// 2026-12-10, Hajun: "the ai's tend to generally be a bit too violent(?)
/// and full charge too much so tone the aggressive probability down very
/// slightly"): what going in costs it and the chance of a knock off it
/// wants go by it ([`Temper`]). 1 until then, and since that evening
/// ([`A_LITTLE_CALMER`]).
const CALMER: f32 = 0.85;
/// Whether it is a little calmer ([`CALMER`], [`CALM`]): from Hajun's ask of
/// the night of 2026-12-10 until that evening, when, having played it, he
/// wanted it back ("i dont like the bots because they play so safe so now i
/// need to play safe too. i like it better when they more aggresive like
/// before", and "just change it so its a bit more aggressive like before"):
/// off, it is as bold as it was until then, and as drawn to a full charge.
const A_LITTLE_CALMER: bool = false;
/// Whether a full charge at anyone not close is mostly thrown ahead of them
/// ([`CLOSE_ENOUGH`], [`lead`]; since 2026-12-10).
const THROWN_AHEAD: bool = true;

/// Whether it is a little calmer ([`A_LITTLE_CALMER`]) and whether it throws
/// a full charge ahead of someone ([`THROWN_AHEAD`]): as the game has them,
/// or as a test run's `RT_KO_CALMER` and `RT_KO_AHEAD` say (1 or 0), for the
/// stand-ins to measure by; and neither as it was until 2026-12-10
/// ([`as_before`]).
fn calmer() -> bool {
    !as_before() && switched("RT_KO_CALMER", A_LITTLE_CALMER)
}
fn thrown_ahead() -> bool {
    !as_before() && switched("RT_KO_AHEAD", THROWN_AHEAD)
}

/// A switch the game has as `game`, or as the test run's environment says
/// of it (`name`, 1 or 0).
#[cfg(test)]
pub(super) fn switched(name: &str, game: bool) -> bool {
    match std::env::var(name).as_deref() {
        Ok("1") => true,
        Ok("0") => false,
        _ => game,
    }
}
#[cfg(not(test))]
pub(super) const fn switched(_: &str, game: bool) -> bool {
    game
}

/// What anyone is guessed to do before they have been seen to do anything,
/// as so many times seen: standing still, going at someone, going for the
/// middle, getting out of the way of whoever is nearest them (aside or
/// back), and anything else (going at someone as likely as it is, mine, by
/// whole games: people and the computer's own players go at someone most
/// turns that anyone is near them). How much likelier going at someone is
/// guessed to be for each one fewer on the ice than four. How much of what
/// someone was seen to do before each reveal counts beside what they did at
/// it. And how much what they did after what they did last time counts,
/// beside all they have done.
const FIRST_GUESS: [f32; 5] = [0.5, 3.0, 1.0, 1.0, 0.4];
const FEWER_LEFT: f32 = 0.6;
const REMEMBERS: f32 = 0.8;
const AFTER: f32 = 1.5;
/// How likely going at someone is guessed, as so many of what is guessed of
/// them, by the targets they have: a target's weight is (0.4 + how near the
/// edge it is, 0 to 1) over (1 + (how far it is / [`FAR`])²), and all of
/// them together this much is the whole of it; with more, at the most this
/// many times as likely. A long way to go at someone is a long way to go on
/// if they are not there.
const FAR: f32 = 3.5;
const NEAR_AND_EXPOSED: f32 = 0.9;
const MANY_NEAR: f32 = 1.3;
/// How much likelier a move is guessed than one that would leave whoever
/// made it in the sea with everyone else standing, aimed at nobody.
const SINKS: f32 = 0.1;
/// How much of going at someone is guessed as hard as there is, before
/// anything is seen of how hard they go.
const FULL: f32 = 0.35;
const STILL: usize = 0;
const AT_SOMEONE: usize = 1;
const TO_MIDDLE: usize = 2;
const OUT_OF_THE_WAY: usize = 3;
const ANYTHING: usize = 4;

/// Where one of a kind stands before the game, in [`Persona::stands`]: the
/// middle of the ice, as far from everyone as there is, by a person (beside
/// them until 2026-12-10; in from them since, to go at them from), the side
/// the first break leaves be, (since 2026-12-10) the best spot there is to
/// its taste ([`Taste`]), and (since 2026-12-16) a patch of its own near the
/// edge, away from everyone ([`Patch`]).
pub(super) const STANDS_MIDDLE: usize = 0;
pub(super) const STANDS_AWAY: usize = 1;
pub(super) const STANDS_BESIDE: usize = 2;
pub(super) const STANDS_KEPT_SIDE: usize = 3;
pub(super) const STANDS_GOOD: usize = 4;
pub(super) const STANDS_OWN: usize = 5;

/// What makes a spot on the ice a good one to begin the game on, to one of a
/// kind (since 2026-12-10, Hajun: "in the initial stage, i think the ai's,
/// too often, just chase. but make it so they not just chase but more try to
/// find a good position in the map too"), each part as so much of its
/// score ([`super::Loiter`]): how deep in what the first break leaves it is,
/// as a share of the deepest there is; how crowded, so much less for each
/// body close by; how much deeper than whoever is near it is, so that it is
/// they who are nearer the edge; and how far toward the side the first
/// break leaves be. How hot its choosing is: near nothing it goes to the
/// best it finds, the more the more often to one a little worse.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Taste {
    pub deep: f32,
    pub room: f32,
    pub inside: f32,
    pub kept: f32,
    pub heat: f32,
}

/// What one of a kind looks for in a patch of its own before the game
/// (since 2026-12-16, Hajun: "in knock off, the ai's tend to choose the
/// starting position near the center, usually all clumped up together. but
/// humans would try to maybe position themself near the edges, away from
/// each other a bit more. make it more humanlike"; [`super::Loiter`]): how
/// far in from the edge of what the first break leaves it likes to stand,
/// in metres, thrown between these each time it chooses; how much it makes
/// of room, as so much for the nearest of the others being as far off as
/// is enough, and of standing as far in as it likes, as so much less for
/// each two metres off that; how much less it likes a spot for each ten
/// metres it has to walk to it, so that it keeps to its own side as people
/// do; how much it makes of the side the first break leaves be; how hot its
/// choosing is; and how likely it moves off to another patch, standing,
/// when someone comes up close to it (otherwise it holds its ground).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Patch {
    pub edge: (f32, f32),
    pub room: f32,
    pub fit: f32,
    pub walk: f32,
    pub kept: f32,
    pub heat: f32,
    pub gives_way: f32,
}

/// One kind of computer player: how bold it is, what it leans to, how it
/// chooses, how its hand misses, and where it stands before the game. Every
/// number is a leaning, thrown again every turn ([`Temper`]), never a rule.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Persona {
    pub name: &'static str,
    /// How bold it is, thrown afresh for every decision between these: 0
    /// the most careful there is, 1 the boldest.
    pub bold: (f32, f32),
    /// The chance of a knock off it wants of a move that would leave it in
    /// the sea or on going ice if it touched nobody, at its most careful and
    /// at its boldest.
    pub needs: (f32, f32),
    /// What it leans to beside how a move plays out, in knock offs: going at
    /// someone; going at whoever stands nearest the edge of what will be
    /// left; stepping out of someone's way; going for the middle; standing
    /// still; and doing what it has been seen to do least (this much at the
    /// most).
    pub at_people: f32,
    pub at_exposed: f32,
    pub aside: f32,
    pub middle: f32,
    pub still: f32,
    pub unlike_itself: f32,
    /// How many times as likely as anyone would it reckons the others are to
    /// go at it.
    pub expects: f32,
    /// How much it makes of standing well inside what will be left, and of
    /// keeping clear of the others, each about 1.
    pub keeps_in: f32,
    pub wary: f32,
    /// How hot its choice is, in knock offs: near nothing it takes what it
    /// reckons best; the more, the more often one a little worse.
    pub heat: f32,
    /// Its hand at the middle level: how far off its aim goes, in radians,
    /// and its power, in steps, as a bell spreads.
    pub wobble: f32,
    pub misjudges: f32,
    /// When it makes up its mind, as a share of the aim, the soonest and the
    /// latest (once it has thought it all through).
    pub decides: (f32, f32),
    /// Where it stands before the game, as so many chances: the middle,
    /// away from everyone, by a person, the side the first break leaves be,
    /// the best spot to its taste, a patch of its own ([`STANDS_MIDDLE`] and
    /// on). Since 2026-12-16 mostly a patch of its own; what they were from
    /// 2026-12-10, when there was none, is `loiter`'s
    /// `until_spreading::stands`, for the switch.
    pub stands: [f32; 6],
    /// How likely it thinks again of where it stands in the last seconds
    /// before the game; and, thinking again, how likely it stays where it
    /// meant to stand.
    pub thinks_again: f32,
    pub stays: f32,
    /// Standing by a person who has since gone well off from there, how
    /// likely it goes after them again (otherwise it goes somewhere else to
    /// be): since 2026-12-10, when it went after them at every step.
    pub follows: f32,
    /// What makes a spot good to it ([`STANDS_GOOD`]).
    pub taste: Taste,
    /// What it looks for in a patch of its own ([`STANDS_OWN`]).
    pub patch: Patch,
}

/// Every kind there is (mine: the brief's hunter, edge-dodger,
/// counter-puncher and feinter, and the old sniper and wildcard): four
/// seats, six kinds, no two alike at a table ([`persona_for`]).
pub const PERSONAS: [Persona; 6] = [
    // Goes at people, and quick about it.
    Persona {
        name: "hunter",
        bold: (0.5, 1.0),
        needs: (0.45, 0.2),
        at_people: 0.15,
        at_exposed: 0.05,
        aside: -0.05,
        middle: 0.0,
        still: -0.1,
        unlike_itself: 0.0,
        expects: 1.0,
        keeps_in: 0.8,
        wary: 0.6,
        heat: 0.18,
        wobble: 0.04,
        misjudges: 0.5,
        decides: (0.08, 0.35),
        stands: [0.06, 0.0, 0.18, 0.05, 0.04, 0.67],
        thinks_again: 0.35,
        stays: 0.6,
        follows: 0.5,
        taste: Taste {
            deep: 0.6,
            room: 0.3,
            inside: 1.0,
            kept: 0.2,
            heat: 0.15,
        },
        patch: Patch {
            edge: (1.0, 2.6),
            room: 0.7,
            fit: 0.6,
            walk: 0.4,
            kept: 0.15,
            heat: 0.15,
            gives_way: 0.25,
        },
    },
    // Picks off whoever stands nearest the edge, and seldom misses; takes
    // its time.
    Persona {
        name: "sniper",
        bold: (0.3, 0.75),
        needs: (0.55, 0.3),
        at_people: 0.0,
        at_exposed: 0.15,
        aside: 0.0,
        middle: 0.0,
        still: 0.0,
        unlike_itself: 0.0,
        expects: 1.0,
        keeps_in: 1.0,
        wary: 1.0,
        heat: 0.12,
        wobble: 0.02,
        misjudges: 0.3,
        decides: (0.45, 0.9),
        stands: [0.04, 0.0, 0.03, 0.1, 0.04, 0.79],
        thinks_again: 0.4,
        stays: 0.6,
        follows: 0.25,
        taste: Taste {
            deep: 1.0,
            room: 0.6,
            inside: 0.7,
            kept: 0.3,
            heat: 0.1,
        },
        patch: Patch {
            edge: (1.4, 3.0),
            room: 1.0,
            fit: 0.8,
            walk: 0.45,
            kept: 0.3,
            heat: 0.1,
            gives_way: 0.6,
        },
    },
    // Keeps well in, and out of everyone's way.
    Persona {
        name: "dodger",
        bold: (0.0, 0.5),
        needs: (0.7, 0.4),
        at_people: -0.05,
        at_exposed: 0.0,
        aside: 0.1,
        middle: 0.08,
        still: 0.0,
        unlike_itself: 0.0,
        expects: 1.3,
        keeps_in: 1.4,
        wary: 1.4,
        heat: 0.15,
        wobble: 0.035,
        misjudges: 0.4,
        decides: (0.25, 0.7),
        stands: [0.02, 0.0, 0.0, 0.12, 0.03, 0.83],
        thinks_again: 0.6,
        stays: 0.4,
        follows: 0.0,
        taste: Taste {
            deep: 1.2,
            room: 1.4,
            inside: 0.2,
            kept: 0.5,
            heat: 0.12,
        },
        patch: Patch {
            edge: (1.8, 3.4),
            room: 1.4,
            fit: 0.8,
            walk: 0.3,
            kept: 0.4,
            heat: 0.1,
            gives_way: 0.85,
        },
    },
    // Reckons who will come at it, and is not there, or meets them; the
    // last to make up its mind.
    Persona {
        name: "counter",
        bold: (0.2, 0.8),
        needs: (0.55, 0.3),
        at_people: 0.0,
        at_exposed: 0.05,
        aside: 0.05,
        middle: 0.0,
        still: 0.0,
        unlike_itself: 0.0,
        expects: 1.7,
        keeps_in: 1.1,
        wary: 1.1,
        heat: 0.12,
        wobble: 0.03,
        misjudges: 0.35,
        decides: (0.5, 0.95),
        stands: [0.06, 0.0, 0.08, 0.06, 0.06, 0.74],
        thinks_again: 0.5,
        stays: 0.5,
        follows: 0.3,
        taste: Taste {
            deep: 1.0,
            room: 0.8,
            inside: 0.5,
            kept: 0.3,
            heat: 0.12,
        },
        patch: Patch {
            edge: (1.2, 3.0),
            room: 1.0,
            fit: 0.8,
            walk: 0.45,
            kept: 0.25,
            heat: 0.12,
            gives_way: 0.5,
        },
    },
    // Does what it has been seen to do least, so that nobody reads it; and
    // before the game is somewhere else at the last moment as often as not.
    Persona {
        name: "feinter",
        bold: (0.2, 0.9),
        needs: (0.5, 0.25),
        at_people: 0.05,
        at_exposed: 0.0,
        aside: 0.05,
        middle: 0.0,
        still: 0.0,
        unlike_itself: 0.25,
        expects: 1.2,
        keeps_in: 1.0,
        wary: 0.9,
        heat: 0.2,
        wobble: 0.04,
        misjudges: 0.45,
        decides: (0.05, 0.95),
        stands: [0.04, 0.0, 0.12, 0.08, 0.05, 0.71],
        thinks_again: 0.8,
        stays: 0.15,
        follows: 0.35,
        taste: Taste {
            deep: 0.8,
            room: 0.6,
            inside: 0.6,
            kept: 0.3,
            heat: 0.3,
        },
        patch: Patch {
            edge: (1.0, 3.2),
            room: 0.9,
            fit: 0.7,
            walk: 0.25,
            kept: 0.25,
            heat: 0.25,
            gives_way: 0.55,
        },
    },
    // Any of them from one turn to the next: as bold as anyone, and as
    // careful.
    Persona {
        name: "wildcard",
        bold: (0.0, 1.0),
        needs: (0.65, 0.15),
        at_people: 0.05,
        at_exposed: 0.0,
        aside: 0.0,
        middle: 0.0,
        still: 0.0,
        unlike_itself: 0.0,
        expects: 1.0,
        keeps_in: 0.9,
        wary: 0.8,
        heat: 0.3,
        wobble: 0.06,
        misjudges: 0.6,
        decides: (0.05, 0.95),
        stands: [0.07, 0.03, 0.08, 0.08, 0.06, 0.68],
        thinks_again: 0.5,
        stays: 0.5,
        follows: 0.35,
        taste: Taste {
            deep: 0.9,
            room: 0.7,
            inside: 0.6,
            kept: 0.3,
            heat: 0.25,
        },
        patch: Patch {
            edge: (0.9, 3.6),
            room: 1.0,
            fit: 0.7,
            walk: 0.35,
            kept: 0.25,
            heat: 0.25,
            gives_way: 0.5,
        },
    },
];

/// Which kind the computer's player in `seat` is in a game thrown from
/// `seed`: the kinds shuffled by it, each seat its own, so that no two at a
/// table are alike; the same before the game as in it, so that each stands
/// where its kind would ([`super::Loiter`]).
pub fn persona_for(seed: u64, seat: usize) -> &'static Persona {
    let mut dice = Dice::new(seed);
    let mut kinds: [usize; PERSONAS.len()] = std::array::from_fn(|kind| kind);
    for at in (1..kinds.len()).rev() {
        let other = ((dice.roll() * (at + 1) as f32) as usize).min(at);
        kinds.swap(at, other);
    }
    &PERSONAS[kinds[seat % kinds.len()]]
}

/// How well one of the computer's players sees at its level: how many of
/// the moves there are it thinks of, as a share; how often it thinks of the
/// knock off that is there; how many guesses at the turn it reads with four
/// on the ice (as many again for each fewer); how much it goes by what each
/// has been seen to do (none: as anyone would do); and how much its hand
/// shakes, as so many times its kind's.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Sight {
    sees: f32,
    sees_knock_offs: f32,
    reads: usize,
    remembers: f32,
    hand: f32,
}

/// What one of `competence` sees (0 Bronze to 1 Grandmaster,
/// `rank::Tier::competence`): from half the moves, four guesses and a hand
/// near three times as shaky as its kind's at Bronze, to every move, twenty
/// guesses and a third of the shake at Grandmaster.
fn sight(competence: f32) -> Sight {
    let level = competence.clamp(0.0, 1.0);
    Sight {
        sees: 0.45 + 0.55 * level,
        sees_knock_offs: 0.6 + 0.4 * level,
        reads: (4.0 + 16.0 * level).round() as usize,
        remembers: level,
        hand: 2f32.powf(1.5 * (1.0 - 2.0 * level)),
    }
}

/// One computer player's kind as it is this turn: how bold, and its other
/// numbers thrown about its kind's, so that nobody plays two turns the same.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Temper {
    bold: f32,
    /// How many knock offs going in costs it for each other on the ice
    /// ([`RISK`]), and the chance of a knock off it wants of a move that
    /// would leave it in alone.
    risk: f32,
    need: f32,
    keeps_in: f32,
    wary: f32,
    hems: f32,
    /// How close to someone is close, and how far inside the next turn's
    /// edge is half as safe as the middle, in metres.
    close: f32,
    cushion: f32,
    at_people: f32,
    at_exposed: f32,
    aside: f32,
    middle: f32,
    still: f32,
    unlike_itself: f32,
    expects: f32,
    heat: f32,
    wobble: f32,
    misjudges: f32,
    overdoes: f32,
    /// How small the ice has to be to be small to it, as far out as a disc
    /// of its size goes ([`SMALL`]); and how near the line of a move,
    /// past touching, someone has to stand for it to be at them
    /// ([`AIMED`]); in metres.
    small: f32,
    aimed: f32,
    /// How much less it leans to a full charge this time ([`CALM`]).
    calm: f32,
}

/// `of` times a number thrown from `low` to `high`, mostly about the middle.
fn times(dice: &mut Dice, of: f32, low: f32, high: f32) -> f32 {
    of * dice.around(low, high)
}

impl Temper {
    /// One turn's temper of `kind`, seeing as `sight` does.
    fn throw(kind: &Persona, sight: &Sight, dice: &mut Dice) -> Self {
        let bold = if dice.roll() < ANY_BOLDNESS { dice.roll() } else { dice.between(kind.bold.0, kind.bold.1) };
        let calmed = calmer();
        let bold = if calmed { bold * CALMER } else { bold };
        let need = kind.needs.0 + (kind.needs.1 - kind.needs.0) * bold + 0.05 * dice.bell();
        let at_people = kind.at_people + 0.04 * dice.bell();
        let at_exposed = kind.at_exposed + 0.04 * dice.bell();
        let aside = kind.aside + 0.04 * dice.bell();
        let middle = kind.middle + 0.04 * dice.bell();
        let still = kind.still + 0.04 * dice.bell();
        let keeps_in = times(dice, kind.keeps_in, 0.75, 1.25);
        let wary = times(dice, kind.wary, 0.7, 1.3);
        let hems = times(dice, 1.0, 0.6, 1.4);
        let close = dice.around(2.5, 5.0);
        let cushion = dice.around(1.0, 2.6);
        let expects = times(dice, kind.expects, 0.8, 1.25);
        let heat = times(dice, kind.heat, 0.7, 1.4) * HEAT;
        let wobble = times(dice, kind.wobble, 0.7, 1.3) * sight.hand;
        let misjudges = times(dice, kind.misjudges, 0.7, 1.3) * sight.hand;
        let overdoes = 0.15 * dice.bell() * sight.hand;
        let small = dice.around(SMALL.0, SMALL.1);
        let aimed = dice.around(AIMED.0, AIMED.1);
        let calm = if calmed { dice.around(CALM.0, CALM.1) } else { 0.0 };
        Self {
            bold,
            risk: RISK.0 * (RISK.1 / RISK.0).powf(bold),
            need: need.clamp(0.05, 0.95),
            keeps_in,
            wary,
            hems,
            close,
            cushion,
            at_people,
            at_exposed,
            aside,
            middle,
            still,
            unlike_itself: kind.unlike_itself,
            expects,
            heat,
            wobble,
            misjudges,
            overdoes,
            small,
            aimed,
            calm,
        }
    }
}

/// What a player has been seen to do at the reveals of a game, as the
/// computer's players guess by: how many times they stood still, went at
/// someone, went for the middle, got out of the way of whoever was nearest
/// them, or did anything else (a move that was partly one and partly
/// another counting partly to each), what they did lately counting most;
/// what they did after each of those; what they did last; and how hard they
/// go at someone (since 2026-12-06).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) struct Habits {
    seen: [f32; 5],
    after: [[f32; 5]; 5],
    last: [f32; 5],
    power: f32,
    goes: f32,
}

impl Habits {
    /// The player in `seat`, standing `at`, set off at `launch`, with
    /// everyone standing as `stand` has them and the middle of the ice
    /// ([`Floe::middle`]) at `middle`.
    pub(super) fn saw(&mut self, seat: usize, at: Vec2, launch: Vec2, stand: &[Option<Vec2>], middle: Vec2) {
        let shares = kind_of(seat, at, launch, stand, middle);
        for seen in &mut self.seen {
            *seen *= REMEMBERS;
        }
        for (row, &was) in self.after.iter_mut().zip(&self.last) {
            for (seen, &is) in row.iter_mut().zip(&shares) {
                *seen = *seen * REMEMBERS + was * is;
            }
        }
        for (seen, &share) in self.seen.iter_mut().zip(&shares) {
            *seen += share;
        }
        self.last = shares;
        // How hard, by the moves that were plainly at someone.
        let plainly = shares[AT_SOMEONE] * shares[AT_SOMEONE];
        self.power = self.power * REMEMBERS + plainly * power_of(launch);
        self.goes = self.goes * REMEMBERS + plainly;
    }

    /// How likely each is next, as so many times, with `in_play` on the ice,
    /// going by what has been seen as much as `remembers` (0 to 1) has it:
    /// what anyone is guessed to do, what this one has done, and what it did
    /// after what it did last; going at someone the likelier the fewer are
    /// left.
    fn odds(&self, in_play: usize, remembers: f32) -> [f32; 5] {
        let mut odds: [f32; 5] = std::array::from_fn(|which| FIRST_GUESS[which] + remembers * self.seen[which]);
        for (row, &was) in self.after.iter().zip(&self.last) {
            let seen: f32 = row.iter().sum();
            if seen > 1e-3 && was > 0.0 {
                for (it, &then) in odds.iter_mut().zip(row) {
                    *it += remembers * AFTER * was * then / seen * seen.min(2.0);
                }
            }
        }
        odds[AT_SOMEONE] *= 1.0 + FEWER_LEFT * 4usize.saturating_sub(in_play) as f32;
        odds
    }

    /// How hard they go at someone, in steps of power, once they have been
    /// seen to enough to say.
    fn hits_with(&self) -> Option<f32> {
        (self.goes >= 0.6).then(|| self.power / self.goes)
    }

    /// What they have been seen to do, each as a share of all of it (each a
    /// fifth before anything has been).
    fn shares(&self) -> [f32; 5] {
        let all: f32 = self.seen.iter().sum();
        if all < 1e-3 { [0.2; 5] } else { self.seen.map(|seen| seen / all) }
    }
}

/// What a launch of the player in `seat`, standing `at`, was, as shares
/// adding up to one: how nearly it was standing still, going at someone,
/// going for the middle (`middle`), getting out of the way of whoever is
/// nearest (aside or back), or anything else, each falling away quickly
/// either side of dead on.
fn kind_of(seat: usize, at: Vec2, launch: Vec2, stand: &[Option<Vec2>], middle: Vec2) -> [f32; 5] {
    let mut shares = [0.0; 5];
    let Some(way) = launch.try_normalize() else {
        shares[STILL] = 1.0;
        return shares;
    };
    let alike = |along: Option<Vec2>| along.map_or(0.0, |along| ((way.dot(along) + 1.0) * 0.5).powi(8));
    let at_someone = stand
        .iter()
        .enumerate()
        .filter(|&(other, _)| other != seat)
        .filter_map(|(_, there)| *there)
        .map(|there| alike((there - at).try_normalize()))
        .fold(0.0, f32::max);
    let to_nearest = nearest_to(seat, at, stand).and_then(|there| (there - at).try_normalize());
    let to_middle = alike((middle - at).try_normalize().filter(|_| at.distance(middle) > 0.5));
    let out_of_the_way = to_nearest.map_or(0.0, |to| alike(Some(to.perp())).max(alike(Some(-to.perp()))).max(alike(Some(-to))));
    let anything = 0.15;
    let all = at_someone + to_middle + out_of_the_way + anything;
    shares[AT_SOMEONE] = at_someone / all;
    shares[TO_MIDDLE] = to_middle / all;
    shares[OUT_OF_THE_WAY] = out_of_the_way / all;
    shares[ANYTHING] = anything / all;
    shares
}

/// The power a launch was made with, in steps (the inverse of
/// [`super::speed`]).
fn power_of(launch: Vec2) -> f32 {
    launch.length_squared() / (2.0 * ICE * METRES_A_POWER)
}

/// Where whoever stands nearest the player in `seat` (`at`) stands.
fn nearest_to(seat: usize, at: Vec2, stand: &[Option<Vec2>]) -> Option<Vec2> {
    stand
        .iter()
        .enumerate()
        .filter(|&(other, _)| other != seat)
        .filter_map(|(_, there)| *there)
        .min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)))
}

/// Which of `odds` comes up: each as likely as it is big.
pub(super) fn pick(dice: &mut Dice, odds: &[f32]) -> usize {
    let mut left = dice.roll() * odds.iter().sum::<f32>();
    for (which, weight) in odds.iter().enumerate() {
        if *weight > 0.0 && left < *weight {
            return which;
        }
        left -= weight;
    }
    odds.iter().rposition(|weight| *weight > 0.0).unwrap_or(0)
}

/// The power that just brings a slide up against someone this far off, as
/// so many steps of it.
fn touching(far: f32) -> f32 {
    (far - 2.0 * BODY).max(0.0) / METRES_A_POWER
}

/// The turn whose ice is left once `turn` is over: the next; in the last
/// turn, its own (whoever is on it as its slide ends goes in last).
fn after(turn: u16) -> u16 {
    if turn >= LAST_TURN { turn } else { turn + 1 }
}

/// Whether the ice of `turn` is small to one to whom ice no bigger than a
/// disc `small` metres out is ([`SMALL`], [`Temper::small`]).
fn small(floe: &Floe, turn: u16, small: f32) -> bool {
    AREA_RADIUS * floe.across(turn) <= small
}

/// One thing one of the others may do this turn, as one of the computer's
/// players reckons: their launch, and how likely, as so many times.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Likely {
    launch: Vec2,
    odds: f32,
}

/// What the player in `seat` may do this turn, as the one in `me` reckons
/// it, each thing with how likely: standing still; making for the middle of
/// what will be left, the likelier the nearer its edge they stand; stepping
/// out of the way of whoever is nearest them, either side or back, the
/// likelier the nearer they are; going at someone, whoever is near them and
/// near the edge the likeliest and `me` as likely again as its kind
/// expects, as hard as they have been seen to go at someone (once seen, and
/// as much as its level goes by that), as hard as there is on small ice, or
/// some way past touching; or anything. Each also as likely as they have
/// been seen to do it this game ([`Habits::odds`]).
#[allow(clippy::too_many_arguments)]
fn reckon(seat: usize, me: usize, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16, habits: &[Habits], temper: &Temper, sight: &Sight, dice: &mut Dice) -> Vec<Likely> {
    let Some(at) = stand.get(seat).copied().flatten() else {
        return Vec::new();
    };
    let next = after(turn);
    let in_play = stand.iter().flatten().count();
    let habit = habits.get(seat).copied().unwrap_or_default();
    let odds = habit.odds(in_play, sight.remembers);
    let power = |steps: f32| steps.round().clamp(1.0, f32::from(MOST_POWER)) as u8;
    let mut likely = vec![Likely { launch: Vec2::ZERO, odds: odds[STILL] }];
    let middle = floe.middle(next);
    let deep = floe.depth(at, next);
    let danger = if deep <= 0.0 { 1.0 } else { (1.0 - deep / 2.5).clamp(0.0, 1.0) };
    let to_middle = middle - at;
    if to_middle.length() > 0.6 {
        let steps = to_middle.length() / METRES_A_POWER + 0.3 * dice.bell();
        likely.push(Likely {
            launch: launch(to_middle, power(steps)),
            odds: odds[TO_MIDDLE] * (0.4 + 2.6 * danger),
        });
    } else {
        likely[0].odds += odds[TO_MIDDLE];
    }
    if let Some(threat) = nearest_to(seat, at, stand) {
        let near = (1.0 - (threat.distance(at) - 2.0 * BODY) / 6.0).clamp(0.0, 1.0);
        let back = (at - threat).try_normalize().unwrap_or(Vec2::X);
        let room = (AREA_RADIUS * floe.across(turn) / 8.0).clamp(0.3, 1.0);
        let steps = power(dice.around(1.0, 3.5) * room);
        let odds = odds[OUT_OF_THE_WAY] * (0.3 + 1.4 * near);
        likely.push(Likely { launch: launch(back.perp(), steps), odds: 0.4 * odds });
        likely.push(Likely { launch: launch(-back.perp(), steps), odds: 0.4 * odds });
        likely.push(Likely { launch: launch(back, steps), odds: 0.2 * odds });
    }
    let angle = dice.between(0.0, TAU);
    likely.push(Likely {
        launch: launch(Vec2::from_angle(angle), power(dice.between(1.0, 8.0))),
        odds: odds[ANYTHING],
    });
    // Nobody is guessed to slide off by themselves but now and then: what
    // of all that would leave them in the sea or on going ice with everyone
    // else standing is that much less likely (going at someone aside).
    let mut alone = vec![Vec2::ZERO; stand.len()];
    for likely in &mut likely {
        if likely.launch != Vec2::ZERO {
            alone[seat] = likely.launch;
            if !Slide::play_out(stand, &alone, floe, turn).at[seat].is_some_and(|end| floe.holds(end, next)) {
                likely.odds *= SINKS;
            }
        }
    }
    let targets: Vec<(Vec2, f32)> = stand
        .iter()
        .enumerate()
        .filter(|&(other, _)| other != seat)
        .filter_map(|(other, there)| {
            there.map(|there| {
                let exposed = (1.0 - floe.depth(there, next) / 3.0).clamp(0.0, 1.0);
                let far = there.distance(at) / FAR;
                let weight = (0.4 + exposed) / (1.0 + far * far) * if other == me { temper.expects } else { 1.0 };
                (there, weight)
            })
        })
        .collect();
    // Going at someone is as likely as is guessed of them with someone right
    // by them halfway to the edge ([`NEAR_AND_EXPOSED`]), less with nobody
    // near, a little more with several.
    let all: f32 = targets.iter().map(|(_, weight)| weight).sum();
    if all > 0.0 {
        let share = (all / NEAR_AND_EXPOSED).min(MANY_NEAR) / all;
        let hard = habit.hits_with().filter(|_| dice.roll() < sight.remembers);
        let tiny = small(floe, turn, temper.small);
        for (there, weight) in targets {
            let odds = odds[AT_SOMEONE] * weight * share;
            let (steps, full) = match hard {
                Some(hard) => (hard + 0.8 * dice.bell(), 0.0),
                None if tiny => (dice.around(6.0, 10.5), 0.0),
                None => (touching(there.distance(at)) + dice.around(1.0, 3.5), FULL),
            };
            likely.push(Likely {
                launch: launch(there - at, power(steps)),
                odds: odds * (1.0 - full),
            });
            if full > 0.0 {
                likely.push(Likely {
                    launch: launch(there - at, MOST_POWER),
                    odds: odds * full,
                });
            }
        }
    }
    likely.retain(|likely| likely.odds > 0.0);
    likely
}

/// One move one of the computer's players weighs: which way (of length
/// one, or none), how hard, what it leans to it for beside how it plays
/// out, and whether it is aimed at anyone: whether anyone stands near
/// enough its line, as far as it would go alone, to be hit.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Move {
    way: Vec2,
    power: u8,
    leaning: f32,
    aimed: bool,
}

/// One guess at how a turn will go: what everyone else does (a launch for
/// every seat; its own none), how much it counts, and how far its own hand
/// will be off, as it knows its hand: turned so many radians, and so many
/// steps of power more. The first is everyone standing, its hand as heavy
/// as it is apt to be: how each move comes out alone, which counts for
/// nothing beside the rest but says whether it would leave it in the sea
/// for nothing; and on small ice the last is everyone standing again, its
/// hand as light as it is apt to be, which says whether whoever it hits
/// stays on ([`Alone`]). Every move is played out against the same
/// guesses, so that one move does not look better than another by the luck
/// of its guesses.
#[derive(Clone, Debug)]
struct Guess {
    launches: Vec<Vec2>,
    weight: f32,
    alone: Alone,
    turned: f32,
    harder: f32,
}

/// Whether a guess is one of everyone else standing, and which.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Alone {
    /// Not one: the others doing what they may.
    No,
    /// Its hand as heavy as it is apt to be: a shaky hand keeps a step of
    /// power in hand by the edge. And as it means it, where that is another
    /// power (since 2026-12-12): a move that leaves it in the sea or on
    /// going ice as it means it is no surer for a hand that may carry it
    /// further (a step inward off going ice too short to get there, which
    /// only the heavy hand took onto what is left).
    Heavy,
    /// As light as it is apt to be, on small ice: a shaky hand keeps a step
    /// in hand for a knock off too, so that whoever it goes at there goes
    /// off, or is not gone at (since 2026-12-06: as heavy, a Bronze hand
    /// went at people there by the least power, sure of a knock off it had
    /// a step more for, and only pushed them, one decision in ten).
    Light,
}

/// How a move has come out so far: its score, and the chance of its going
/// in and of a knock off of its own, each so much of the guesses' weight;
/// and whether, alone, it went in with nobody knocked off by it, as it means
/// it or with its hand as heavy as it is apt to be.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Tally {
    score: f32,
    weight: f32,
    gone: f32,
    knocks: f32,
    alone_off: bool,
    alone_shoves: bool,
}

/// How one slide came out for the player who weighs it: its score, whether
/// it went in, whether it knocked anyone off, and whether it hit anyone and
/// left them on the ice.
struct Judged {
    score: f32,
    gone: bool,
    knocks: bool,
    shoves: bool,
}

/// A turn's thinking, as far as it has got: every move it weighs, every
/// guess at how the turn will go, and how each move has come out so far, the
/// moves played out against one guess after another.
#[derive(Clone, Debug)]
struct Thinking {
    me: usize,
    start: Vec<Option<Vec2>>,
    /// The island, and the turn: this turn's ice is what the slide is played
    /// on, and the next turn's what is left once it has broken at its end.
    floe: Arc<Floe>,
    turn: u16,
    moves: Vec<Move>,
    guesses: Vec<Guess>,
    tallies: Vec<Tally>,
    played: usize,
    launches: Vec<Vec2>,
}

impl Thinking {
    /// Every move against every guess.
    fn all(&self) -> usize {
        self.moves.len() * self.guesses.len()
    }

    /// Plays on until `due` of them are played (or all), each as `temper`
    /// weighs it.
    fn think(&mut self, due: usize, temper: &Temper) {
        let moves = self.moves.len();
        let due = due.min(self.all());
        while self.played < due {
            let (guess, which) = (&self.guesses[self.played / moves], self.played % moves);
            let move_ = self.moves[which];
            self.launches.copy_from_slice(&guess.launches);
            self.launches[self.me] = shaken(move_.way, move_.power, guess.turned, guess.harder);
            let ending = Slide::play_out(&self.start, &self.launches, &self.floe, self.turn);
            let judged = judge(self.me, &self.start, &ending, &self.floe, self.turn, temper);
            let tally = &mut self.tallies[which];
            match guess.alone {
                Alone::Heavy => {
                    tally.alone_off = judged.gone && !judged.knocks;
                    tally.alone_shoves = judged.shoves;
                    // As it means it too, where the heavy hand made it
                    // another power (since 2026-12-12).
                    let heavy = (f32::from(move_.power) + guess.harder).round().clamp(1.0, f32::from(MOST_POWER)) as u8;
                    if !tally.alone_off && move_.power > 0 && heavy != move_.power {
                        self.launches[self.me] = launch(move_.way, move_.power);
                        let ending = Slide::play_out(&self.start, &self.launches, &self.floe, self.turn);
                        let meant = judge(self.me, &self.start, &ending, &self.floe, self.turn, temper);
                        tally.alone_off = meant.gone && !meant.knocks;
                    }
                }
                // Played last, if the aim leaves it time.
                Alone::Light => tally.alone_shoves = judged.shoves,
                Alone::No => {
                    tally.score += guess.weight * judged.score;
                    tally.weight += guess.weight;
                    tally.gone += if judged.gone { guess.weight } else { 0.0 };
                    tally.knocks += if judged.knocks { guess.weight } else { 0.0 };
                }
            }
            self.played += 1;
        }
    }
}

/// One of the computer's players in a game, in its seat: its kind, how well
/// it sees, its own dice (so that when it thinks has nothing to do with what
/// it thinks), and how far its thinking has got this turn.
#[derive(Clone, Debug)]
pub(super) struct Mind {
    persona: &'static Persona,
    sight: Sight,
    dice: Dice,
    temper: Temper,
    /// When it began thinking this turn (as the aim began, or as someone
    /// left), by the game's clock, and when it means to make up its mind.
    begun: f64,
    means_at: f64,
    thinking: Option<Thinking>,
    decided: bool,
}

impl Mind {
    #[cfg(test)]
    pub(super) fn new(persona: &'static Persona, seed: u64) -> Self {
        Self::at(persona, seed, crate::rank::Tier::BEFORE)
    }

    /// One of `persona` at `competence` (0 Bronze to 1 Grandmaster).
    pub(super) fn at(persona: &'static Persona, seed: u64, competence: f32) -> Self {
        Self {
            persona,
            sight: sight(competence),
            dice: Dice::new(seed),
            temper: Temper::default(),
            begun: 0.0,
            means_at: 0.0,
            thinking: None,
            decided: true,
        }
    }

    pub(super) fn persona(&self) -> &'static Persona {
        self.persona
    }

    /// Whether it has made up its mind this turn.
    pub(super) fn decided(&self) -> bool {
        self.decided
    }

    /// When it makes up its mind this turn, by the game's clock: when it
    /// meant to, or once it has thought everything through
    /// ([`THINK_A_SECOND`]), whichever is later.
    pub(super) fn decides_at(&self) -> f64 {
        self.means_at.max(self.through_at())
    }

    /// When it will have thought everything through this turn, by the
    /// game's clock: the soonest the aim may end for it, however soon the
    /// people at the table are ready ([`super::Game::ready`]).
    pub(super) fn through_at(&self) -> f64 {
        self.thinking.as_ref().map_or(self.begun, |thinking| self.begun + thinking.all() as f64 / THINK_A_SECOND)
    }

    /// Where everyone stood as it laid out what it weighs this turn, while
    /// it thinks: for the tests.
    #[cfg(test)]
    pub(super) fn thinking_on(&self) -> Option<&[Option<Vec2>]> {
        self.thinking.as_ref().map(|thinking| thinking.start.as_slice())
    }

    /// A turn's aim begins, `since`, `secs` long: it throws who it is this
    /// turn and when it means to make up its mind, and lays out what it will
    /// weigh, for the player in `me` with everyone standing as `stand` has
    /// them (none for whoever is out), on `floe`'s ice of `turn`, which
    /// breaks to the next turn's once the turn is over.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn plan(&mut self, me: usize, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16, habits: &[Habits], since: f64, secs: f32) {
        self.temper = Temper::throw(self.persona, &self.sight, &mut self.dice);
        let (soonest, latest) = self.persona.decides;
        self.means_at = since + f64::from(secs * self.dice.around(soonest, latest).clamp(0.03, 0.97));
        self.begun = since;
        self.decided = false;
        self.lay_out(me, stand, floe, turn, habits);
    }

    /// Someone has left the game while it thinks ([`super::Game::leave`]),
    /// at `now`: if it has not made up its mind, it lays out what it weighs
    /// again, with everyone standing as `stand` now has them, as who it is
    /// this turn, and thinks it through from `now`, making up its mind when
    /// it meant to or once it has. Its moves at whoever left, and its
    /// guesses of what they would do, go with them. Once it has made up its
    /// mind it keeps its aim, as a person who has said they are ready keeps
    /// theirs.
    pub(super) fn replan(&mut self, me: usize, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16, habits: &[Habits], now: f64) {
        if self.decided {
            return;
        }
        self.begun = now.max(self.begun);
        self.lay_out(me, stand, floe, turn, habits);
    }

    /// Lays out what it weighs this turn, from the start: every move, and
    /// every guess at how the turn will go, none of them played out yet.
    fn lay_out(&mut self, me: usize, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16, habits: &[Habits]) {
        let (temper, sight) = (self.temper, self.sight);
        let reckoned: Vec<Vec<Likely>> = (0..stand.len())
            .map(|seat| if seat == me { Vec::new() } else { reckon(seat, me, stand, floe, turn, habits, &temper, &sight, &mut self.dice) })
            .collect();
        let moves = self.moves(me, stand, floe, turn, habits, &reckoned);
        let guesses = self.guesses(stand, &reckoned, small(floe, turn, temper.small));
        self.thinking = Some(Thinking {
            me,
            start: stand.to_vec(),
            floe: Arc::clone(floe),
            turn,
            tallies: vec![Tally::default(); moves.len()],
            moves,
            guesses,
            played: 0,
            launches: vec![Vec2::ZERO; stand.len()],
        });
    }

    /// Thinks on as far as the game's clock has come, `clock`:
    /// [`THINK_A_SECOND`] of its moves played out a second since it began.
    pub(super) fn ponder(&mut self, clock: f64) {
        let due = self.due(clock);
        if let Some(thinking) = &mut self.thinking {
            thinking.think(due, &self.temper);
        }
    }

    /// How many of its moves it has played out by `clock`.
    fn due(&self, clock: f64) -> usize {
        ((clock - self.begun).max(0.0) * THINK_A_SECOND) as usize
    }

    /// Makes up its mind at `clock`: thinks on as far as it has by then
    /// (twice through its moves at the least), takes one, and misses by a
    /// little. Its aim: the way (of length one, or none) and the power.
    pub(super) fn decide(&mut self, clock: f64) -> (Vec2, u8) {
        let chosen = self.choose(clock);
        if chosen.power == 0 {
            return (Vec2::ZERO, 0);
        }
        let (turned, harder) = self.miss();
        let way = turn(chosen.way, turned);
        (way, (f32::from(chosen.power) + harder).round().clamp(1.0, f32::from(MOST_POWER)) as u8)
    }

    /// The move it takes at `clock`, as it means it: of the moves it has
    /// weighed, never one that would leave it in the sea or on going ice
    /// with everyone standing (as it means it, or with its hand as heavy as
    /// it is apt to be), unless it is aimed at someone with as much of a
    /// chance of a knock off as it wants; nor, on small ice, one that would
    /// push someone standing and leave them on it (unless every move is one
    /// of those); of the rest, one of the good ones by chance, the better
    /// likelier, as hot as its choosing is this turn.
    fn choose(&mut self, clock: f64) -> Move {
        self.decided = true;
        let due = self.due(clock);
        let Some(mut thinking) = self.thinking.take() else {
            return Move {
                way: Vec2::ZERO,
                power: 0,
                leaning: 0.0,
                aimed: false,
            };
        };
        thinking.think(due.max(LEAST_PASSES * thinking.moves.len()), &self.temper);
        let temper = self.temper;
        let tiny = small(&thinking.floe, thinking.turn, temper.small);
        let totals: Vec<Option<(f32, bool)>> = thinking
            .moves
            .iter()
            .zip(&thinking.tallies)
            .map(|(move_, tally)| {
                (tally.weight > 0.0).then(|| {
                    let for_nothing = tally.alone_off && (!move_.aimed || tally.knocks / tally.weight < temper.need);
                    // On small ice, nobody is pushed but off.
                    let shove = tiny && tally.alone_shoves;
                    (tally.score / tally.weight + move_.leaning, for_nothing || shove)
                })
            })
            .collect();
        let any_but_for_nothing = totals.iter().flatten().any(|(_, for_nothing)| !for_nothing);
        let best = totals
            .iter()
            .flatten()
            .filter(|(_, for_nothing)| !for_nothing || !any_but_for_nothing)
            .map(|(total, _)| *total)
            .fold(f32::MIN, f32::max);
        let heat = temper.heat.max(0.02);
        let odds: Vec<f32> = totals
            .iter()
            .map(|total| match total {
                Some((total, for_nothing)) if (!for_nothing || !any_but_for_nothing) && *total >= best - GOOD * heat => ((total - best) / heat).exp(),
                _ => 0.0,
            })
            .collect();
        thinking.moves[pick(&mut self.dice, &odds)]
    }

    /// How far its hand is off this time: turned so many radians, and so
    /// many steps of power more (or, less than nothing, fewer).
    fn miss(&mut self) -> (f32, f32) {
        (self.dice.bell() * self.temper.wobble, self.temper.overdoes + self.dice.bell() * self.temper.misjudges)
    }

    /// Every move it weighs this turn, for the player in `me` on `floe`'s ice
    /// of `turn`, the next turn's once it has broken, the others reckoned as
    /// `reckoned` has them: standing put; at each of the others, at the least
    /// power that knocks them off if they stand and a step or two more (as
    /// often as it sees a knock off), as hard as there is, and on ice that is
    /// not small a shove (since 2026-12-10, nothing of power 9 or 10 at
    /// anyone further off than [`CLOSE_ENOUGH`] but so often), and as hard
    /// as there is thrown ahead of them ([`lead`]); at where it guesses each
    /// will go; for the middle of
    /// what will be left; aside either way or back out of the way of the two
    /// nearest; and [`RING`] ways all round at three powers. Each but
    /// standing put thought of
    /// as often as it sees ([`Sight`]).
    fn moves(&mut self, me: usize, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16, habits: &[Habits], reckoned: &[Vec<Likely>]) -> Vec<Move> {
        let (temper, sight) = (self.temper, self.sight);
        let dice = &mut self.dice;
        let Some(here) = stand.get(me).copied().flatten() else {
            return vec![Move {
                way: Vec2::ZERO,
                power: 0,
                leaning: 0.0,
                aimed: false,
            }];
        };
        let next = after(turn);
        let tiny = small(floe, turn, temper.small);
        let mine = habits.get(me).copied().unwrap_or_default().shares();
        let unlike = |kind: usize| temper.unlike_itself * (1.0 - mine[kind]);
        let steps = |power: f32| power.round().clamp(1.0, f32::from(MOST_POWER)) as u8;
        let mut others: Vec<(usize, Vec2)> = stand
            .iter()
            .enumerate()
            .filter(|&(seat, _)| seat != me)
            .filter_map(|(seat, there)| there.map(|there| (seat, there)))
            .collect();
        others.sort_by(|a, b| a.1.distance_squared(here).total_cmp(&b.1.distance_squared(here)));
        let in_play = stand.iter().flatten().count();
        let leads = thrown_ahead();
        let exposed = others
            .iter()
            .map(|&(seat, there)| (seat, floe.depth(there, next)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(seat, _)| seat);
        let mut moves = vec![Move {
            way: Vec2::ZERO,
            power: 0,
            leaning: temper.still + unlike(STILL),
            aimed: false,
        }];
        let spots: Vec<Vec2> = others.iter().map(|&(_, there)| there).collect();
        // A move made, and whether it is at anyone: as far as it would go
        // alone it passes near enough someone standing to hit them, or (a
        // charge thrown ahead of someone, since 2026-12-10) it is at where
        // it reckons they go.
        let add_at = |moves: &mut Vec<Move>, way: Vec2, power: u8, leaning: f32, ahead: bool| {
            if let Some(way) = way.try_normalize()
                && !moves.iter().any(|move_| move_.power == power && move_.way.dot(way) > 0.9999)
            {
                let aimed = ahead || aimed_at_anyone(here, way, power, &spots, temper.aimed);
                let leaning = if power >= FULL_FROM { leaning - temper.calm } else { leaning };
                moves.push(Move { way, power, leaning, aimed });
            }
        };
        let add = |moves: &mut Vec<Move>, way: Vec2, power: u8, leaning: f32| add_at(moves, way, power, leaning, false);
        for &(seat, there) in &others {
            let far = there.distance(here);
            if far < 1e-3 {
                continue;
            }
            let way = (there - here) / far;
            let lean = temper.at_people + if Some(seat) == exposed { temper.at_exposed } else { 0.0 } + unlike(AT_SOMEONE);
            // As hard as there is, or a step short of it, straight at where
            // they stand: always thought of until 2026-12-10; since, at
            // someone further off than a thrown way only so often
            // ([`CLOSE_ENOUGH`], [`STRAIGHT_FAR`], [`THROWN_AHEAD`]).
            let still = {
                let odds = habits.get(seat).copied().unwrap_or_default().odds(in_play, sight.remembers);
                odds[STILL] / odds.iter().sum::<f32>().max(1e-3)
            };
            let hard_at_them = !leads || far <= dice.around(CLOSE_ENOUGH.0, CLOSE_ENOUGH.1) || dice.roll() < STRAIGHT_FAR + (1.0 - STRAIGHT_FAR) * still;
            if dice.roll() < sight.sees_knock_offs
                && let Some(least) = least_power(me, way, seat, stand, floe, turn)
            {
                for power in least..=(least + 2).min(MOST_POWER) {
                    if power < FULL_FROM || hard_at_them {
                        add(&mut moves, way, power, lean);
                    }
                }
            }
            if dice.roll() < sight.sees && hard_at_them {
                add(&mut moves, way, MOST_POWER, lean);
            }
            if !tiny && dice.roll() < sight.sees {
                add(&mut moves, way, steps(touching(far) + dice.around(0.5, 2.5)), lean);
            }
            // At where it guesses they go: the likeliest thing they may do
            // but standing, played out with everyone else standing.
            if dice.roll() < sight.sees
                && let Some(goes) = reckoned.get(seat).and_then(|likely| likely.iter().filter(|likely| likely.launch != Vec2::ZERO).max_by(|a, b| a.odds.total_cmp(&b.odds)))
            {
                let mut launches = vec![Vec2::ZERO; stand.len()];
                launches[seat] = goes.launch;
                if let Some(end) = Slide::play_out(stand, &launches, floe, turn).at[seat] {
                    let far = end.distance(here);
                    let power = if tiny { dice.around(6.0, 10.5) } else { touching(far) + dice.around(1.0, 3.0) };
                    add(&mut moves, end - here, steps(power), lean);
                }
            }
            // A full charge thrown ahead of them, at an angle (since
            // 2026-12-10): at where they will be when it gets there, if they
            // do one thing it reckons they may, thrown by how likely it
            // reckons each (as if it guessed which way they will go); where
            // they stand is the straight one, above.
            if leads
                && let Some(likely) = reckoned.get(seat)
            {
                let ahead: Vec<(Vec2, f32)> = likely
                    .iter()
                    .filter(|likely| likely.launch != Vec2::ZERO)
                    .filter_map(|likely| lead(here, MOST_POWER, there, likely.launch).filter(|ahead| ahead.dot(way) <= LEAD_APART.cos()).map(|ahead| (ahead, likely.odds)))
                    .collect();
                if !ahead.is_empty() && dice.roll() < sight.sees {
                    let odds: Vec<f32> = ahead.iter().map(|(_, odds)| *odds).collect();
                    add_at(&mut moves, ahead[pick(dice, &odds)].0, MOST_POWER, lean, true);
                }
            }
        }
        let to_middle = floe.middle(next) - here;
        let out = to_middle.length();
        if out > dice.around(0.3, 0.7) {
            let power = out / METRES_A_POWER;
            for extra in [-1.0, 0.0, 1.0] {
                add(&mut moves, to_middle, steps(power + extra), temper.middle + unlike(TO_MIDDLE));
            }
        }
        let room = (AREA_RADIUS * floe.across(turn) / 8.0).clamp(0.3, 1.0);
        for &(_, there) in others.iter().take(2) {
            let back = (here - there).try_normalize().unwrap_or(Vec2::X);
            for side in [back.perp(), -back.perp()] {
                for power in [1.0, 2.0, 3.5] {
                    if dice.roll() < sight.sees {
                        add(&mut moves, side, steps(power * room), temper.aside + unlike(OUT_OF_THE_WAY));
                    }
                }
            }
            for power in [1.5, 3.0] {
                if dice.roll() < sight.sees {
                    add(&mut moves, back, steps(power * room), temper.aside + unlike(OUT_OF_THE_WAY));
                }
            }
        }
        // Ways all round, from a way thrown: anywhere else to be.
        let from = dice.between(0.0, TAU);
        for k in 0..RING {
            let way = Vec2::from_angle(from + TAU * k as f32 / RING as f32);
            for power in [1.0, 2.5, 4.5] {
                if dice.roll() < sight.sees {
                    add(&mut moves, way, steps(power * room.max(0.6)), unlike(ANYTHING));
                }
            }
        }
        moves
    }

    /// Its guesses at how the turn goes, the others reckoned as `reckoned`
    /// has them: everyone standing first (how each move comes out alone, its
    /// hand as heavy as it is apt to be, and as it means it);
    /// then, if there are no more ways the turn can go than it reads, every
    /// one, each counting as likely as it is; otherwise as many as it reads,
    /// each thrown, everyone doing what they may as likely as each is. In
    /// each but the first, its own hand off as it is.
    fn guesses(&mut self, stand: &[Option<Vec2>], reckoned: &[Vec<Likely>], tiny: bool) -> Vec<Guess> {
        let seats = stand.len();
        // Alone, its hand as heavy as it is apt to be: a shaky hand keeps a
        // step of power in hand by the edge.
        let mut guesses = vec![Guess {
            launches: vec![Vec2::ZERO; seats],
            weight: 0.0,
            alone: Alone::Heavy,
            turned: 0.0,
            harder: (self.temper.overdoes + self.temper.misjudges).max(0.0),
        }];
        let others: Vec<usize> = (0..seats).filter(|&seat| reckoned.get(seat).is_some_and(|likely| !likely.is_empty())).collect();
        let left = stand.iter().flatten().count().max(1);
        let reads = (self.sight.reads * 4 / left).max(2);
        let ways: usize = others.iter().map(|&seat| reckoned[seat].len()).product();
        if others.is_empty() || ways <= reads {
            for index in 0..ways.max(1) {
                let mut launches = vec![Vec2::ZERO; seats];
                let mut weight = 1.0;
                let mut rest = index;
                for &seat in &others {
                    let likely = &reckoned[seat];
                    let it = likely[rest % likely.len()];
                    rest /= likely.len();
                    launches[seat] = it.launch;
                    weight *= it.odds;
                }
                let (turned, harder) = self.miss();
                guesses.push(Guess {
                    launches,
                    weight,
                    alone: Alone::No,
                    turned,
                    harder,
                });
            }
        } else {
            for _ in 0..reads {
                let mut launches = vec![Vec2::ZERO; seats];
                for &seat in &others {
                    let odds: Vec<f32> = reckoned[seat].iter().map(|likely| likely.odds).collect();
                    launches[seat] = reckoned[seat][pick(&mut self.dice, &odds)].launch;
                }
                let (turned, harder) = self.miss();
                guesses.push(Guess {
                    launches,
                    weight: 1.0,
                    alone: Alone::No,
                    turned,
                    harder,
                });
            }
        }
        // On small ice, alone again, its hand as light as it is apt to be.
        if tiny {
            guesses.push(Guess {
                launches: vec![Vec2::ZERO; seats],
                weight: 0.0,
                alone: Alone::Light,
                turned: 0.0,
                harder: (self.temper.overdoes - self.temper.misjudges).min(0.0),
            });
        }
        guesses
    }
}

/// The least power that knocks the player in `target` off what will be left
/// of `floe`'s ice of `turn`, the one in `me` going straight at them along
/// `way` and everyone else standing; none if as hard as there is does not.
fn least_power(me: usize, way: Vec2, target: usize, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16) -> Option<u8> {
    let next = after(turn);
    let mut launches = vec![Vec2::ZERO; stand.len()];
    let mut takes = |power: u8| {
        launches[me] = launch(way, power);
        Slide::play_out(stand, &launches, floe, turn).at[target].is_none_or(|at| !floe.holds(at, next))
    };
    if !takes(MOST_POWER) {
        return None;
    }
    let (mut low, mut high) = (1, MOST_POWER);
    while low < high {
        let middle = (low + high) / 2;
        if takes(middle) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    Some(low)
}

/// Which way to set off with `power` from `here` (of length one) to meet
/// someone standing at `there` who sets off at the same moment at `theirs`
/// (their launch, [`launch`]): toward where they will be at the first moment
/// it has slid as far as that, less the reach of the two bodies; none if it
/// never has (they get away, or it stops short). The ice slows the two
/// alike ([`ICE`]); nobody else, and no edge, is minded: the slide played
/// out against its guesses says how a charge so thrown comes out (since
/// 2026-12-10, [`CLOSE_ENOUGH`]).
fn lead(here: Vec2, power: u8, there: Vec2, theirs: Vec2) -> Option<Vec2> {
    let fast = speed(power);
    let theirs_fast = theirs.length();
    let their_way = if theirs_fast > 1e-3 { theirs / theirs_fast } else { Vec2::ZERO };
    // How far a slide that sets off this fast has gone `secs` in.
    let gone = |fast: f32, secs: f32| {
        let secs = secs.min(fast / ICE);
        fast * secs - 0.5 * ICE * secs * secs
    };
    let mut secs = 0.0;
    while secs <= fast / ICE {
        let then = there + their_way * gone(theirs_fast, secs);
        if gone(fast, secs) + 2.0 * BODY >= then.distance(here) {
            return (then - here).try_normalize();
        }
        secs += LEAD_STEP;
    }
    None
}

/// Whether a move from `here` along `way` with `power` passes near enough
/// anyone standing at `spots` to hit them, as far as it would go alone:
/// within `margin` of touching ([`Temper::aimed`]; the stand-ins count a
/// move made for someone with a metre, `stand_ins`).
fn aimed_at_anyone(here: Vec2, way: Vec2, power: u8, spots: &[Vec2], margin: f32) -> bool {
    let reach = f32::from(power) * METRES_A_POWER;
    spots.iter().any(|&there| {
        let along = (there - here).dot(way).clamp(0.0, reach);
        (here + way * along).distance(there) < 2.0 * BODY + margin
    })
}

/// `way` turned `by` radians about the upright, anticlockwise seen from
/// above as x turns toward z.
fn turn(way: Vec2, by: f32) -> Vec2 {
    let (sin, cos) = by.sin_cos();
    Vec2::new(way.x * cos - way.y * sin, way.x * sin + way.y * cos)
}

/// The launch of a move `way` with `power` by a hand that is off: turned
/// `turned` radians, and `harder` steps of power more. Standing still is
/// standing still, however a hand shakes.
fn shaken(way: Vec2, power: u8, turned: f32, harder: f32) -> Vec2 {
    if power == 0 {
        return Vec2::ZERO;
    }
    launch(turn(way, turned), (f32::from(power) + harder).round().clamp(1.0, f32::from(MOST_POWER)) as u8)
}

/// How a slide came out for the player in `me`, as it weighs it, on
/// `floe`'s ice of `turn`: going in itself costs [`GONE`] knock offs times
/// how careful it is, and nothing else counts then; on the ice, a knock off
/// for each of the others in the sea or standing where the ice will break
/// (it will take them, as the game's own break does: off what will be left,
/// [`Floe::holds`]), a little for leaving the rest near its edge, so much for
/// standing well inside what will be left and clear of everyone, and for
/// being the one left. In the last turn, whoever is on the ice as the slide
/// ends has stayed, and where on it is nothing.
fn judge(me: usize, start: &[Option<Vec2>], ending: &Ending, floe: &Floe, turn: u16, temper: &Temper) -> Judged {
    let last = turn >= LAST_TURN;
    let next = after(turn);
    let on = |seat: usize| ending.at[seat].is_some_and(|at| floe.holds(at, next));
    let safety = |seat: usize| {
        let margin = ending.at[seat].map_or(0.0, |at| floe.depth(at, next));
        if margin > 0.0 { margin / (margin + temper.cushion) } else { 0.0 }
    };
    let mut off = 0;
    let mut hem = 0.0;
    let mut standing = 0;
    let mut crowded = 0.0;
    let mut knocks = false;
    let mut shoves = false;
    for seat in 0..start.len() {
        if seat == me || start[seat].is_none() {
            continue;
        }
        if !on(seat) {
            off += 1;
            knocks |= ending.by[seat] == Some(me);
        } else {
            standing += 1;
            shoves |= ending.by[seat] == Some(me);
            if !last {
                hem += 1.0 - safety(seat);
                if let (Some(mine), Some(theirs)) = (ending.at[me], ending.at[seat]) {
                    let near = (1.0 - mine.distance(theirs) / temper.close).max(0.0);
                    crowded += near * near;
                }
            }
        }
    }
    let gone = !on(me);
    // Gone, whoever it took with it is nothing to it: it is out.
    let score = if gone {
        -KO * temper.risk * GONE
    } else {
        let mut score = KO * off as f32;
        if !last {
            score += HEM * temper.hems * hem + SAFE * temper.keeps_in * safety(me) - CROWD * temper.wary * crowded;
        }
        if standing == 0 && off > 0 {
            score += WIN;
        }
        score
    };
    Judged { score, gone, knocks, shoves }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use bevy::math::Vec3Swizzles;

    use super::*;
    use crate::knock_off::{FIRST_TURN, RADIUS, waiting_spot};

    const AIM_SECS: f32 = 10.0;
    const BRONZE: f32 = 0.0;
    const GRANDMASTER: f32 = 1.0;

    /// The round island 12 m out, as the game was played on until
    /// 2026-11-27, breaking evenly.
    fn round() -> Arc<Floe> {
        Arc::new(Floe::round(RADIUS))
    }

    fn kind(name: &str) -> &'static Persona {
        PERSONAS.iter().find(|kind| kind.name == name).expect("a kind")
    }

    /// The move one of `kind` at `level` in seat `me` means to make (before
    /// its hand misses) from `stand` on `floe`'s ice of `turn`, nothing seen
    /// of anyone yet, having thought it all through.
    fn means(kind: &'static Persona, level: f32, seed: u64, me: usize, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16) -> Move {
        let habits = vec![Habits::default(); stand.len()];
        let mut mind = Mind::at(kind, seed, level);
        mind.plan(me, stand, floe, turn, &habits, 0.0, AIM_SECS);
        mind.choose(mind.decides_at())
    }

    /// How a slide comes out with only the player in `me` moving.
    fn alone(me: usize, move_: Move, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16) -> Ending {
        let mut launches = vec![Vec2::ZERO; stand.len()];
        launches[me] = launch(move_.way, move_.power);
        Slide::play_out(stand, &launches, floe, turn)
    }

    /// Which of the others (by seat) a move from `me` goes straight at.
    fn at_whom(me: usize, move_: Move, stand: &[Option<Vec2>]) -> Option<usize> {
        let here = stand[me]?;
        (move_.power > 0)
            .then(|| (0..stand.len()).filter(|&seat| seat != me).find(|&seat| stand[seat].is_some_and(|there| (there - here).normalize().dot(move_.way) > 0.95)))
            .flatten()
    }

    /// What a move is, of five: standing still, at someone, for the middle
    /// of what will be left, out of the way (aside or back of the nearest),
    /// or anything else.
    fn what(me: usize, move_: Move, stand: &[Option<Vec2>], floe: &Floe, turn: u16) -> usize {
        let here = stand[me].expect("on the ice");
        if move_.power == 0 {
            return STILL;
        }
        if at_whom(me, move_, stand).is_some() {
            return AT_SOMEONE;
        }
        if (floe.middle(after(turn)) - here).try_normalize().is_some_and(|to| to.dot(move_.way) > 0.95) {
            return TO_MIDDLE;
        }
        let nearest = nearest_to(me, here, stand).expect("someone");
        if (nearest - here).normalize().dot(move_.way) < 0.4 {
            return OUT_OF_THE_WAY;
        }
        ANYTHING
    }

    /// Two near each other with one far off, on the round island's fourth
    /// turn's ice (7.4 m out, breaking to 6.3): the one beside it near the
    /// edge.
    fn three_on_the_ice() -> Vec<Option<Vec2>> {
        vec![Some(Vec2::new(2.6, 1.0)), Some(Vec2::new(5.0, 1.8)), Some(Vec2::new(-3.0, -2.5))]
    }

    /// A panel of how the turn may go from `stand` for the player in `me`
    /// on `floe`'s ice of `turn`: what the others do, thrown sixty times as
    /// a Grandmaster reckons it, nothing seen of them yet; the same panel
    /// for every move measured against it.
    fn panel(me: usize, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16) -> Vec<Vec<Vec2>> {
        let habits = vec![Habits::default(); stand.len()];
        let seeing = sight(GRANDMASTER);
        let temper = Temper::throw(kind("counter"), &seeing, &mut Dice::new(1));
        let mut dice = Dice::new(2);
        let reckoned: Vec<Vec<Likely>> = (0..stand.len())
            .map(|seat| if seat == me { Vec::new() } else { reckon(seat, me, stand, floe, turn, &habits, &temper, &seeing, &mut dice) })
            .collect();
        (0..60)
            .map(|_| {
                reckoned
                    .iter()
                    .map(|likely| {
                        let odds: Vec<f32> = likely.iter().map(|likely| likely.odds).collect();
                        if likely.is_empty() { Vec2::ZERO } else { likely[pick(&mut dice, &odds)].launch }
                    })
                    .collect()
            })
            .collect()
    }

    /// How risky a move by the player in `me` is, and what it is worth,
    /// against `panel`: how often it goes in, and how many of the others it
    /// knocks off itself, on average.
    fn measured(me: usize, move_: Move, stand: &[Option<Vec2>], floe: &Arc<Floe>, turn: u16, panel: &[Vec<Vec2>]) -> (f32, f32) {
        let next = after(turn);
        let (mut gone, mut knocks) = (0.0, 0.0);
        for launches in panel {
            let mut launches = launches.clone();
            launches[me] = shaken(move_.way, move_.power, 0.0, 0.0);
            let ending = Slide::play_out(stand, &launches, floe, turn);
            let off = |seat: usize| !ending.at[seat].is_some_and(|at| floe.holds(at, next));
            gone += if off(me) { 1.0 } else { 0.0 };
            knocks += (0..stand.len()).filter(|&seat| seat != me && stand[seat].is_some() && off(seat) && ending.by[seat] == Some(me)).count() as f32;
        }
        (gone / panel.len() as f32, knocks / panel.len() as f32)
    }

    #[test]
    fn a_full_charge_thrown_ahead_of_someone_meets_them_as_they_go() {
        // Hajun, 2026-12-10: "it should try to more do it at a angle rather
        // than head on, as if its like predicting a player to go a certain
        // direction, so that it will collide at the mutual angular distance
        // at full charge". Someone 7 m off: standing, the charge is straight
        // at them; going across, or partly back toward it, it is thrown
        // ahead of them, to their side, and the two meet as they slide.
        let here = Vec2::ZERO;
        let there = Vec2::new(7.0, 0.0);
        let floe = Arc::new(Floe::round(30.0));
        let stand = [Some(here), Some(there)];
        let straight = lead(here, MOST_POWER, there, Vec2::ZERO).expect("within reach");
        assert!(straight.dot(Vec2::X) > 0.9999, "{straight}");
        for (theirs, side) in [(launch(Vec2::Y, 5), 1.0), (launch(-Vec2::Y, 8), -1.0), (launch(Vec2::new(-1.0, 1.0), 6), 1.0), (launch(Vec2::new(1.0, -0.4), 4), -1.0)] {
            let ahead = lead(here, MOST_POWER, there, theirs).expect("within reach");
            assert!(ahead.y * side > 0.1, "{ahead} for {theirs}");
            let ending = Slide::play_out(&stand, &[launch(ahead, MOST_POWER), theirs], &floe, FIRST_TURN);
            assert_eq!(ending.by[1], Some(0), "{ahead} for {theirs}: they never met");
            // Thrown straight at where they stood, it would have missed
            // them, or only brushed them.
            let straight = Slide::play_out(&stand, &[launch(Vec2::X, MOST_POWER), theirs], &floe, FIRST_TURN);
            assert_ne!(straight.by[1], Some(0), "for {theirs}: straight met them as well");
        }
        // Nothing it can meet: someone going straight away as hard as there
        // is, or standing further off than it slides.
        assert_eq!(lead(here, MOST_POWER, there, launch(Vec2::X, MOST_POWER)), None);
        assert_eq!(lead(here, MOST_POWER, Vec2::new(25.0, 0.0), Vec2::ZERO), None);
    }

    #[test]
    fn how_bold_is_thrown_for_every_decision_and_the_choices_spread() {
        // Hajun: "it should still be a bit random and probabilities rather
        // than deterministic, especially regarding risk/reward ratio, for
        // each decision, so that it isnt always going for the middle
        // risk/reward ratio but somtime more risky, sometime less risky".
        // One position, many decisions of each kind at Grandmaster, each
        // move measured against one panel of how the turn may go (how often
        // it goes in, how many it knocks off): how bold each is is thrown
        // every time, the risk taken spreads, the bolder take more of it and
        // get more for it, and the kinds differ.
        let (stand, floe) = (three_on_the_ice(), round());
        let panel = panel(0, &stand, &floe, 4);
        let mut all = [0u32; 5];
        let mut decisions: Vec<(f32, f32, f32)> = Vec::new();
        let mut by_kind = Vec::new();
        for persona in &PERSONAS {
            let mut done = [0u32; 5];
            let mut bold = (f32::MAX, f32::MIN);
            let mut risks = Vec::new();
            // Each move chosen, which way (of sixteen) and how hard, and how
            // many times.
            let mut chosen: Vec<((i32, u8), u32)> = Vec::new();
            for seed in 0..120 {
                let habits = vec![Habits::default(); 3];
                let mut mind = Mind::at(persona, seed * 7919 + 13, GRANDMASTER);
                mind.plan(0, &stand, &floe, 4, &habits, 0.0, AIM_SECS);
                let boldness = mind.temper.bold;
                bold = (bold.0.min(boldness), bold.1.max(boldness));
                let move_ = mind.choose(mind.decides_at());
                let sector = if move_.power == 0 { -1 } else { ((move_.way.y.atan2(move_.way.x) / std::f32::consts::TAU * 16.0).round() as i32).rem_euclid(16) };
                match chosen.iter_mut().find(|(key, _)| *key == (sector, move_.power)) {
                    Some((_, times)) => *times += 1,
                    None => chosen.push(((sector, move_.power), 1)),
                }
                done[what(0, move_, &stand, &floe, 4)] += 1;
                let (risk, reward) = measured(0, move_, &stand, &floe, 4, &panel);
                risks.push(risk);
                decisions.push((boldness, risk, reward));
            }
            risks.sort_by(f32::total_cmp);
            let tenth = |at: usize| risks[(risks.len() - 1) * at / 10];
            println!(
                "{:<8} still {:>3} at someone {:>3} middle {:>3} out of the way {:>3} else {:>3}; bold {:.2} to {:.2}; risk by tenths {:.2} {:.2} {:.2} {:.2} {:.2}",
                persona.name, done[0], done[1], done[2], done[3], done[4], bold.0, bold.1, tenth(0), tenth(1), tenth(5), tenth(9), tenth(10)
            );
            // Every kind is bold and careful by turns, and one time in five
            // or more takes a good deal more risk than it mostly does, or a
            // good deal less.
            assert!(bold.1 - bold.0 > 0.3, "{}: {bold:?}", persona.name);
            // No one move, which way and how hard, is chosen more than four
            // times in five, and moves of four powers or more are (the
            // checker's, 2026-12-06: the risk spreading can hide one move
            // chosen nearly always).
            chosen.sort_by(|a, b| b.1.cmp(&a.1));
            let mut powers: Vec<u8> = chosen.iter().map(|&((_, power), _)| power).collect();
            powers.sort_unstable();
            powers.dedup();
            println!("{:<8} {} moves, the commonest {:?}; powers {powers:?}", persona.name, chosen.len(), &chosen[..chosen.len().min(3)]);
            assert!(chosen[0].1 * 5 <= 120 * 4, "{}: {chosen:?}", persona.name);
            assert!(powers.len() >= 4, "{}: {chosen:?}", persona.name);
            let mostly = tenth(5);
            let other = risks.iter().filter(|&&risk| (risk - mostly).abs() >= 0.05).count();
            assert!(other * 5 >= risks.len(), "{}: {risks:?}", persona.name);
            for (all, done) in all.iter_mut().zip(done) {
                *all += done;
            }
            by_kind.push(done);
        }
        let count = decisions.len();
        let mut risks: Vec<f32> = decisions.iter().map(|it| it.1).collect();
        risks.sort_by(f32::total_cmp);
        decisions.sort_by(|a, b| a.0.total_cmp(&b.0));
        let third = count / 3;
        let mean = |part: &[(f32, f32, f32)]| {
            let n = part.len().max(1) as f32;
            (part.iter().map(|it| it.1).sum::<f32>() / n, part.iter().map(|it| it.2).sum::<f32>() / n)
        };
        let (careful, boldest) = (mean(&decisions[..third]), mean(&decisions[count - third..]));
        println!(
            "all: {all:?}; risk by tenths {:.2} {:.2} {:.2}; the most careful third goes in {:.2} and knocks off {:.2}, the boldest {:.2} and {:.2}",
            risks[count / 10],
            risks[count / 2],
            risks[count * 9 / 10],
            careful.0,
            careful.1,
            boldest.0,
            boldest.1
        );
        // Over them all, a good deal less than the middle of it one time in
        // twenty or more, and a good deal more.
        let mostly = risks[count / 2];
        let (less, more) = (risks.iter().filter(|&&risk| risk <= mostly - 0.05).count(), risks.iter().filter(|&&risk| risk >= mostly + 0.05).count());
        assert!(less * 20 >= count && more * 20 >= count, "{less} less, {more} more of {count}");
        // The boldest third go in more often than the most careful by a
        // good deal (a thirtieth of the time while they were a little
        // calmer on 2026-12-10, [`A_LITTLE_CALMER`]: 0.19 to 0.14), and knock
        // off more for it.
        assert!(boldest.0 > careful.0 + 0.05 && boldest.1 > careful.1, "careful {careful:?}, boldest {boldest:?}");
        // And the kinds differ: the hunter goes at someone more than the
        // dodger.
        let (hunter, dodger) = (by_kind[0], by_kind[2]);
        assert!(hunter[AT_SOMEONE] > dodger[AT_SOMEONE] + 6, "hunter {hunter:?}, dodger {dodger:?}");
    }

    #[test]
    fn nobody_slides_off_for_nothing() {
        // On the round island and islands of blobmaker's, everyone where
        // they arrive and then anywhere on the ice in later turns: whatever
        // one means to do, if it would leave it in the sea or on ice that
        // goes with everyone else standing, it is for someone, near its
        // line (as the stand-ins count it).
        let floes: Vec<Arc<Floe>> = std::iter::once(round()).chain((0..6).map(|seed| Arc::new(Floe::thrown(seed + 100)))).collect();
        let mut dice = Dice::new(5);
        let (mut made, mut for_nothing) = (0, 0);
        for (which, floe) in floes.iter().enumerate() {
            for turn in [FIRST_TURN, 3, 6] {
                let stand: Vec<Option<Vec2>> = if turn == FIRST_TURN {
                    (0..4).map(|seat| Some(waiting_spot(seat, floe).0.xz())).collect()
                } else {
                    anywhere(&mut dice, floe, turn, 4)
                };
                for persona in &PERSONAS {
                    for level in [BRONZE, GRANDMASTER] {
                        for seed in 0..3 {
                            let move_ = means(persona, level, seed * 31 + which as u64, 0, &stand, floe, turn);
                            made += 1;
                            let ending = alone(0, move_, &stand, floe, turn);
                            if ending.at[0].is_some_and(|at| floe.holds(at, after(turn))) {
                                continue;
                            }
                            let here = stand[0].unwrap();
                            let reach = f32::from(move_.power) * METRES_A_POWER;
                            let near_the_line = stand.iter().skip(1).flatten().any(|&there| {
                                let along = (there - here).dot(move_.way).clamp(0.0, reach);
                                (here + move_.way * along).distance(there) < 2.0 * BODY + 1.0
                            });
                            if !near_the_line {
                                for_nothing += 1;
                                println!("island {which} turn {turn} {} at {level}: {move_:?} from {here}", persona.name);
                            }
                        }
                    }
                }
            }
        }
        println!("{for_nothing} of {made} for nothing");
        assert!(for_nothing * 200 <= made, "{for_nothing} of {made}");
    }

    /// `count` spots thrown on `floe`'s ice of `turn`, each well apart.
    fn anywhere(dice: &mut Dice, floe: &Floe, turn: u16, count: usize) -> Vec<Option<Vec2>> {
        let mut spots: Vec<Vec2> = Vec::new();
        let reach = floe.furthest_in(turn);
        for _ in 0..10_000 {
            if spots.len() == count {
                break;
            }
            let at = Vec2::new(dice.between(-reach, reach), dice.between(-reach, reach));
            if floe.depth(at, turn) > 0.4 && spots.iter().all(|spot| spot.distance(at) > 1.6) {
                spots.push(at);
            }
        }
        spots.into_iter().map(Some).collect()
    }

    #[test]
    fn a_knock_off_all_but_certain_is_taken_by_the_strong_nearly_always_and_by_the_weak_often() {
        // Someone a hand inside what will be left of the round island's
        // second turn (10.2 m out, breaking to 8.7), and one of the
        // computer's right behind them, further in: from that near, nothing
        // they do takes them out of the way of a push.
        let floe = round();
        let stand = vec![Some(Vec2::new(6.7, 0.4)), Some(Vec2::new(8.3, 0.3)), Some(Vec2::new(-6.0, 3.0)), Some(Vec2::new(-4.0, -6.0))];
        let taken = |level: f32| {
            let mut taken = 0;
            let mut made = 0;
            for persona in &PERSONAS {
                for seed in 0..40 {
                    let move_ = means(persona, level, seed, 0, &stand, &floe, 2);
                    made += 1;
                    // Taken: alone, it knocks them off and stays on, at
                    // whatever angle (as the stand-ins count it).
                    let ending = alone(0, move_, &stand, &floe, 2);
                    let on = |seat: usize| ending.at[seat].is_some_and(|at| floe.holds(at, 3));
                    if !on(1) && ending.by[1] == Some(0) && on(0) {
                        taken += 1;
                    }
                }
            }
            taken as f32 / made as f32
        };
        let (bronze, grandmaster) = (taken(BRONZE), taken(GRANDMASTER));
        println!("taken: Bronze {:.0}%, Grandmaster {:.0}%", bronze * 100.0, grandmaster * 100.0);
        assert!(grandmaster >= 0.85, "Grandmaster {grandmaster}");
        assert!(bronze >= 0.45 && bronze < grandmaster, "Bronze {bronze}");
    }

    #[test]
    fn on_small_ice_nobody_shoves() {
        // The round island's eighth turn: 3.9 m out. Going at someone there
        // is going as hard as knocks them off, or not at all (Hajun).
        let floe = round();
        assert!(small(&floe, 8, SMALL.0));
        let stand = vec![Some(Vec2::new(1.0, 0.5)), Some(Vec2::new(-1.3, 0.3)), Some(Vec2::new(0.4, -2.2))];
        let (mut made, mut shoves, mut at_someone) = (0, 0, 0);
        for persona in &PERSONAS {
            for level in [BRONZE, GRANDMASTER] {
                for seed in 0..30 {
                    let move_ = means(persona, level, seed, 0, &stand, &floe, 8);
                    made += 1;
                    if let Some(seat) = at_whom(0, move_, &stand) {
                        at_someone += 1;
                        let ending = alone(0, move_, &stand, &floe, 8);
                        if ending.at[seat].is_some_and(|at| floe.holds(at, 9)) {
                            shoves += 1;
                        }
                    }
                }
            }
        }
        println!("{at_someone} of {made} at someone, {shoves} of them shoves");
        assert!(shoves * 30 <= made, "{shoves} shoves of {made}");
    }

    #[test]
    fn with_one_other_left_the_hunter_goes_at_them_and_the_dodger_out_of_the_way() {
        // Two left either side of the middle of the round island's fourth
        // turn's ice.
        let (stand, floe) = (vec![Some(Vec2::new(2.0, 0.5)), Some(Vec2::new(-2.0, -0.5))], round());
        let does = |name: &str| {
            let mut done = [0u32; 5];
            for seed in 0..100 {
                done[what(0, means(kind(name), GRANDMASTER, seed, 0, &stand, &floe, 4), &stand, &floe, 4)] += 1;
            }
            println!("{name:<8} {done:?}");
            done
        };
        let (hunter, dodger) = (does("hunter"), does("dodger"));
        assert!(hunter[AT_SOMEONE] > dodger[AT_SOMEONE] + 10, "hunter {hunter:?}, dodger {dodger:?}");
        assert!(dodger[OUT_OF_THE_WAY] + dodger[TO_MIDDLE] > hunter[OUT_OF_THE_WAY] + hunter[TO_MIDDLE], "hunter {hunter:?}, dodger {dodger:?}");
    }

    #[test]
    fn the_levels_differ_in_how_well_they_see_not_in_how_much_of_a_machine() {
        let (stand, floe) = (three_on_the_ice(), round());
        let laid_out = |level: f32| {
            let (mut moves, mut guesses, mut wobble, mut heat) = (0, 0, 0.0, 0.0);
            for seed in 0..60 {
                let mut mind = Mind::at(kind("sniper"), seed, level);
                mind.plan(0, &stand, &floe, 4, &[Habits::default(); 3], 0.0, AIM_SECS);
                let thinking = mind.thinking.as_ref().unwrap();
                moves += thinking.moves.len();
                guesses += thinking.guesses.len();
                wobble += mind.temper.wobble;
                heat += mind.temper.heat;
            }
            (moves as f32 / 60.0, guesses as f32 / 60.0, wobble / 60.0, heat / 60.0)
        };
        let (bronze, grandmaster) = (laid_out(BRONZE), laid_out(GRANDMASTER));
        println!("moves, guesses, wobble, heat: Bronze {bronze:?}, Grandmaster {grandmaster:?}");
        assert!(grandmaster.0 > 1.4 * bronze.0, "{bronze:?} {grandmaster:?}");
        assert!(grandmaster.1 > 2.0 * bronze.1, "{bronze:?} {grandmaster:?}");
        assert!(grandmaster.2 * 4.0 < bronze.2, "{bronze:?} {grandmaster:?}");
        // As hot at choosing at every level.
        assert!((grandmaster.3 - bronze.3).abs() < 0.2 * bronze.3, "{bronze:?} {grandmaster:?}");
    }

    #[test]
    fn a_turn_s_thinking_is_spread_over_the_aim_a_little_at_a_time() {
        // The most a turn takes: four on the ice, at Grandmaster, which
        // weighs the most moves against the most guesses. Here, in a test
        // built with little optimising; a phone's build is optimised fully.
        let stand: Vec<Option<Vec2>> = vec![Some(Vec2::new(3.0, 2.0)), Some(Vec2::new(-4.0, 1.0)), Some(Vec2::new(1.0, -5.0)), Some(Vec2::new(-2.0, -2.0))];
        let habits = vec![Habits::default(); 4];
        let floe = round();
        // Each piece is timed three times over, on copies of the mind as it
        // stood, and the quickest of the three taken. Every test runs on a
        // thread of its own beside the others, and a thread the machine puts
        // aside for another waits a whole slice of its time (on Windows about
        // 16 ms) in the middle of whatever it was doing: timed once, a step
        // run beside the whole-games tests took 15 ms in the middle of twenty
        // turns (2026-12-06, twice), and 0.2 ms alone. The three copies do
        // the same, the mind's dice being its own; the last goes on.
        fn quickest(mind: &Mind, mut what: impl FnMut(&mut Mind)) -> (Mind, f64) {
            let (mut best, mut last) = (f64::INFINITY, None);
            for _ in 0..3 {
                let mut copy = mind.clone();
                let began = Instant::now();
                what(&mut copy);
                best = best.min(began.elapsed().as_secs_f64());
                last = Some(copy);
            }
            (last.expect("three times over"), best)
        }
        // What a step may think, by the game's clock: however long it takes
        // on whatever machine, never more than a sixtieth of a second's
        // share (and one, for the clock's arithmetic).
        let share = (THINK_A_SECOND / 60.0).ceil() as usize + 1;
        let (mut planned, mut worst, mut whole, mut through) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for seed in 0..20 {
            let (mut mind, took) = quickest(&Mind::at(kind("counter"), seed, GRANDMASTER), |mind| {
                mind.plan(0, &stand, &floe, 3, &habits, 0.0, AIM_SECS);
            });
            planned.push(took);
            through.push(mind.thinking.as_ref().unwrap().all() as f64 / THINK_A_SECOND);
            // Stepped as a server steps, sixty times a second.
            let (mut most, mut all) = (0.0f64, 0.0f64);
            let mut clock = 0.0;
            while mind.thinking.as_ref().is_some_and(|thinking| thinking.played < thinking.all()) {
                clock += 1.0 / 60.0;
                let before = mind.thinking.as_ref().unwrap().played;
                let (next, took) = quickest(&mind, |mind| mind.ponder(clock));
                mind = next;
                let thought = mind.thinking.as_ref().unwrap().played - before;
                assert!(thought <= share, "a step at {clock} s played {thought} moves out, more than {share}");
                most = most.max(took);
                all += took;
            }
            let (_, took) = quickest(&mind, |mind| {
                mind.decide(clock);
            });
            worst.push(most.max(took));
            whole.push(all + planned[planned.len() - 1]);
        }
        let middle = |took: &mut Vec<f64>| {
            took.sort_by(f64::total_cmp);
            took[took.len() / 2]
        };
        let (planned, worst, whole, through) = (middle(&mut planned), middle(&mut worst), middle(&mut whole), middle(&mut through));
        println!(
            "laying a turn out took {:.2} ms, its longest step {:.2} ms and the whole of it {:.2} ms (the middle of twenty); thought through {:.2} s into the aim",
            planned * 1000.0,
            worst * 1000.0,
            whole * 1000.0,
            through
        );
        // The middle of twenty, not the longest: a test run beside a build
        // has the odd turn held up by whatever else the machine is doing,
        // even the quickest of three.
        assert!(planned < 0.005 && worst < 0.003 && whole < 0.06, "{planned} {worst} {whole}");
        assert!(through < 2.5, "{through} s");
    }

    #[test]
    fn thinking_again_without_someone_leaves_nothing_of_them() {
        let floe = round();
        let stand: Vec<Option<Vec2>> = (0..4).map(|seat| Some(waiting_spot(seat, &floe).0.xz())).collect();
        let habits = vec![Habits::default(); 4];
        let mut left = stand.clone();
        left[0] = None;
        for persona in &PERSONAS {
            let mut mind = Mind::new(persona, 17);
            mind.plan(1, &stand, &floe, 1, &habits, 100.0, AIM_SECS);
            let temper = mind.temper;
            mind.ponder(100.01);
            mind.replan(1, &left, &floe, 1, &habits, 100.05);
            // Who it is this turn as it was; it makes up its mind when it
            // meant to, or once it has thought again, never sooner.
            assert_eq!((mind.temper, mind.decided), (temper, false), "{}", persona.name);
            assert!(mind.decides_at() >= mind.means_at && mind.decides_at() > 100.05, "{}", persona.name);
            let thinking = mind.thinking.as_ref().unwrap();
            assert_eq!(thinking.start, left, "{}", persona.name);
            assert_eq!(thinking.played, 0, "{}", persona.name);
            assert!(thinking.tallies.iter().all(|tally| *tally == Tally::default()), "{}", persona.name);
            // Nobody guessed at, nor gone at, for the seat that is empty.
            assert!(thinking.guesses.iter().all(|guess| guess.launches[0] == Vec2::ZERO), "{}", persona.name);
            // Once it has made up its mind, it keeps it.
            mind.decide(mind.decides_at());
            mind.replan(1, &stand, &floe, 1, &habits, 101.0);
            assert!(mind.decided && mind.thinking.is_none(), "{}", persona.name);
        }
    }

    #[test]
    fn how_far_it_has_thought_goes_by_the_clock_alone() {
        // However the steps fall, by the same moment it has thought as far.
        let (stand, floe) = (three_on_the_ice(), round());
        let habits = vec![Habits::default(); 3];
        let thought = |steps: &[f64]| {
            let mut mind = Mind::at(kind("feinter"), 9, GRANDMASTER);
            mind.plan(0, &stand, &floe, 4, &habits, 50.0, AIM_SECS);
            for &clock in steps {
                mind.ponder(clock);
            }
            let thinking = mind.thinking.clone().unwrap();
            (thinking.played, thinking.tallies, mind.decide(50.4))
        };
        let even: Vec<f64> = (1..=24).map(|step| 50.0 + f64::from(step) / 60.0).collect();
        let stalled = [50.05, 50.39, 50.4];
        assert_eq!(thought(&even), thought(&stalled));
        assert!(thought(&even).0 > 200, "{}", thought(&even).0);
    }

    #[test]
    fn what_someone_does_is_seen_for_what_it_is() {
        // Seat 0 at (5, 0), its nearest an eighth of the turn off the way to
        // the middle and another off to the side: each way it might go is
        // mostly one thing.
        let stand = [Some(Vec2::new(5.0, 0.0)), Some(Vec2::new(5.0 - 2.12, 2.12)), Some(Vec2::new(3.3, 9.8))];
        let seen = |launch: Vec2| {
            let mut habits = Habits::default();
            habits.saw(0, stand[0].unwrap(), launch, &stand, Vec2::ZERO);
            habits.seen
        };
        let mostly = |seen: [f32; 5]| (0..5).max_by(|&a, &b| seen[a].total_cmp(&seen[b])).unwrap();
        assert_eq!(seen(Vec2::ZERO)[STILL], 1.0);
        let at = seen(Vec2::new(-6.0, 6.0));
        assert!(mostly(at) == AT_SOMEONE && at[AT_SOMEONE] > 0.6, "{at:?}");
        let far = seen(Vec2::new(-1.9, 10.8));
        assert!(mostly(far) == AT_SOMEONE, "{far:?}");
        let middle = seen(Vec2::new(-6.0, 0.0));
        assert!(mostly(middle) == TO_MIDDLE, "{middle:?}");
        let aside = seen(Vec2::new(4.0, 4.0));
        assert!(mostly(aside) == OUT_OF_THE_WAY && aside[OUT_OF_THE_WAY] > 0.7, "{aside:?}");
        // What was seen lately counts most.
        let mut habits = Habits::default();
        habits.saw(0, stand[0].unwrap(), Vec2::ZERO, &stand, Vec2::ZERO);
        habits.saw(0, stand[0].unwrap(), Vec2::new(-6.0, 6.0), &stand, Vec2::ZERO);
        assert!(habits.seen[STILL] < 1.0 && habits.seen[AT_SOMEONE] > 0.6, "{:?}", habits.seen);
        // With fewer left, going at someone is guessed likelier.
        assert!(habits.odds(2, 1.0)[AT_SOMEONE] > habits.odds(4, 1.0)[AT_SOMEONE]);
        // Someone who steps aside and then charges, turn after turn, is
        // guessed to charge after stepping aside, hard as they charge; and
        // not by one who goes by what anyone would do.
        let mut habits = Habits::default();
        let charge = launch(Vec2::new(-2.12, 2.12), MOST_POWER);
        for _ in 0..3 {
            habits.saw(0, stand[0].unwrap(), Vec2::new(4.0, 4.0), &stand, Vec2::ZERO);
            habits.saw(0, stand[0].unwrap(), charge, &stand, Vec2::ZERO);
        }
        habits.saw(0, stand[0].unwrap(), Vec2::new(4.0, 4.0), &stand, Vec2::ZERO);
        // As many of each in blocks, the asides last, are guessed less to
        // be followed by a charge.
        let mut blocks = Habits::default();
        for _ in 0..3 {
            blocks.saw(0, stand[0].unwrap(), charge, &stand, Vec2::ZERO);
        }
        for _ in 0..4 {
            blocks.saw(0, stand[0].unwrap(), Vec2::new(4.0, 4.0), &stand, Vec2::ZERO);
        }
        let ratio = |habits: &Habits| {
            let odds = habits.odds(4, 1.0);
            odds[AT_SOMEONE] / odds[OUT_OF_THE_WAY]
        };
        let odds = habits.odds(4, 1.0);
        assert!(odds[AT_SOMEONE] > odds[OUT_OF_THE_WAY] && ratio(&habits) > 1.3 * ratio(&blocks), "{odds:?}, {:?}", blocks.odds(4, 1.0));
        assert!(habits.hits_with().is_some_and(|power| power > 9.0), "{:?}", habits.hits_with());
        assert_eq!(habits.odds(4, 0.0), Habits::default().odds(4, 0.0));
    }

    #[test]
    fn the_kinds_are_dealt_by_the_seed_no_two_alike_at_a_table() {
        let mut met = [0u32; PERSONAS.len()];
        for seed in 0..300 {
            let at_the_table: Vec<&str> = (0..4).map(|seat| persona_for(seed, seat).name).collect();
            for (one, name) in at_the_table.iter().enumerate() {
                assert!(!at_the_table[..one].contains(name), "seed {seed}: {at_the_table:?}");
                met[PERSONAS.iter().position(|kind| kind.name == *name).unwrap()] += 1;
            }
            assert_eq!(persona_for(seed, 2), persona_for(seed, 2));
        }
        assert!(met.iter().all(|&times| times > 120), "{met:?}");
    }
}
