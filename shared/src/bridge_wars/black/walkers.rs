//! The Black Market's two walkers (since 2026-12-13, the `minions` lane):
//! the Knight and the Graveyard's zombies (*ghouls* in code, to keep them
//! apart from sudden death's), one mind for both kinds and for both hosts,
//! the server's `Game` online and the device's own game offline, as sudden
//! death's zombies have one ([`crate::horde`], which this is after).
//!
//! * **Whom it goes for** ([`Minds::step`]): the nearest enemy character
//!   (a player, a Knight or a ghoul of another team: never a car, never
//!   anyone unseen, never sudden death's zombies, which are nobody's
//!   enemy) within its sight, with a way to them over land and planks
//!   ([`Nav::connected`]). A ghoul sees [`GHOUL_SIGHT`] and with nobody
//!   there stands where it is (Hajun: "autopathfind toward nearest enemy
//!   only if there is a nearest enemy within view, otherwise they just
//!   stand there"). A Knight sees [`KNIGHT_SIGHT`] round itself, goes for
//!   nobody further than [`KNIGHT_LEASH`] from its owner and lets go of
//!   whoever it is after once either is (the integrator's), and with
//!   nobody to fight keeps [`KNIGHT_KEEPS`] from its owner (Hajun: "it
//!   follows u ... and attacks nearby enemies within its vision radius").
//!   With its owner dead it fights on where it is.
//! * **A Knight that guards** (since 2026-12-15, Hajun's:
//!   [`super::knight::GUARDS`], [`Post`]): never by its owner, but about
//!   its team's island. It goes for whoever of another team is at its
//!   standing anchor first, and then for the nearest who is on the
//!   island's land or a little way off it on a bridge ([`GUARD_REACH`],
//!   thrown each time it looks: Hajun's "staying in ur island or very near
//!   like on bridge and fight defenders who come near"), lets go of
//!   whoever goes further, and with nobody there strolls about the island,
//!   now by its anchor and now anywhere on it, standing a while here and
//!   there looking out ([`ROAM_STANDS`]); off its island with nobody to
//!   fight, back at a run. All of that mine but the island and the bridge.
//! * **How it gets there**: straight where a body can walk straight
//!   ([`Nav::line`]), and otherwise along a way found over the squares
//!   ([`Nav::path`]), found again now and then, thrown; with no way it
//!   stands and tries again a moment later ("Where it cannot follow, it
//!   waits and tries again"). A Knight left with no way to its owner and
//!   ground a jump off toward them jumps it, as one of the computer's
//!   players jumps a gap ([`crate::bots`]), further with its owner's leap
//!   potion. Like any body it never walks off an edge
//!   ([`crate::bots::Body::step`]): a knock takes it off one, and the void
//!   has it.
//! * **Its blow**: whoever it is after, in its reach and about as high as
//!   it is, no oftener than [`HITS_EVERY`] (a ghoul's [`GHOUL_HITS_EVERY`]):
//!   what the blow takes and how it knocks are its host's to deal, through
//!   the one function every blow of the kind goes through, its owner's
//!   ([`Blow`]).
//!
//! Every threshold that is a choice is thrown again each time (Hajun's
//! rule for the computer's players: "nothing is a definite if-then").

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::graveyard::{GHOUL_HITS_EVERY, GHOUL_SIGHT, GHOUL_SPEED};
use super::knight::{KNIGHT_KEEPS, KNIGHT_LEASH, KNIGHT_SIGHT, knight_pace};
use crate::bots::{Body, Dice};
use crate::bridge_wars::units::{Foe, Target, Unit, UnitKind};
use crate::bridge_wars::{BOT_PUNCH_EVERY, REACH, RUN_SPEED};
use crate::nav::{BODY, Nav, Region};
use crate::{ANCHOR_RADIUS, ARENA_TEAMS, Kit};

/// How often a Knight's blow comes at the most, in seconds: as often as one
/// of the computer's players' does (mine: it "hits as a player of your
/// team with that sword does").
pub const HITS_EVERY: f32 = BOT_PUNCH_EVERY;
/// How near whoever it is after a walker stops coming on, as a share of
/// its reach: pressed in on them, not inside them (sudden death's
/// zombies' own).
const PRESS_IN: f32 = 0.7;
/// How much higher or lower than a walker someone may be and still be
/// gone for, and still be hit, in metres (sudden death's zombies' own).
const SEEN_OVER: f32 = 3.0;
const HIT_OVER: f32 = 1.9;
/// How much further than its sight a walker keeps after whoever it is
/// after already, in metres: not let go of at a step back (mine).
const KEEPS_AFTER: f32 = 2.0;
/// How long between the times it looks again for whom to go for, in
/// seconds, thrown each time (mine): not every frame, which on a phone
/// with eight ghouls each is many ways looked for.
const LOOK_EVERY: (f32, f32) = (0.2, 0.45);
/// How long a way found is gone by before it is found again, in seconds,
/// thrown; how far whoever it leads to may have gone from its end before
/// it is found again at once, in metres; and how near a point of it it
/// has to come to have reached it.
const WAY_LASTS: (f32, f32) = (0.6, 1.3);
const WAY_MOVED: f32 = 1.5;
const REACHED: f32 = 0.45;
/// With no way at all: how long it stands before it tries again, in
/// seconds, thrown ("it waits and tries again").
const WAIT: (f32, f32) = (0.6, 1.4);
/// How near another walker it keeps from, in metres, and how much of its
/// pace it gives to getting that far: several after one person come at
/// them side by side (sudden death's zombies' own).
const APART: f32 = 1.3;
const APART_PACE: f32 = 0.6;
/// Stopped by something: how little of a frame's step it has to have
/// made to have been stopped; how far to one side it turns, in radians,
/// and for how long, thrown (sudden death's zombies' own).
const STOPPED: f32 = 0.35;
const ROUND_BY: f32 = 1.2;
const ROUND_FOR: (f32, f32) = (0.3, 0.8);
/// A Knight's jump over the void after its owner: how long it takes, and
/// how much shorter than that at a run it keeps the gap it takes on, in
/// seconds and metres, a plain jump's and a leap potion's (the computer's
/// players' own numbers, `bots`); and how likely it is to take it on, when
/// there is one, each time it thinks of it (mine).
const JUMP_SECS: f32 = 0.7;
const JUMP_SPARE: f32 = 0.9;
const LEAP_SECS_ALOFT: f32 = 1.55;
const LEAP_SPARE: f32 = 1.5;
const JUMP_KEEN: f32 = 0.8;
/// A Knight that guards ([`Post`], since 2026-12-15): how far off its
/// island's land onto a bridge it goes for someone, in metres, thrown each
/// time it looks again (Hajun: "staying in ur island or very near like on
/// bridge"; the numbers mine); how near the middle of its anchor someone
/// is at it, to be gone for before anyone else (a blow's reach and a step
/// past the anchor's own width, mine); and how far from its island's
/// middle anyone may be before how far they are off its land is worked
/// out at all (well past every island's rim: a shortcut, no more).
const GUARD_REACH: (f32, f32) = (4.5, 7.5);
const AT_THE_ANCHOR: f32 = ANCHOR_RADIUS + REACH + 0.6;
const GUARD_LOOKS: f32 = 45.0;
/// With nobody to fight, a Knight that guards strolls about its island
/// (mine): to a place thrown on its land, [`ROAM_NEAR_SHARE`] of the time
/// within [`ROAM_NEAR`] metres of its anchor and otherwise anywhere on it,
/// at [`ROAM_PACE`] of its pace, there once within [`ROAM_THERE`] of it,
/// and stands there for so long, thrown, looking out from the anchor,
/// before the next. [`ROAM_TRIES`] places are thrown before it gives up
/// for a frame looking for one it can walk to.
const ROAM_NEAR_SHARE: f32 = 0.5;
const ROAM_NEAR: f32 = 7.0;
const ROAM_PACE: f32 = 0.5;
const ROAM_THERE: f32 = 0.6;
const ROAM_STANDS: (f32, f32) = (1.5, 5.0);
const ROAM_TRIES: usize = 12;

/// The owner of a Knight, alive in the game: where their feet are and what
/// they have on them, which the Knight has too (Hajun: "it should get the
/// same potion effect that u drink while its active").
#[derive(Clone, Copy, Debug)]
pub struct Owner {
    pub at: Vec3,
    pub kit: Kit,
}

/// Where a Knight that guards keeps (since 2026-12-15,
/// [`super::knight::GUARDS`]; Hajun: "the knight can just roam around
/// while staying in ur island or very near like on bridge and fight
/// defenders who come near"): the team whose island it is, where their
/// anchor is, and whether that stands.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Post {
    pub team: u8,
    pub anchor: Vec2,
    pub standing: bool,
}

impl Post {
    /// The post of a Knight of `team`'s on `nav`'s map, their anchor
    /// standing if `standing`.
    pub fn of(nav: &Nav, team: u8, standing: bool) -> Self {
        Self {
            team,
            anchor: nav.layout().anchors[usize::from(team) % ARENA_TEAMS],
            standing,
        }
    }
}

/// What a walker's mind has in front of it this frame: the map; every
/// enemy of its team ([`crate::bridge_wars::units::Units::foes`]); where
/// every walking unit stands, by its number, to keep apart from; its
/// owner, if it is a Knight and they are alive and in the game; how far
/// into the fight it is, in seconds; and, a Knight that guards (since
/// 2026-12-15), its post, which it keeps to rather than to its owner
/// (whose potions it has all the same).
pub struct Around<'a> {
    pub nav: &'a Nav,
    pub foes: &'a [Foe],
    pub walkers: &'a [(u32, Vec3)],
    pub owner: Option<Owner>,
    pub elapsed: f32,
    pub post: Option<Post>,
}

/// A walker's blow, for its host to deal: on whom, from where its feet
/// are, and whether it was thrown on the run (a Knight's, as the computer's
/// players' are; a ghoul's not: a zombie's small knock).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Blow {
    pub on: Target,
    pub from: Vec3,
    pub running: bool,
}

/// A frame of one walker's mind: how it walks, in metres a second across
/// the ground, and its blow, if it throws one.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Stepped {
    pub walk: Vec2,
    pub blow: Option<Blow>,
}

/// One walker's mind: how long until it may hit again; whom it is after,
/// and how long until it looks again; the way it is going by, where that
/// was found to, and how long it is gone by; how long it stands for want
/// of any way; which way round something it is going and for how much
/// longer; a jump it is taking over the void, where it comes down and
/// how long it has left to; whether it is on its way to its owner; and
/// where it stood the frame before, how it walked from there and whether
/// on its own legs, to see whether something stopped it. A Knight that
/// guards (since 2026-12-15): how far off its island it goes for someone,
/// as it last threw it, and where on the island it strolls to, with how
/// long it stands there.
#[derive(Clone, Debug, Default)]
struct Mind {
    cooldown: f32,
    after: Option<Target>,
    look: f32,
    way: Vec<Vec2>,
    way_to: Vec2,
    way_lasts: f32,
    wait: f32,
    round: Option<(f32, f32)>,
    jump: Option<(Vec2, f32)>,
    following: bool,
    last: Option<(Vec2, Vec2, bool)>,
    reach: f32,
    roam: Option<(Vec2, f32)>,
}

/// Every walker's mind of one kind in a game, by its unit's number, with
/// the dice they throw.
#[derive(Clone, Debug)]
pub struct Minds {
    minds: Vec<(u32, Mind)>,
    dice: Dice,
}

impl Default for Minds {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Minds {
    /// None yet; its dice thrown from `seed`.
    pub fn new(seed: u64) -> Self {
        Self {
            minds: Vec::new(),
            dice: Dice::new(seed ^ 0x6b6e_6967_6874),
        }
    }

    /// How many minds there are.
    pub fn len(&self) -> usize {
        self.minds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.minds.is_empty()
    }

    /// Whom the walker numbered `id` is after, if anyone.
    pub fn after(&self, id: u32) -> Option<Target> {
        self.minds.iter().find(|(of, _)| *of == id).and_then(|(_, mind)| mind.after)
    }

    /// The walker numbered `id` has ended: its mind goes with it.
    pub fn forget(&mut self, id: u32) {
        self.minds.retain(|(of, _)| *of != id);
    }

    /// Every mind gone, with the game.
    pub fn clear(&mut self) {
        self.minds.clear();
    }

    /// A frame of `unit`'s mind, `dt` seconds of it, with what is
    /// `around` it: how it walks and whom it hits ([`Stepped`]). Its body
    /// is not moved here, but for the flags of a jump it means to take
    /// and of a leap potion on it, and its turn while it stands: its host
    /// moves it
    /// ([`crate::bridge_wars::units::Units::step`]), and deals the blow.
    /// Lying down, it does nothing.
    pub fn step(&mut self, unit: &mut Unit, around: &Around, dt: f32) -> Stepped {
        let index = match self.minds.iter().position(|(of, _)| *of == unit.id) {
            Some(index) => index,
            None => {
                self.minds.push((unit.id, Mind::default()));
                self.minds.len() - 1
            }
        };
        let dice = &mut self.dice;
        let mind = &mut self.minds[index].1;
        mind.cooldown = (mind.cooldown - dt).max(0.0);
        mind.look -= dt;
        mind.way_lasts -= dt;
        mind.wait = (mind.wait - dt).max(0.0);
        let knight = unit.kind == UnitKind::Knight;
        unit.body.high = knight && around.owner.is_some_and(|owner| owner.kit.leaping(around.elapsed));
        if unit.down().is_some() {
            mind.after = None;
            mind.jump = None;
            mind.last = None;
            unit.body.leap = false;
            return Stepped::default();
        }
        let nav = around.nav;
        let here = unit.body.at.xz();
        // Stopped by something since the frame before, on its own legs: its
        // way found again, and round the other way from the last time for
        // a moment.
        if let Some((was, walked, own)) = mind.last.take()
            && own
            && walked != Vec2::ZERO
            && mind.jump.is_none()
            && here.distance(was) < walked.length() * dt * STOPPED
        {
            mind.way_lasts = 0.0;
            let side = match mind.round {
                Some((side, _)) => -side,
                None if dice.roll() < 0.5 => 1.0,
                None => -1.0,
            };
            mind.round = Some((side, dice.between(ROUND_FOR.0, ROUND_FOR.1)));
        }
        let height = unit.body.at.y;
        let pace = if knight {
            around.owner.map_or(RUN_SPEED, |owner| knight_pace(&owner.kit, around.elapsed))
        } else {
            GHOUL_SPEED
        };
        // A jump over the void it has taken: on to where it comes down,
        // and done with once it stands again.
        if let Some((down, left)) = mind.jump {
            let left = left - dt;
            let landed = unit.body.free(nav) && here.distance(down) < 1.2;
            if left <= 0.0 || landed {
                mind.jump = None;
                unit.body.leap = false;
            } else {
                mind.jump = Some((down, left));
                unit.body.leap = true;
                return Stepped {
                    walk: (down - here).normalize_or_zero() * pace,
                    blow: None,
                };
            }
        }
        unit.body.leap = false;
        // (A Knight that guards keeps to its post, not to its owner.)
        let post = if knight { around.post } else { None };
        let owner = if knight && post.is_none() { around.owner } else { None };
        let after = match post {
            Some(post) => guarded(mind, dice, nav, post, around.foes, here, height),
            None => {
                // A Knight gone too far from its owner lets go of whoever it
                // is after and comes back.
                let leashed = owner.is_some_and(|owner| owner.at.xz().distance(here) > KNIGHT_LEASH);
                let sight = if knight { KNIGHT_SIGHT } else { GHOUL_SIGHT };
                let fits = |foe: &Foe, sight: f32| {
                    foe.kind != Some(UnitKind::Car)
                        && foe.at.xz().distance(here) <= sight
                        && (foe.at.y - height).abs() <= SEEN_OVER
                        && owner.is_none_or(|owner| foe.at.xz().distance(owner.at.xz()) <= KNIGHT_LEASH)
                };
                // Whoever it is after, while they are still there and in
                // its sight; and now and then the nearest there is with a
                // way to them, or whoever it is after while there is still
                // a way to them: with none, a Knight keeps by its owner
                // rather than stand at an edge facing someone it cannot get
                // to (the checker's, 2026-12-13).
                let mut after = mind
                    .after
                    .filter(|_| !leashed)
                    .and_then(|who| around.foes.iter().find(|foe| foe.who == who))
                    .filter(|foe| fits(foe, sight + KEEPS_AFTER))
                    .copied();
                let lost = mind.after.is_some() && after.is_none();
                if !leashed && (mind.look <= 0.0 || lost) {
                    mind.look = dice.between(LOOK_EVERY.0, LOOK_EVERY.1);
                    let mut near: Vec<(f32, &Foe)> = around
                        .foes
                        .iter()
                        .filter(|foe| fits(foe, sight))
                        .map(|foe| (foe.at.xz().distance_squared(here), foe))
                        .collect();
                    near.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let reachable = |foe: &Foe| nav.connected(here, foe.at.xz());
                    after = near.into_iter().map(|(_, foe)| *foe).find(reachable).or(after.filter(reachable));
                }
                after
            }
        };
        mind.after = after.map(|foe| foe.who);
        let mut walk = Vec2::ZERO;
        let mut blow = None;
        let mut face = None;
        match (after, owner, post) {
            (Some(foe), ..) => {
                mind.following = false;
                let off = foe.at.xz() - here;
                face = Some(off.normalize_or_zero());
                if off.length() > REACH * PRESS_IN {
                    walk = go(mind, dice, nav, here, foe.at.xz(), pace, dt);
                }
                let in_reach = off.length() <= REACH + BODY && (foe.at.y - height).abs() <= HIT_OVER;
                if in_reach && mind.cooldown <= 0.0 && unit.body.free(nav) {
                    mind.cooldown = if knight { HITS_EVERY } else { GHOUL_HITS_EVERY };
                    blow = Some(Blow {
                        on: foe.who,
                        from: unit.body.at,
                        running: knight,
                    });
                }
            }
            (None, _, Some(post)) => {
                // Nobody to fight, guarding: about its island.
                mind.following = false;
                (walk, face) = roam(mind, dice, unit, nav, post, here, pace, dt);
            }
            (None, Some(owner), None) => {
                // Nobody to fight: by its owner, 2 to 3 m off, coming on
                // once further than that and stopping in the middle of it.
                let goal = owner.at.xz();
                let away = goal.distance(here);
                let (near, far) = KNIGHT_KEEPS;
                if away > far {
                    mind.following = true;
                }
                if mind.following && away < (near + far) * 0.5 {
                    mind.following = false;
                }
                if mind.following {
                    walk = go(mind, dice, nav, here, goal, pace, dt);
                    // No way to them on foot: a jump toward them, if there
                    // is ground a jump off that way.
                    if walk == Vec2::ZERO && mind.way.is_empty() {
                        walk = leap_to(mind, dice, unit, nav, here, goal, pace);
                    }
                } else if away < near && away > 1e-3 {
                    // Walked into by its owner: a step out of their way.
                    walk = (here - goal) / away * pace * 0.5;
                }
                if walk == Vec2::ZERO && away > 1e-3 {
                    face = Some((goal - here) / away);
                }
            }
            (None, None, None) => {
                mind.following = false;
                mind.way.clear();
            }
        }
        // A little apart from the other walkers, whatever it is at.
        let crowded = around
            .walkers
            .iter()
            .filter(|(other, at)| *other != unit.id && (at.y - height).abs() < 1.0)
            .filter_map(|(other, at)| {
                let off = here - at.xz();
                let apart = off.length();
                let way = if apart > 1e-3 { off / apart } else { Vec2::from_angle(unit.id as f32 * 2.4 - *other as f32) };
                (apart < APART).then(|| way * (1.0 - apart / APART))
            })
            .fold(Vec2::ZERO, |sum, push| sum + push);
        if crowded != Vec2::ZERO && mind.jump.is_none() {
            walk = (walk + crowded.clamp_length_max(1.0) * pace * APART_PACE).clamp_length_max(pace);
        }
        // Round whatever stopped it, for a moment.
        if let Some((side, left)) = mind.round {
            let left = left - dt;
            mind.round = (left > 0.0 && walk != Vec2::ZERO).then_some((side, left));
            if mind.round.is_some() {
                walk = Vec2::from_angle(side * ROUND_BY).rotate(walk);
            }
        }
        if walk == Vec2::ZERO
            && let Some(toward) = face.filter(|toward| *toward != Vec2::ZERO)
        {
            unit.body.yaw = (-toward.x).atan2(-toward.y);
        }
        mind.last = Some((here, walk, unit.body.free(nav)));
        Stepped { walk, blow }
    }
}

/// Whom a Knight that guards goes for ([`Post`]), looking again now and
/// then, and at once when whoever it was after is lost: of the other
/// teams' (never a car, nobody unseen, which [`Around::foes`] leaves out,
/// nobody much higher or lower than it), whoever is at its standing anchor
/// first, then whoever is on its island's land or within its reach of it
/// on a bridge ([`GUARD_REACH`], thrown each look), the nearest first, with
/// a way to them over land and planks; and whoever it is after, kept while
/// they are at the anchor or within that reach and [`KEEPS_AFTER`] more of
/// its land, and while there is a way to them.
fn guarded(mind: &mut Mind, dice: &mut Dice, nav: &Nav, post: Post, foes: &[Foe], here: Vec2, height: f32) -> Option<Foe> {
    let region = Region::Team(post.team);
    let island = nav.layout().islands[usize::from(post.team) % ARENA_TEAMS];
    let fits = |foe: &Foe| foe.kind != Some(UnitKind::Car) && (foe.at.y - height).abs() <= SEEN_OVER;
    let at_anchor = |foe: &Foe| post.standing && foe.at.xz().distance(post.anchor) <= AT_THE_ANCHOR;
    let ashore = |foe: &Foe, reach: f32| foe.at.xz().distance(island) < GUARD_LOOKS && nav.grid().off_region(foe.at.xz(), region, reach).is_some();
    let kept = mind
        .after
        .and_then(|who| foes.iter().find(|foe| foe.who == who))
        .filter(|foe| fits(foe) && (at_anchor(foe) || ashore(foe, mind.reach + KEEPS_AFTER)))
        .copied();
    let lost = mind.after.is_some() && kept.is_none();
    if mind.look > 0.0 && !lost {
        return kept;
    }
    mind.look = dice.between(LOOK_EVERY.0, LOOK_EVERY.1);
    mind.reach = dice.between(GUARD_REACH.0, GUARD_REACH.1);
    let reach = mind.reach;
    let mut near: Vec<(bool, f32, &Foe)> = foes
        .iter()
        .filter(|foe| fits(foe))
        .filter_map(|foe| {
            let anchor = at_anchor(foe);
            (anchor || ashore(foe, reach)).then(|| (!anchor, foe.at.xz().distance_squared(here), foe))
        })
        .collect();
    near.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let reachable = |foe: &Foe| nav.connected(here, foe.at.xz());
    near.into_iter().map(|(.., foe)| *foe).find(reachable).or(kept.filter(reachable))
}

/// A frame of a Knight that guards with nobody to fight ([`Post`]): how it
/// walks, and which way it faces if it stands. To a place on its island
/// thrown for it ([`roam_spot`]), strolling, or at a run while it is off
/// the island's land; there, standing a while looking out from its
/// anchor, and then the next. With no place on the island it can walk to
/// (on a bridge cut off from it), a jump toward the island where there is
/// ground a jump off, as a Knight jumps after its owner; else it stands.
#[allow(clippy::too_many_arguments)]
fn roam(mind: &mut Mind, dice: &mut Dice, unit: &mut Unit, nav: &Nav, post: Post, here: Vec2, pace: f32, dt: f32) -> (Vec2, Option<Vec2>) {
    let home = nav.grid().region(here) == Some(Region::Team(post.team)) && !nav.on_plank(here);
    let out = (here - post.anchor).normalize_or_zero();
    if mind.roam.is_none_or(|(_, stands)| stands <= 0.0) {
        mind.roam = roam_spot(nav, dice, post, here).map(|at| (at, dice.between(ROAM_STANDS.0, ROAM_STANDS.1)));
    }
    let Some((to, stands)) = mind.roam else {
        let island = nav.heart(Region::Team(post.team));
        return (leap_to(mind, dice, unit, nav, here, island, pace), Some(out));
    };
    if here.distance(to) <= ROAM_THERE {
        mind.roam = Some((to, stands - dt));
        mind.way.clear();
        return (Vec2::ZERO, Some(out));
    }
    let walk = go(mind, dice, nav, here, to, if home { pace * ROAM_PACE } else { pace }, dt);
    // (Cut off from it since it was thrown: another, or a jump.)
    if walk == Vec2::ZERO && mind.way.is_empty() && !home {
        mind.roam = None;
    }
    (walk, None)
}

/// A place on the island of `post`'s team for a Knight that guards it to
/// stroll to from `here`: thrown, [`ROAM_NEAR_SHARE`] of the time within
/// [`ROAM_NEAR`] of the anchor and otherwise within the island's reach of
/// its middle; on its land, not a plank, where a body walks, clear of the
/// anchor, and with a way to it from `here`. None if [`ROAM_TRIES`] throws
/// find none.
fn roam_spot(nav: &Nav, dice: &mut Dice, post: Post, here: Vec2) -> Option<Vec2> {
    let layout = nav.layout();
    let island = layout.islands[usize::from(post.team) % ARENA_TEAMS];
    (0..ROAM_TRIES).find_map(|_| {
        let (middle, most) = if dice.roll() < ROAM_NEAR_SHARE { (post.anchor, ROAM_NEAR) } else { (island, layout.island_radius) };
        let at = middle + Vec2::from_angle(dice.between(0.0, std::f32::consts::TAU)) * most * dice.roll().sqrt();
        (nav.walkable_at(at)
            && nav.grid().region(at) == Some(Region::Team(post.team))
            && !nav.on_plank(at)
            && at.distance(post.anchor) > ANCHOR_RADIUS + 0.8
            && nav.connected(here, at))
        .then_some(at)
    })
}

/// A Knight with no way on foot to `goal` takes a jump toward it, if it
/// stands on ground and there is ground a jump off that way ([`Nav::leap`])
/// that is staying, and it means to ([`JUMP_KEEN`]): how it walks for that,
/// its jump kept in mind and flagged on its body; otherwise nowhere.
#[allow(clippy::too_many_arguments)]
fn leap_to(mind: &mut Mind, dice: &mut Dice, unit: &mut Unit, nav: &Nav, here: Vec2, goal: Vec2, pace: f32) -> Vec2 {
    if !unit.body.free(nav) {
        return Vec2::ZERO;
    }
    let reach = if unit.body.high { pace * LEAP_SECS_ALOFT - LEAP_SPARE } else { pace * JUMP_SECS - JUMP_SPARE };
    if let Some((_, down)) = nav.leap(here, goal, reach)
        && nav.falls_in(down).is_none()
        && dice.roll() < JUMP_KEEN
    {
        let aloft = if unit.body.high { LEAP_SECS_ALOFT } else { JUMP_SECS };
        mind.jump = Some((down, aloft + 1.5));
        unit.body.leap = true;
        return (down - here).normalize_or_zero() * pace;
    }
    Vec2::ZERO
}

/// Walks `body` by `walk`, metres a second across the ground, for `dt`
/// seconds on its own legs alone, as [`Body::step`] walks one: for a host
/// that has stepped it already this frame with no walk (what lifts it,
/// drops it and carries it by a knock), as a device's own game steps every
/// unit (`units::step_offline`), so that none of that is done twice. On
/// the ground, it walks, up and down steps and off an edge with a jump if
/// it means to leap; in the air, it steers across, its height its fall's.
pub fn walk_only(body: &mut Body, nav: &Nav, walk: Vec2, dt: f32) {
    if walk == Vec2::ZERO {
        return;
    }
    let mut legs = *body;
    legs.shove = Vec2::ZERO;
    let grounded = body.lift == 0.0 && nav.ground(body.at.xz()).is_some_and(|ground| (body.at.y - ground).abs() < 1e-3);
    if !grounded {
        legs.lift = 0.0;
    }
    legs.step(nav, walk, dt);
    body.at.x = legs.at.x;
    body.at.z = legs.at.z;
    body.yaw = legs.yaw;
    if grounded {
        body.at.y = legs.at.y;
        body.lift = legs.lift;
    }
}

/// How a walker at `here` walks toward `goal` at `pace`: straight where a
/// body can, and otherwise along a way found to it, found again as it goes
/// stale; with no way at all, nowhere, for a while.
fn go(mind: &mut Mind, dice: &mut Dice, nav: &Nav, here: Vec2, goal: Vec2, pace: f32, dt: f32) -> Vec2 {
    let toward = |to: Vec2| {
        let off = to - here;
        let far = off.length();
        if far < 1e-3 { Vec2::ZERO } else { off / far * pace.min(far / dt.max(1e-4)) }
    };
    if nav.line(here, goal) {
        mind.way.clear();
        return toward(goal);
    }
    if mind.wait > 0.0 {
        return Vec2::ZERO;
    }
    if mind.way.is_empty() || mind.way_lasts <= 0.0 || mind.way_to.distance(goal) > WAY_MOVED {
        match nav.path(here, goal) {
            Some(way) => {
                mind.way = way;
                mind.way_to = goal;
                mind.way_lasts = dice.between(WAY_LASTS.0, WAY_LASTS.1);
            }
            None => {
                mind.way.clear();
                mind.wait = dice.between(WAIT.0, WAIT.1);
                return Vec2::ZERO;
            }
        }
    }
    while mind.way.len() > 1 && (here.distance(mind.way[0]) < REACHED || nav.line(here, mind.way[1])) {
        mind.way.remove(0);
    }
    mind.way.first().map_or(Vec2::ZERO, |&next| toward(next))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge_wars::black::knight::guard_spot;
    use crate::bridge_wars::units::{Units, UnitEnd};
    use crate::bridge_wars::Down;
    use crate::ArenaMap;

    /// How high the islands' tops are, in metres (sudden death's zombies'
    /// tests have it so).
    const LAND_TOP: f32 = 0.25;

    const DT: f32 = 1.0 / 60.0;

    fn foe(seat: usize, at: Vec3) -> Foe {
        Foe {
            who: Target::Seat(seat),
            kind: None,
            team: crate::arena_team(seat),
            at,
        }
    }

    /// The place a body walks nearest `at` on `nav`, on the ground there.
    fn on(nav: &Nav, at: Vec2) -> Vec3 {
        let at = nav.nearest_walkable(at).expect("ground near there");
        Vec3::new(at.x, nav.ground(at).expect("ground there"), at.y)
    }

    /// Frames of the walker numbered `id` of `units`, each moved as its
    /// host moves it ([`Units::step`]), for `secs`: every blow it threw, with the time.
    fn walk_for(units: &mut Units, minds: &mut Minds, id: u32, nav: &Nav, foes: &[Foe], owner: Option<Owner>, secs: f32) -> Vec<(f32, Blow)> {
        let mut blows = Vec::new();
        let mut gone = 0.0;
        while gone < secs {
            units.tick(DT, f64::from(gone), -50.0);
            let walkers: Vec<(u32, Vec3)> = units.all().iter().map(|unit| (unit.id, unit.at())).collect();
            let Some(unit) = units.get_mut(id) else {
                break;
            };
            let around = Around {
                nav,
                foes,
                walkers: &walkers,
                owner,
                elapsed: gone,
                post: None,
            };
            let stepped = minds.step(unit, &around, DT);
            units.step(id, nav, stepped.walk, DT);
            if let Some(blow) = stepped.blow {
                blows.push((gone, blow));
            }
            gone += DT;
        }
        blows
    }

    #[test]
    fn a_ghoul_stands_with_nobody_in_sight_and_goes_for_the_nearest_enemy_within_it_and_hits_every_so_often() {
        let nav = Nav::arena(ArenaMap::Town);
        // On team 0's island, about its middle, which is 9 m and more of
        // open ground across either way out from it, slantwise.
        let middle = nav.heart(Region::Team(0));
        let (right, left) = (Vec2::new(1.0, 1.0).normalize(), Vec2::new(-1.0, 1.0).normalize());
        let mut units = Units::default();
        let id = units.make(UnitKind::Ghoul, 0, on(&nav, middle), 0.0, 60.0);
        let made = units.get(id).unwrap().at().xz();
        let mut minds = Minds::new(1);
        // An enemy 16 m off, out of its sight: it stands.
        let far = foe(1, Vec3::new(middle.x, LAND_TOP, middle.y + 16.0));
        let blows = walk_for(&mut units, &mut minds, id, &nav, &[far], None, 2.0);
        assert!(blows.is_empty());
        assert!(units.get(id).unwrap().at().xz().distance(made) < 0.05, "it stood");
        // Two enemies in sight: at the nearer, no faster than a run, and a
        // blow every 0.8 s at the most once it is there.
        let near = foe(1, on(&nav, middle + right * 6.0));
        let further = foe(2, on(&nav, middle + left * 8.0));
        let blows = walk_for(&mut units, &mut minds, id, &nav, &[further, near], None, 6.0);
        assert!(!blows.is_empty(), "it hit nobody");
        assert!(blows.iter().all(|(_, blow)| blow.on == Target::Seat(1) && !blow.running), "{blows:?}");
        let first = blows[0].0;
        assert!(first > 0.3 && first < 1.5, "first blow after {first} s");
        assert!(blows.windows(2).all(|pair| pair[1].0 - pair[0].0 >= GHOUL_HITS_EVERY - 1e-3), "{blows:?}");
        let stood = units.get(id).unwrap().at().xz();
        assert!(stood.distance(near.at.xz()) <= REACH + BODY && stood.distance(near.at.xz()) > 0.5);
        // Never a car.
        let car = Foe {
            who: Target::Unit(77),
            kind: Some(UnitKind::Car),
            team: 1,
            at: units.get(id).unwrap().at() + Vec3::X,
        };
        assert!(walk_for(&mut units, &mut minds, id, &nav, &[car], None, 2.0).is_empty());
        // Lying down it does nothing.
        units.lay(id, Down::Asleep, 5.0);
        assert!(walk_for(&mut units, &mut minds, id, &nav, &[near], None, 1.0).is_empty());
    }

    #[test]
    fn a_ghoul_with_nobody_it_has_a_way_to_stands_where_it_is() {
        let nav = Nav::arena(ArenaMap::Town);
        let island = nav.heart(Region::Team(0));
        let mut units = Units::default();
        let edge = on(&nav, nav_edge(&nav, island)).xz();
        let id = units.make(UnitKind::Ghoul, 0, on(&nav, edge), 0.0, 60.0);
        let mut minds = Minds::new(5);
        // Someone over the void beside the island, 10 m off: no way to
        // them, so it stands where it is.
        let out = edge + (edge - island).normalize() * 10.0;
        assert!(nav.ground(out).is_none());
        let theirs = foe(1, Vec3::new(out.x, LAND_TOP, out.y));
        assert!(walk_for(&mut units, &mut minds, id, &nav, &[theirs], None, 2.0).is_empty());
        assert!(units.get(id).unwrap().at().xz().distance(edge) < 0.05, "it stood");
        assert_eq!(minds.after(id), None);
    }

    /// A point on `nav`'s ground, on the line out from `middle`, as far out
    /// as there is ground a body walks on.
    fn nav_edge(nav: &Nav, middle: Vec2) -> Vec2 {
        let way = middle.normalize();
        let mut at = middle;
        while nav.walkable_at(at + way * 0.5) {
            at += way * 0.5;
        }
        at
    }

    #[test]
    fn a_knight_keeps_by_its_owner_fights_within_its_sight_and_lets_go_beyond_its_leash() {
        let nav = Nav::arena(ArenaMap::Town);
        let middle = nav.heart(Region::Team(0));
        let (right, left) = (Vec2::new(1.0, 1.0).normalize(), Vec2::new(-1.0, 1.0).normalize());
        let mut units = Units::default();
        let id = units.make(UnitKind::Knight, 0, on(&nav, middle), 0.0, 80.0);
        let mut minds = Minds::new(2);
        // Its owner 8 m off, nobody to fight: it comes to 2 to 3 m from
        // them and stands.
        let owner = Owner {
            at: on(&nav, middle + right * 8.0),
            kit: Kit::default(),
        };
        assert!(walk_for(&mut units, &mut minds, id, &nav, &[], Some(owner), 3.0).is_empty());
        let off = units.get(id).unwrap().at().xz().distance(owner.at.xz());
        assert!((KNIGHT_KEEPS.0 - 0.3..=KNIGHT_KEEPS.1).contains(&off), "{off} m from its owner");
        // An enemy 8 m from it: it goes for them, a blow thrown on the
        // run, every 0.8 s at the most.
        let theirs = foe(3, on(&nav, middle + left * 6.0));
        let blows = walk_for(&mut units, &mut minds, id, &nav, &[theirs], Some(owner), 4.0);
        assert!(blows.len() >= 3, "{blows:?}");
        assert!(blows.iter().all(|(_, blow)| blow.on == Target::Seat(3) && blow.running));
        assert!(blows.windows(2).all(|pair| pair[1].0 - pair[0].0 >= HITS_EVERY - 1e-3));
        // Its owner more than its leash off (over the void, where it cannot
        // follow): it lets go of whoever it was after, and goes for nobody.
        let gone_off = Owner {
            at: Vec3::new(middle.x, LAND_TOP, middle.y - 25.0),
            kit: Kit::default(),
        };
        let blows = walk_for(&mut units, &mut minds, id, &nav, &[theirs], Some(gone_off), 2.0);
        assert!(blows.is_empty(), "{blows:?}");
        assert_eq!(minds.after(id), None);
        // With its owner dead it fights on where it is.
        let blows = walk_for(&mut units, &mut minds, id, &nav, &[theirs], None, 2.0);
        assert!(!blows.is_empty());
        // Gone, its mind with it.
        assert!(units.end(id, UnitEnd::Ended, None));
        minds.forget(id);
        assert!(minds.is_empty());
    }

    #[test]
    fn a_knight_with_no_way_left_to_the_enemy_it_was_after_keeps_by_its_owner() {
        // (The checker's, 2026-12-13: it stood at the edge facing them.)
        let nav = Nav::arena(ArenaMap::Town);
        let island = nav.heart(Region::Team(0));
        let edge = nav_edge(&nav, island);
        let out = (edge - island).normalize();
        let mut units = Units::default();
        let id = units.make(UnitKind::Knight, 0, on(&nav, edge - out * 4.0), 0.0, 80.0);
        let mut minds = Minds::new(6);
        // Its owner 9 m in from it; an enemy 3 m off it, by the edge: it
        // goes for them.
        let owner = Owner {
            at: on(&nav, edge - out * 13.0),
            kit: Kit::default(),
        };
        let theirs = foe(1, on(&nav, edge - out * 1.0));
        walk_for(&mut units, &mut minds, id, &nav, &[theirs], Some(owner), 0.6);
        assert_eq!(minds.after(id), Some(Target::Seat(1)));
        // They go out over the void, 6 m off the edge, in its sight still
        // and within its leash of its owner, with no way to them: it
        // comes back to its owner.
        let away = foe(1, Vec3::new(edge.x + out.x * 6.0, LAND_TOP, edge.y + out.y * 6.0));
        assert!(!nav.connected(edge, away.at.xz()));
        walk_for(&mut units, &mut minds, id, &nav, &[away], Some(owner), 4.0);
        let off = units.get(id).unwrap().at().xz().distance(owner.at.xz());
        assert!(off <= KNIGHT_KEEPS.1 + 0.5, "{off} m from its owner");
        assert_eq!(minds.after(id), None);
    }

    /// Frames of the Knight numbered `id` of `units` guarding `post`, its
    /// owner far off at the map's middle, each moved as [`walk_for`] moves
    /// one, for `secs`: every blow it threw, with the time, and where it
    /// stood each frame.
    fn guard_for(units: &mut Units, minds: &mut Minds, id: u32, nav: &Nav, foes: &[Foe], post: Post, secs: f32) -> (Vec<(f32, Blow)>, Vec<Vec2>) {
        let owner = Owner {
            at: Vec3::new(0.0, LAND_TOP, 0.0),
            kit: Kit::default(),
        };
        let (mut blows, mut stood) = (Vec::new(), Vec::new());
        let mut gone = 0.0;
        while gone < secs {
            units.tick(DT, f64::from(gone), -50.0);
            let walkers: Vec<(u32, Vec3)> = units.all().iter().map(|unit| (unit.id, unit.at())).collect();
            let Some(unit) = units.get_mut(id) else {
                break;
            };
            let around = Around {
                nav,
                foes,
                walkers: &walkers,
                owner: Some(owner),
                elapsed: gone,
                post: Some(post),
            };
            let stepped = minds.step(unit, &around, DT);
            units.step(id, nav, stepped.walk, DT);
            if let Some(blow) = stepped.blow {
                blows.push((gone, blow));
            }
            stood.push(units.get(id).expect("it stands").at().xz());
            gone += DT;
        }
        (blows, stood)
    }

    #[test]
    fn a_knight_that_guards_strolls_about_its_island_with_nobody_there_and_keeps_to_it_not_its_owner() {
        for map in ArenaMap::ALL {
            let nav = Nav::arena(map);
            let post = Post::of(&nav, 0, true);
            let (spot, yaw) = guard_spot(&nav, 0).expect("by the anchor");
            let mut units = Units::default();
            let id = units.make(UnitKind::Knight, 0, spot, yaw, 80.0);
            let mut minds = Minds::new(11);
            let (blows, stood) = guard_for(&mut units, &mut minds, id, &nav, &[], post, 40.0);
            assert!(blows.is_empty());
            // Never off its island's land, its owner at the middle of the map.
            assert!(stood.iter().all(|at| nav.grid().off_region(*at, Region::Team(0), 0.8).is_some()), "{map:?}");
            // About it, standing now and then a second and more.
            let furthest = stood.iter().map(|at| at.distance(spot.xz())).fold(0.0f32, f32::max);
            assert!(furthest > 4.0, "{map:?}: no further than {furthest} m from where it came");
            let (mut stands, mut still) = (0, 0);
            for pair in stood.windows(2) {
                if pair[0].distance(pair[1]) < 1e-4 {
                    still += 1;
                    if still == 60 {
                        stands += 1;
                    }
                } else {
                    still = 0;
                }
            }
            assert!(stands >= 2, "{map:?}: stood a second {stands} times");
        }
    }

    #[test]
    fn a_knight_that_guards_goes_for_whoever_is_at_its_anchor_first_and_then_for_the_nearest_on_its_island() {
        let nav = Nav::arena(ArenaMap::Town);
        let layout = nav.layout();
        let anchor = layout.anchors[0];
        let inward = (layout.islands[0] - anchor).normalize();
        let post = Post::of(&nav, 0, true);
        let mut units = Units::default();
        let from = on(&nav, anchor + inward * 12.0);
        let id = units.make(UnitKind::Knight, 0, from, 0.0, 80.0);
        let mut minds = Minds::new(12);
        // One of another team 3 m from it, and one at the anchor 12 m off.
        let near = foe(1, on(&nav, from.xz() + inward.perp() * 3.0));
        let at_it = foe(2, on(&nav, anchor + inward.perp() * (ANCHOR_RADIUS + 1.0)));
        let (blows, _) = guard_for(&mut units, &mut minds, id, &nav, &[near, at_it], post, 4.0);
        assert!(!blows.is_empty(), "it hit nobody");
        assert!(blows.iter().all(|(_, blow)| blow.on == Target::Seat(2) && blow.running), "{blows:?}");
        // With them gone, the other.
        let (blows, _) = guard_for(&mut units, &mut minds, id, &nav, &[near], post, 4.0);
        assert!(blows.iter().any(|(_, blow)| blow.on == Target::Seat(1)), "{blows:?}");
        // The anchor broken: whoever stands where it was is as anyone on
        // the island, the nearer gone for first.
        let broken = Post { standing: false, ..post };
        let mut units = Units::default();
        let id = units.make(UnitKind::Knight, 0, from, 0.0, 80.0);
        let mut minds = Minds::new(12);
        let (blows, _) = guard_for(&mut units, &mut minds, id, &nav, &[near, at_it], broken, 2.0);
        assert!(!blows.is_empty() && blows.iter().all(|(_, blow)| blow.on == Target::Seat(1)), "{blows:?}");
    }

    #[test]
    fn a_knight_that_guards_goes_a_little_way_onto_a_bridge_off_its_island_and_lets_go_of_whoever_goes_further() {
        let mut nav = Nav::arena(ArenaMap::Town);
        let span = nav.grid().span(Region::Team(0), Region::Middle, 0.0).expect("a way in from team 0's island");
        for index in 0..=span.planks() {
            nav.hear(0, 0, index as u16, span.rung(index));
        }
        let post = Post::of(&nav, 0, true);
        // On the bridge, so far off the island's land.
        let out = |far: f32| -> Vec3 {
            (0..=1000)
                .map(|step| span.point(step as f32 / 1000.0))
                .find(|at| nav.grid().off_region(*at, Region::Team(0), 40.0).is_some_and(|off| off >= far))
                .map(|at| Vec3::new(at.x, nav.ground(at).expect("a plank"), at.y))
                .unwrap_or_else(|| panic!("nowhere on the bridge {far} m out"))
        };
        let start = on(&nav, span.from - span.way() * 3.0);
        // Someone 3 m out along it: gone for, and hit.
        let mut units = Units::default();
        let id = units.make(UnitKind::Knight, 0, start, 0.0, 80.0);
        let mut minds = Minds::new(13);
        let near = foe(1, out(3.0));
        let (blows, _) = guard_for(&mut units, &mut minds, id, &nav, &[near], post, 4.0);
        assert!(blows.iter().any(|(_, blow)| blow.on == Target::Seat(1)), "{blows:?}");
        // Gone 14 m out: let go of, and it is back on its island.
        let far = foe(1, out(14.0));
        let (blows, stood) = guard_for(&mut units, &mut minds, id, &nav, &[far], post, 6.0);
        assert!(blows.is_empty(), "{blows:?}");
        assert_eq!(minds.after(id), None);
        let last = *stood.last().expect("it stood");
        assert!(nav.grid().region(last) == Some(Region::Team(0)) && !nav.on_plank(last), "at {last}");
        // A fresh one never goes for someone that far out at all.
        let mut units = Units::default();
        let id = units.make(UnitKind::Knight, 0, start, 0.0, 80.0);
        let mut minds = Minds::new(14);
        let (blows, stood) = guard_for(&mut units, &mut minds, id, &nav, &[far], post, 5.0);
        assert!(blows.is_empty() && minds.after(id).is_none());
        assert!(stood.iter().all(|at| nav.grid().off_region(*at, Region::Team(0), 0.8).is_some()));
    }

    #[test]
    fn walked_on_its_own_legs_alone_a_body_falls_and_is_knocked_once() {
        let nav = Nav::arena(ArenaMap::Town);
        let at = on(&nav, nav.heart(Region::Team(0)));
        // On the ground: walked as Body::step walks it.
        let mut one = Body::standing(at, 0.0);
        let mut two = one;
        one.step(&nav, Vec2::new(3.0, 0.0), DT);
        two.step(&nav, Vec2::ZERO, DT);
        walk_only(&mut two, &nav, Vec2::new(3.0, 0.0), DT);
        assert!(one.at.distance(two.at) < 1e-5);
        // Knocked and in the air: carried and lifted once, steered across.
        let mut one = Body::standing(at, 0.0);
        one.shove = Vec2::new(0.0, 8.0);
        one.lift = 6.0;
        let mut two = one;
        one.step(&nav, Vec2::ZERO, DT);
        two.step(&nav, Vec2::ZERO, DT);
        walk_only(&mut two, &nav, Vec2::new(3.0, 0.0), DT);
        assert_eq!((one.at.y, one.lift, one.shove), (two.at.y, two.lift, two.shove));
        assert!((two.at.x - one.at.x - 3.0 * DT).abs() < 1e-4);
    }

    #[test]
    fn a_knight_runs_as_fast_as_its_owner_does_and_three_ghouls_come_at_one_side_by_side() {
        let nav = Nav::arena(ArenaMap::Town);
        let middle = nav.heart(Region::Team(0));
        let right = Vec2::new(1.0, 1.0).normalize();
        // Its owner on the speed potion, 9 m off: it gets there sooner
        // than without, and never faster than the potion's pace.
        let mut times = Vec::new();
        for fast in [false, true] {
            let mut units = Units::default();
            let id = units.make(UnitKind::Knight, 0, on(&nav, middle), 0.0, 80.0);
            let mut minds = Minds::new(3);
            let mut kit = Kit::default();
            if fast {
                kit.fast_until = 600;
            }
            let owner = Owner {
                at: on(&nav, middle + right * 9.0),
                kit,
            };
            let mut gone = 0.0;
            let mut last = units.get(id).unwrap().at().xz();
            while gone < 3.0 {
                let walkers = [(id, units.get(id).unwrap().at())];
                let unit = units.get_mut(id).unwrap();
                let around = Around {
                    nav: &nav,
                    foes: &[],
                    walkers: &walkers,
                    owner: Some(owner),
                    elapsed: gone,
                    post: None,
                };
                let stepped = minds.step(unit, &around, DT);
                assert!(stepped.walk.length() <= knight_pace(&kit, gone) * 1.0001 + 1e-3);
                units.step(id, &nav, stepped.walk, DT);
                let at = units.get(id).unwrap().at().xz();
                assert!(at.distance(last) <= knight_pace(&kit, gone) * DT + 1e-3);
                last = at;
                gone += DT;
                if at.distance(owner.at.xz()) <= KNIGHT_KEEPS.1 {
                    break;
                }
            }
            times.push(gone);
        }
        assert!(times[1] < times[0], "{times:?}");
        // Three ghouls after one person: none on another's spot when they
        // are there.
        let mut units = Units::default();
        let ids: Vec<u32> = (0..3).map(|n| units.make(UnitKind::Ghoul, 0, on(&nav, middle + Vec2::new(n as f32 * 0.3, 0.0)), 0.0, 60.0)).collect();
        let mut minds = Minds::new(9);
        let theirs = [foe(1, on(&nav, middle + right * 7.0))];
        for frame in 0..240 {
            let walkers: Vec<(u32, Vec3)> = units.all().iter().map(|unit| (unit.id, unit.at())).collect();
            for &id in &ids {
                let unit = units.get_mut(id).unwrap();
                let around = Around {
                    nav: &nav,
                    foes: &theirs,
                    walkers: &walkers,
                    owner: None,
                    elapsed: frame as f32 * DT,
                    post: None,
                };
                let stepped = minds.step(unit, &around, DT);
                units.step(id, &nav, stepped.walk, DT);
            }
        }
        let stood: Vec<Vec2> = ids.iter().map(|&id| units.get(id).unwrap().at().xz()).collect();
        for (a, one) in stood.iter().enumerate() {
            for other in &stood[a + 1..] {
                assert!(one.distance(*other) > 0.6, "{stood:?}");
            }
        }
    }
}
