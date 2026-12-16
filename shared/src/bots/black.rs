//! The computer's players and the Black Market (since 2026-12-13; Hajun:
//! "add these items on parallel workflow ... and also update the bots to
//! use these accordingly too"): what one buys at the stall, how it uses
//! each of the nine things, and what it makes of other people's.
//!
//! **Hajun's rule holds here as everywhere in a bot: nothing is a definite
//! if-then; every threshold is a spread, thrown again.** So everything in
//! this file is one of three things:
//!
//! * a number thrown once a life ([`Nerves`]: how near, how hurt, how
//!   sure), or once for one thing it has to make up its mind about (a
//!   Knight that comes at it, someone asleep, an EMP's ring on its
//!   island), and kept to for a while;
//! * a rate, so often a second, by who it is and how good the moment is,
//!   thrown against each frame, as the Sentry's is
//!   ([`Squad::sentry_spot`]): the same moment is taken sooner by one and
//!   later, or not at all, by another;
//! * or a never, the few things no bot does with one of these at any
//!   level: a Ground Slam onto no ground or onto planks that are coming
//!   down, a Lifeline to a teammate with nothing that stays to come down
//!   on by them or, hurt, in among another team (as the Life Grip it was
//!   until 2026-12-15 never pulled its teammate to where there was
//!   nothing to stand on or among more of the other teams than they
//!   were), an RC car blown up under its own team.
//!
//! What a good player would not do but a poor one might (an EMP with
//! nothing in its ring, a dart at someone a blow from dead, a Graveyard
//! with nobody near it) is done at a share of the rate, [`slip`], a third
//! at Bronze and next to nothing at Grandmaster.
//!
//! **The dice are its own** ([`Squad::black_dice`]): a game in which the
//! stall sells nothing, or in which a bot neither holds nor wants anything
//! of the stall's and nobody has any of it out, throws the game's own dice
//! exactly as it did before there was a stall.
//!
//! **What uses a thing is the thing's own rule**
//! (`bridge_wars::black::<thing>`), which a bot asks for as a person does:
//! by [`Order::black`], or, the Giant Potion, by drinking it; and the
//! Lifeline (since 2026-12-15) by waiting for it as a potion is drunk,
//! at half its pace with a blow to spill it, and asking as the wait runs
//! out ([`Squad::lifeline`], [`Squad::lifeline_due`]). A use that
//! is refused is found out by the thing still being on its button a frame
//! later, and not asked again for a few seconds ([`REFUSED`]).

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::{
    Aim, ARRIVED, Bot, Dice, Goal, Order, Squad, View, flung, mate_of, out_over_the_void,
};
use crate::bridge_wars::black::dart::{DART_BAND, DART_HEIGHT, DART_OVER, DART_RANGE, DART_SPEED, DART_UNDER, Dart, Stop, standing_anchors};
use crate::bridge_wars::black::emp::EMP_RADIUS;
use crate::bridge_wars::black::giant::GIANT_SECS;
use crate::bridge_wars::black::graveyard::{GHOUL_SIGHT, has_ground, ring_at};
use crate::bridge_wars::black::grip::{GRIP_AHEAD, GRIP_NEAR, LIFELINE};
use crate::bridge_wars::black::rc::{Drive, RC_AHEAD, RC_RADIUS, RC_SECS, RC_SPEED, reaches_anchor};
use crate::bridge_wars::black::slam::{SLAM_FURTHEST, SLAM_HIGH, SLAM_NEAREST, SLAM_RADIUS, slam_secs};
use crate::bridge_wars::units::{UNIT_HIGH, UNIT_RADIUS, Unit, UnitKind};
use crate::bridge_wars::{DRINK_SECS, DYNAMITE_FURTHEST, DYNAMITE_NEAREST, HURT_TIME, REACH, RUN_SPEED, SHOP_SLACK, price};
use crate::nav::{Nav, Region};
use crate::{ANCHOR_RADIUS, ARENA_SEATS, ARENA_TEAMS, Use, Utility, Ware, arena_team};

/// Whether the computer's players buy at the Black Market's stall at all:
/// on. Off, none means to buy anything there, so none ever holds any of
/// the nine but out of a Lucky Box it was given, and they play as they did
/// before there was a stall (what they make of other people's units,
/// sleepers and rings stays). A game's own switch is
/// [`Squad::shun_the_stall`].
pub(super) const BUYS_AT_THE_STALL: bool = true;

/// Whether the computer's players buy and use each of the three joined
/// last (2026-12-14, the lane's last session): the Ground Slam, the Life
/// Grip and the RC Bomb, all on. One off, no bot means to buy it at the
/// stall ([`Squad::wish`]), nor uses one a Lucky Box gave it: so that
/// nothing is bought and never used, should one of the three have to be
/// taken out of their hands again.
pub(super) const USES_THE_SLAM: bool = true;
pub(super) const USES_THE_GRIP: bool = true;
pub(super) const USES_THE_RC_BOMB: bool = true;

/// Whether the computer's players have anything to do with `kind` of the
/// nine: all, but one of the three whose switch is off.
fn joined(kind: Utility) -> bool {
    match kind {
        Utility::Slam => USES_THE_SLAM,
        Utility::Grip => USES_THE_GRIP,
        Utility::RcBomb => USES_THE_RC_BOMB,
        _ => true,
    }
}

/// How much of the rate of a good use a senseless one has, by how well a
/// bot plays, from Bronze to Grandmaster ([`slip`]). Mine.
const SLIP: (f32, f32) = (0.32, 0.03);

/// How long a bot leaves a thing be whose use was refused, in seconds:
/// thrown between these. Mine.
const REFUSED: (f32, f32) = (3.0, 8.0);

/// How long after using one of a kind until it may use the next of that
/// kind, in seconds: thrown between these. Mine.
const AGAIN: (f32, f32) = (1.5, 4.5);

/// How far from the stall a bot counts itself as there already, in
/// metres, thrown about these each time it thinks: nearer than that it
/// goes across to buy whatever it was about; further, only as it is out
/// for amethyst anyway ([`Squad::black_offers`]). Mine.
const STALL_NEAR: (f32, f32) = (14.0, 30.0);

/// How much keener on the middle's amethyst a bot is that means to buy
/// something at the stall it cannot yet pay for: thrown about these each
/// time it thinks ([`Squad::black_pull`]). Mine: about as much as one more
/// piece lying on the pad is worth to it.
const PULL: (f32, f32) = (0.03, 0.14);

/// How far from the stall a bot may stand to buy at it, in metres: the
/// stall's own slack less the step a bot stops short of where it is going.
const STALL_WITHIN: f32 = SHOP_SLACK - 1.5;

/// How long after it comes to hold a Lucky Box a bot opens it, in
/// seconds, and how long it must have gone unhurt to: each thrown between
/// these as it first sees the box on its button. Mine.
const BOX_AFTER: (f32, f32) = (1.5, 9.0);
const BOX_CALM: (f32, f32) = (0.8, 3.0);

/// How far a bot looks about it for other teams, for all of this, in
/// metres.
const LOOKS: f32 = 45.0;

/// What the computer's players of a game have done with the Black
/// Market's things so far, all of them together, each count in
/// [`Utility::BLACK`]'s order ([`Squad::black_tally`]): how many times one
/// asked to use each (the Giant Potion: put it to its mouth), and how many
/// of those were refused; how many blows they aimed at units; and for how
/// many frames one drove an RC car. For measuring them by whole games.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tally {
    pub asked: [u32; 9],
    pub refused: [u32; 9],
    pub blows: u32,
    pub driven: u32,
    /// What each part of Hajun's asks of 2026-12-14 counts for itself, a
    /// file to each.
    pub car: car::Counts,
    pub fight: fight::Counts,
    pub stall: stall::Counts,
    pub summons: summons::Counts,
    /// And what the game as it stands had them buy (since later on
    /// 2026-12-15, `situations`).
    pub situations: situations::Counts,
    /// And the combos they played (since 2026-12-16, `combos`).
    pub combos: combos::Counts,
}

/// Whether one that has run from another team's RC car waits a little way
/// out of its sight of it ([`CAR_WAIT`]) while its way lies toward the
/// car, rather than walk back into its sight and run again (since later
/// on 2026-12-14, mine): on Hajun's third map a car driven onto the island
/// in the lava sat there, which a car cannot get off but by the bridge it
/// came by, and one whose way to an amethyst pad lay over that island ran
/// from it and walked back at it frame by frame, a creep of a third of a
/// metre a second on a bridge, for as long as the car had left. It waits
/// as long as it keeps to how it stands toward that car (four to nine
/// seconds, [`Squad::regard`]) and then makes up its mind afresh as it
/// sees it: past it, at it, or away again. No throw of its own.
pub(super) const CARS_WAITED_OUT: bool = true;
/// How much further off than it sees a car it has run from ([`Nerves`]'
/// `car_sight`, thrown a life) one waits for it, as a share of that.
const CAR_WAIT: f32 = 0.25;

/// How a bot stands toward a unit of another team's it has seen
/// ([`Squad::mind_units`], [`Squad::mind_cars`]): made up once for each,
/// by a throw, and kept to for a while.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Regard {
    /// At it, until it is broken.
    Fights,
    /// On with what it was about, hitting it only when it is on it.
    Leaves,
    /// Away from it.
    Runs,
}

/// The numbers of a bot's own that all of this goes by, thrown once a
/// life, the first time any is wanted ([`Squad::nerves`]): one bot's "hurt"
/// is another's "fine". Every pair of numbers below is mine.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Nerves {
    /// The share of its health under which it counts itself hurt: no
    /// going in among people then, and a dart or a Knight for getting out.
    shy: f32,
    /// The share of their health under which it counts someone as good as
    /// dead, and no dart worth throwing at them.
    finish: f32,
    /// How much of a dart's range it trusts itself at.
    range: f32,
    /// How much of an EMP's ring it counts on.
    ring: f32,
    /// How near someone may be for it still to drink a Giant Potion, and
    /// how near they must be for it to think of one, in metres.
    sip: f32,
    giant_near: f32,
    /// How far from the island it raids it calls its Knight, in metres
    /// past the island's shore.
    knight_near: f32,
    /// How far off everyone of another team must be for it to stand and
    /// drive an RC car, in metres; how much of the car's whole run it
    /// trusts a way to be; and how much of the blast's reach from what it
    /// drives at it blows up.
    rc_safe: f32,
    rc_far: f32,
    rc_within: f32,
    /// How far off it notices a Knight or a ghoul, and an RC car, in
    /// metres.
    unit_sight: f32,
    car_sight: f32,
    /// How many sapphires and amethysts on it it counts as a lot to lose.
    rich: f32,
}

/// What an RC car's driver is driving it at.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mark {
    /// Whoever is in this seat.
    Seat(usize),
    /// The sentry with this number.
    Sentry(u32),
    /// The anchor of this team's, while it stands (Hajun: "55 off an
    /// anchor").
    Anchor(u8),
}

/// A bot's mind of the RC car it has out ([`Squad::drive`]).
#[derive(Clone, PartialEq, Debug)]
struct Wheel {
    /// When it sent the car off.
    since: f32,
    mark: Option<Mark>,
    /// The car's way to what it is driven at, and when that was last
    /// found (with `car::DRIVES_TO_THE_MIDDLE`, when it is looked for
    /// next).
    path: Vec<Vec2>,
    looked_at: f32,
    /// What it does about being hit with the stick in its hand, or about
    /// someone of another team coming right up to it, thrown the first
    /// time either happens: blow the car up where it is, or let it go.
    hit: Option<bool>,
    /// Since when the car has got no nearer what it is driven at, and how
    /// near it was then: a car that gets nowhere is given something else
    /// to go for, or blown up where it is with someone in its blast.
    stuck: (f32, f32),
    /// With `car::DRIVES_ON` (since 2026-12-16): when it last thought what
    /// to do about being pressed at the stick, and when it may think so
    /// again for anything but a fresh blow.
    decided: f32,
    again: f32,
    /// With `car::ROAMS` (since 2026-12-16): since when the car has not
    /// moved, and where it stood then (a car held short of where it goes
    /// is jumped, and then sent somewhere else); and when it was last
    /// jumped.
    moved: (f32, Vec2),
    jumped: f32,
}

impl Wheel {
    /// A car's wheel as it is sent off at `now`, driven at `mark`.
    fn new(now: f32, mark: Option<Mark>) -> Self {
        Wheel {
            since: now,
            mark,
            path: Vec::new(),
            looked_at: f32::NEG_INFINITY,
            hit: None,
            stuck: (now, f32::INFINITY),
            decided: now,
            again: f32::NEG_INFINITY,
            moved: (now, Vec2::splat(f32::INFINITY)),
            jumped: f32::NEG_INFINITY,
        }
    }
}

/// Everything a bot has in mind of the Black Market's (since 2026-12-13):
/// forgotten as it dies, and thrown afresh in its next life.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct Mind {
    /// What it means to buy at the stall this life, of what the stall
    /// sells this game, each with how many it would hold; and whether that
    /// has been thrown yet ([`Squad::wish`]).
    wished: bool,
    wish: Vec<(Utility, u8)>,
    /// How much amethyst it keeps back from the stall while it has no
    /// Aura Sword, which costs four.
    keeps: u16,
    /// How many Lucky Boxes it has opened this life.
    opened: u8,
    nerves: Option<Nerves>,
    /// When it may next use each of the nine, in [`Utility::BLACK`]'s
    /// order; and what it asked to use last, how many of it it held then,
    /// and when, to find out whether that was refused.
    again: [f32; 9],
    asked: Option<(Utility, u8, f32)>,
    /// When it opens the Lucky Box it holds, and how long it must have
    /// gone unhurt.
    box_at: Option<(f32, f32)>,
    /// Its RC car, while it drives one.
    wheel: Option<Wheel>,
    /// The units of other teams it has made up its mind about: which, how
    /// it stands toward each, and until when.
    units: Vec<(u32, Regard, f32)>,
    /// Whoever sleeps that it has made up its mind about: who, whether it
    /// leaves them asleep, and until when.
    sleepers: Vec<(usize, bool, f32)>,
    /// Whoever is a giant that it has made up its mind about: who, whether
    /// it meets them, and until when.
    giants: Vec<(usize, bool, f32)>,
    /// Whoever carries an EMP's ring onto its island: who, whether it goes
    /// for them, and until when.
    hunts: Option<(usize, bool, f32)>,
    /// What it has in mind for each part of what Hajun asked of them on
    /// 2026-12-14, a file to each: the RC Bomb; the Ground Slam, the Sleep
    /// Dart and the Giant Potion; buying at the stall; the EMP, the
    /// Graveyard, the Knight and the Life Grip.
    car: car::State,
    fight: fight::State,
    stall: stall::State,
    summons: summons::State,
    /// And what it makes of the game as it stands for what it buys there
    /// (since later on 2026-12-15, Hajun's "the ai should work with that 8
    /// item version").
    situations: situations::State,
    /// And the combo it is in the middle of (since 2026-12-16, Hajun's
    /// "some combo plays").
    combos: combos::State,
}

impl Mind {
    /// Whether it has made up its mind to leave whoever is in seat `other`
    /// asleep, a blow being what wakes them.
    pub(super) fn spares(&self, other: usize, now: f32) -> bool {
        self.sleepers.iter().any(|&(seat, spares, until)| seat == other && spares && now < until)
    }

    /// What it means to buy at the stall this life, and how many of each.
    #[cfg(test)]
    fn wish(&self) -> &[(Utility, u8)] {
        &self.wish
    }
}

/// How much of a good use's rate a senseless one has for a bot that plays
/// as well as `competence`, from 0, Bronze, to 1, Grandmaster.
fn slip(competence: f32) -> f32 {
    SLIP.0 + (SLIP.1 - SLIP.0) * competence.clamp(0.0, 1.0)
}

/// How daring a bot is, from 0 to 1: its boldness ([`super::Temper::bold`],
/// which is about 1, from the wariest kind's 0.65 to the boldest's 1.4)
/// laid out between those.
fn daring(bold: f32) -> f32 {
    ((bold - 0.6) / 0.9).clamp(0.0, 1.0)
}

/// The way a body turned `yaw` faces, across the ground.
fn ahead(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}

/// The heading that looks along `off`, as a plank heads.
fn heading(off: Vec2) -> f32 {
    (-off.x).atan2(-off.y)
}

/// Where a kind of the nine stands among them, for [`Mind::again`].
fn place(kind: Utility) -> usize {
    crate::bridge_wars::black::place_of(kind).min(8)
}

/// What a bot sees of the people about it, for one frame: everyone of
/// another team it can see, by seat, and its teammate if they are in play.
struct Facts {
    foes: Vec<(usize, Vec3)>,
    nearest: f32,
    mate: Option<(usize, Vec3)>,
}

impl Facts {
    fn of(bot: &Bot, view: &View) -> Self {
        let seat = bot.seat;
        let team = arena_team(seat);
        let here = bot.body.at.xz();
        let foes: Vec<(usize, Vec3)> = view
            .seats
            .iter()
            .enumerate()
            .filter(|&(other, seen)| other < ARENA_SEATS && seen.alive && seen.in_play && !seen.unseen && arena_team(other) != team)
            .filter(|(_, seen)| seen.at.xz().distance(here) < LOOKS)
            .map(|(other, seen)| (other, seen.at))
            .collect();
        let nearest = foes.iter().map(|(_, at)| at.xz().distance(here)).fold(f32::INFINITY, f32::min);
        let mate = mate_of(seat);
        let mate = view.seats.get(mate).filter(|seen| seen.alive && seen.in_play).map(|seen| (mate, seen.at));
        Self { foes, nearest, mate }
    }

    /// How many of the other teams are within `within` of `at`.
    fn about(&self, at: Vec2, within: f32) -> usize {
        self.foes.iter().filter(|(_, foe)| foe.xz().distance(at) < within).count()
    }
}

impl Mind {
    /// A new life's: nothing of the last's, but what of its mind for
    /// combos lasts (since 2026-12-16, `combos::SAVES_FOR_A_PAIR`).
    pub(super) fn reborn(&self) -> Mind {
        Mind { combos: self.combos.reborn(), ..Mind::default() }
    }
}

/// What the bot would buy at the stall this moment, if anything: the first
/// thing of what it means to hold that the stall sells this game, that it
/// holds fewer of than it means to, has a button for, and can pay for with
/// what it keeps back for the Aura Sword left over.
fn black_buys(bot: &Bot, view: &View) -> Option<Ware> {
    let stock = view.stock?;
    let seat = bot.seat;
    let purse = view.purses.get(seat).copied().unwrap_or_default();
    let kit = view.outfits.kit(seat);
    let team = view.outfits.team(seat);
    // (The less, the more amethyst there is about: since 2026-12-14,
    // `stall::keeps_now`.)
    let keeps = stall::keeps_now(bot, view);
    bot.black.wish.iter().find_map(|&(kind, many)| {
        let ware = Ware::Utility(kind);
        let (item, cost) = price(ware, &kit, &team)?;
        let had = kit.held(kind) + if kind == Utility::LuckyBox { bot.black.opened } else { 0 };
        // (And a button to put it on, since 2026-12-14; `price` above has
        // no price for a thing with no button for it already, so this
        // changes nothing but says it here: the checker's, the same day.)
        let button = !stall::THINKS_AGAIN || kit.slot_for(kind).is_some();
        // (What it keeps back for the sword is amethyst: nothing of a
        // price in skulls, since 2026-12-15.)
        let keeps = if item == crate::Item::Amethyst { keeps } else { 0 };
        // (And of a pair it means to buy together, the other's price too,
        // holding neither: since 2026-12-16, `combos::BUYS_TOGETHER`.)
        let together = combos::held_back_for(bot, view, kind);
        (stock.contains(&kind) && had < many && button && purse[item.index()] >= cost.saturating_add(keeps).saturating_add(together)).then_some(ware)
    })
}

/// Whether the bot means to buy something at the stall that it does not
/// yet hold as many of as it means to, paid for or not.
fn black_wants(bot: &Bot, view: &View) -> bool {
    let Some(stock) = view.stock else {
        return false;
    };
    let kit = view.outfits.kit(bot.seat);
    let team = view.outfits.team(bot.seat);
    bot.black.wish.iter().any(|&(kind, many)| {
        let had = kit.held(kind) + if kind == Utility::LuckyBox { bot.black.opened } else { 0 };
        stock.contains(&kind) && had < many && price(Ware::Utility(kind), &kit, &team).is_some()
    })
}

/// Whoever carries an EMP's ring onto the bot's island that it has made up
/// its mind to go for ([`Squad::mind_others`]), while they are to be seen
/// and near enough to go at: for [`Squad::foe`], before anyone else.
pub(super) fn presser(bot: &Bot, view: &View) -> Option<usize> {
    let (who, goes, until) = bot.black.hunts?;
    let seen = view.seats.get(who)?;
    let near = seen.at.xz().distance(bot.body.at.xz()) < 25.0 && (seen.at.y - bot.body.at.y).abs() < 2.5;
    (goes && view.elapsed < until && seen.alive && seen.in_play && !seen.unseen && near).then_some(who)
}

impl Squad {
    /// The computer's players of this game buy nothing at the Black
    /// Market's stall from now on: for playing whole games with and
    /// without it over the same dice, to see what the stall does to a
    /// game (the server's `many_games_of_bots`, `RT_STALL=off`).
    pub fn shun_the_stall(&mut self) {
        self.shuns_the_stall = true;
    }

    /// What the computer's players have done with the Black Market's
    /// things in this game so far ([`Tally`]).
    pub fn black_tally(&self) -> Tally {
        self.black_tally
    }

    /// The bot's own numbers for all of this, thrown the first time any is
    /// wanted in a life ([`Nerves`]).
    fn nerves(&mut self, bot: &mut Bot) -> Nerves {
        if let Some(nerves) = bot.black.nerves {
            return nerves;
        }
        let dice = &mut self.black_dice;
        let temper = bot.temper;
        let nerves = Nerves {
            shy: dice.around(0.2, 0.5) - 0.1 * (daring(temper.bold) - 0.5),
            finish: dice.around(0.1, 0.3),
            range: dice.around(0.5, 0.95),
            ring: dice.around(0.65, 1.0),
            sip: dice.around(4.5, 8.0),
            // (11 to 20 until 2026-12-14: a third of the giants in 200
            // games landed no blow on anyone.)
            giant_near: dice.around(8.5, 15.0),
            knight_near: dice.around(4.0, 40.0),
            rc_safe: dice.around(11.0, 20.0),
            rc_far: dice.around(0.3, 0.7),
            rc_within: dice.around(0.4, 0.85),
            unit_sight: dice.around(7.0, 13.0),
            car_sight: dice.around(6.0, 14.0) * (0.6 + 0.4 * temper.minds),
            rich: dice.around(4.0, 10.0),
        };
        bot.black.nerves = Some(nerves);
        nerves
    }

    // ------------------------------------------------------------ buying

    /// What the bot means to buy at the stall this life, thrown the first
    /// time it thinks in it, once it is told what the stall sells
    /// ([`View::stock`]): of what it sells this game (four things until
    /// 2026-12-15, all eight since), by its kind's leanings to
    /// them ([`super::Persona::carries`]), on no more buttons than it keeps
    /// for them, none for many a life and two for few, more the better it
    /// plays (as its other things are, [`super::more_pockets`]); and how
    /// much amethyst it keeps back for the Aura Sword meanwhile, anything
    /// from none of the sword's four to all of them (the brief's: "what it
    /// keeps back for the Aura Sword, by a spread"). Every number mine.
    fn wish(&mut self, bot: &mut Bot, view: &View) {
        if bot.black.wished || !BUYS_AT_THE_STALL || self.shuns_the_stall {
            return;
        }
        let Some(stock) = view.stock else {
            return;
        };
        bot.black.wished = true;
        // What the game as it stands calls for, and what it does not,
        // weighing its kind's leanings up and down (since later on
        // 2026-12-15, `situations`: its bars thrown first; with every case
        // off, nothing thrown and nothing weighed).
        self.throw_bars(bot);
        let read = self.reading(bot, view);
        self.weighed(&read);
        let dice = &mut self.black_dice;
        let leanings = &bot.persona.carries[9..];
        // (0.3 to 2.2 until 2026-12-14: over 100 games on the town's map
        // each thing was come by in a third of the games its stall sold
        // it in. 0.5 to 2.5 until later that day, and more since: Hajun,
        // "make them buy black market items (right now they rarely do)",
        // `stall::wished_buttons`.)
        let mut buttons = stall::wished_buttons(dice.roll(), bot.competence);
        // (However many it sells: four until 2026-12-15, all eight since,
        // `black::ALL_SOLD`; how many buttons it keeps for them is thrown
        // above whatever that is.)
        let sold: Vec<Utility> = stock.iter().copied().collect();
        let mut odds: Vec<f32> = sold.iter().map(|kind| if joined(*kind) { leanings[place(*kind)] * read.weight[place(*kind)] } else { 0.0 }).collect();
        let mut wish = Vec::new();
        while buttons > 0 && odds.iter().any(|odd| *odd > 0.0) {
            // One of them, the likelier the more it leans to it.
            let mut left = dice.roll() * odds.iter().sum::<f32>();
            let which = odds
                .iter()
                .position(|odd| {
                    left -= *odd;
                    *odd > 0.0 && left < 0.0
                })
                .unwrap_or_else(|| odds.iter().rposition(|odd| *odd > 0.0).unwrap_or(0));
            let leaning = std::mem::replace(&mut odds[which], 0.0);
            // And not surely even that one: a slight leaning is mostly
            // nothing bought.
            if dice.roll() >= stall::takes_up(leaning) {
                continue;
            }
            let kind = sold[which];
            // (How many, by the leaning as weighed, never more than a
            // whole one's: since later on 2026-12-15, `situations`.)
            let leaning = leaning.min(1.0);
            let many = match kind {
                Utility::Dart => 1 + (dice.roll() * leaning * 4.0) as u8,
                Utility::Slam | Utility::Emp | Utility::Grip if dice.roll() < leaning => 2,
                // (A box to a button.)
                Utility::LuckyBox if buttons > 1 && dice.roll() < 0.5 * leaning => 2,
                _ => 1,
            }
            .min(crate::bridge_wars::most_held(kind).max(1));
            buttons = buttons.saturating_sub(if kind == Utility::LuckyBox { usize::from(many) } else { 1 });
            wish.push((kind, many));
        }
        // (Why each was wished, kept in mind and counted.)
        for &(kind, _) in &wish {
            self.wished(bot, kind, read.why(kind));
        }
        bot.black.wish = wish;
        // (And now and then the other half of a combo it means to hold one
        // half of: since 2026-12-16, `combos::BUYS_BOTH`, on dice of their
        // own.)
        self.pair_up(bot, &sold, &read.weight);
        let dice = &mut self.black_dice;
        // The sword first, the stall first, or a part of the sword's price
        // kept: one that lives to fight keeps more. (-0.6 to 1.6 until
        // 2026-12-14: a third of lives kept the whole price, and what the
        // stall sells for three, the Graveyard, the Knight and the RC Bomb,
        // were seldom come by on the town's map; `stall::SAVES`.)
        let saves = (dice.between(stall::SAVES.0, stall::SAVES.1) + 0.5 * (bot.temper.pvp - 0.5)).clamp(0.0, 1.0);
        bot.black.keeps = (saves * 4.0).round() as u16;
        // (And how much amethyst about takes the bite out of that: since
        // 2026-12-14, `stall::keeps_now`.)
        if stall::KEEPS_LESS_WITH_PLENTY {
            bot.black.stall.plenty = Some(dice.around(stall::PLENTY.0, stall::PLENTY.1));
        }
        // (And whether it holds amethyst for the stall from the red stand,
        // and how rich it keeps a button more for it: since 2026-12-14,
        // `stall::stall_reserve`, `stall::keeps_a_button`.)
        self.throw_holds(bot);
        if stall::RICHER_KEEPS {
            bot.black.stall.rich = Some(self.black_dice.around(stall::RICH.0, stall::RICH.1));
        }
    }

    /// How many of its buttons the bot has for the things its island's
    /// stand sells ([`super::shopping`]): all of them, but those it keeps
    /// for what it means to buy at the stall and has not yet, while there
    /// is a way from where it is to the stall (with none, it fills its
    /// buttons as it always did). What it means to buy there is thrown
    /// here, the first time ([`Squad::wish`]).
    pub(super) fn black_room(&mut self, bot: &mut Bot, view: &View) -> usize {
        self.wish(bot, view);
        // (With amethyst to spare and nothing left it means to buy, it
        // thinks again: since 2026-12-14, `stall::think_again`.)
        self.think_again(bot, view);
        // (One more as it grows rich: since 2026-12-14,
        // `stall::keeps_a_button`.)
        let more = usize::from(stall::keeps_a_button(bot, view));
        if (bot.black.wish.is_empty() && more == 0) || self.black_stand(view.nav, bot.body.at.xz()).is_none() {
            return crate::UTILITY_SLOTS;
        }
        let kit = view.outfits.kit(bot.seat);
        let kept: usize = bot
            .black
            .wish
            .iter()
            .map(|&(kind, many)| match kind {
                Utility::LuckyBox => usize::from(many.saturating_sub(kit.held(kind) + bot.black.opened)),
                // (A Knight that guards and lives, since later on
                // 2026-12-15: none is sold it meanwhile, and none wants a
                // button.)
                Utility::Knight if crate::bridge_wars::black::knight::GUARDS && kit.knight_until != 0 => 0,
                _ => usize::from(kit.slot_of(kind).is_none()),
            })
            .sum();
        crate::UTILITY_SLOTS.saturating_sub(kept + more)
    }

    /// Where a bot stands to buy at the Black Market's stall, if there is
    /// a way there from `here` over land and planks: the clear ground
    /// nearest the stall, found once a game. No way of its own is made to
    /// it: a bot comes by the stall as it comes for the amethyst beside
    /// it, over whatever its team has built. Since 2026-12-14 a jump on
    /// the way counts too, as it does for its own stands
    /// ([`Squad::reachable`]): a team whose way in is a bridge to one of the
    /// stone steps round the island in the void (the town's map) had the
    /// stall out of reach, a jump from where its bridge ended
    /// (`stall::BY_A_JUMP`).
    pub(super) fn black_stand(&mut self, nav: &Nav, here: Vec2) -> Option<Vec2> {
        let stand = *self.stall.get_or_insert_with(|| {
            let stall = nav.layout().black_market;
            nav.grid().nearest_clear(stall, STALL_WITHIN).filter(|stand| stand.distance(stall) < STALL_WITHIN)
        });
        stand.filter(|stand| if stall::BY_A_JUMP { Self::reachable(nav, here, *stand) } else { nav.connected(here, *stand) })
    }

    /// How much keener the bot is on the amethyst of the pad in the very
    /// middle, which the stall is beside on both maps, for meaning to buy
    /// something at the stall: nothing with nothing it means to buy.
    pub(super) fn black_pull(&mut self, bot: &Bot, view: &View) -> f32 {
        if !black_wants(bot, view) {
            return 0.0;
        }
        self.black_dice.around(PULL.0, PULL.1)
    }

    /// The bot's going to the stall to buy, among everything else it might
    /// be doing ([`Squad::think`]): only with something it means to buy
    /// there and can pay for this moment, and a way to the stall; from near
    /// by whatever it is about, and from further off only if it is `out`,
    /// one that goes for amethyst anyway.
    ///
    /// Since 2026-12-14 (Hajun: "make them buy black market items (right
    /// now they rarely do)"): from further off too when it can pay, whatever
    /// it is about, a little less keenly than one out for amethyst; and
    /// either the keener the longer it has been able to pay
    /// ([`Squad::stall_urge`]), never over what is more pressing (0.87, as
    /// its own stands).
    pub(super) fn black_offers(&mut self, bot: &mut Bot, view: &View, out: bool, offers: &mut Vec<(f32, Goal)>) {
        // (Gone from the stall, it may think again there the next time it
        // comes: since later on 2026-12-15, `situations`.)
        Self::leave_the_stall(bot, view);
        let ware = black_buys(bot, view);
        let urge = if view.stock.is_some() { self.stall_urge(bot, view, ware.is_some()) } else { 0.0 };
        let Some(ware) = ware else {
            return;
        };
        let here = bot.body.at.xz();
        let Some(stand) = self.black_stand(view.nav, here) else {
            self.black_tally.stall.cut_off += 1;
            return;
        };
        let away = here.distance(stand);
        // (Keener for what the game calls for, and as the end comes with
        // skulls to spend: since later on 2026-12-15, `situations`.)
        let urge = urge + self.situation_urge(bot, view, ware);
        // (And for a pair it saves for, both paid for: since 2026-12-16,
        // `combos::SAVES_FOR_A_PAIR`.)
        let urge = urge + self.combo_urge(bot, ware);
        let told = &mut self.black_tally.stall;
        let dice = &mut self.black_dice;
        let pressing = offers.iter().any(|(_, goal)| matches!(goal, Goal::Defend | Goal::Guard | Goal::Retreat));
        let urge = if pressing { 0.0 } else { urge };
        let score = if away < dice.around(STALL_NEAR.0, STALL_NEAR.1) {
            told.near += 1;
            0.68 + dice.around(0.0, 0.1)
        } else if out {
            told.out += 1;
            // (A metre counted against the stall three quarters what it
            // was, since 2026-12-14: from its own island it was out of the
            // question.)
            0.5 + dice.around(0.04, 0.16) - away / if stall::FROM_FURTHER { 400.0 } else { 300.0 } + urge
        } else if stall::FROM_FURTHER {
            told.further += 1;
            0.46 + dice.around(0.0, 0.12) - away / 400.0 + urge
        } else {
            return;
        };
        offers.push((score.min(0.87), Goal::Shop(ware)));
    }

    // ------------------------------------------------------------- using

    /// Whichever of the Black Market's nine the bot holds, each used in
    /// its own time by who the bot is: one use a frame at the most, into
    /// `order`. With its RC car out, it stands and drives that, and the
    /// way it walks this frame (nowhere) is given back; otherwise nothing
    /// is, and it goes on with what it was about.
    pub(super) fn mind_black(&mut self, bot: &mut Bot, view: &View, dt: f32, order: &mut Order) -> Option<Vec2> {
        let (now, seat) = (view.elapsed, bot.seat);
        // (The combo it is in the middle of, since 2026-12-16: `combos`.)
        self.mind_combo(bot, view, dt);
        if let Some(walk) = self.drive(bot, view, dt, order) {
            return Some(walk);
        }
        // A wait of its Lifeline no longer under way that was not asked at
        // its end ([`Squad::lifeline_due`]): spilt by a blow, or by
        // whatever else puts a drink down.
        if bot.drinking.is_none() && bot.black.summons.waits.take().is_some() {
            self.black_tally.summons.spilt += 1;
        }
        let kit = view.outfits.kit(seat);
        if !Utility::BLACK.iter().any(|kind| kit.held(*kind) > 0) {
            bot.black.asked = None;
            bot.black.box_at = None;
            return None;
        }
        // What it asked last, and still holds every one of: refused.
        if let Some((kind, held, at)) = bot.black.asked
            && now > at
        {
            if kit.held(kind) >= held {
                bot.black.again[place(kind)] = now + self.black_dice.around(REFUSED.0, REFUSED.1);
                self.black_tally.refused[place(kind)] += 1;
            }
            bot.black.asked = None;
        }
        let busy = order.throw.is_some()
            || order.blast.is_some()
            || order.snare.is_some()
            || order.sentry.is_some()
            || order.drink.is_some()
            || order.black.is_some();
        if busy || bot.drinking.is_some() || !bot.body.free(view.nav) {
            return None;
        }
        let nerves = self.nerves(bot);
        let facts = Facts::of(bot, view);
        let ready = |bot: &Bot, kind: Utility| joined(kind) && kit.held(kind) > 0 && now >= bot.black.again[place(kind)];

        // The Giant Potion is drunk, as any potion is.
        if ready(bot, Utility::Giant) && self.giant(bot, view, &facts, &nerves, dt) {
            bot.drinking = Some((now + DRINK_SECS, Utility::Giant));
            // (Not again for the drink and a moment, since 2026-12-14, mine:
            // a drink a blow spilt was not tried again for ten seconds, as
            // long as a giant lasts, and half of them were spilt. A giant
            // drinks none meanwhile: `Squad::giant`.)
            bot.black.again[place(Utility::Giant)] = now
                + if fight::GIANT_AGAIN_SOON {
                    DRINK_SECS + self.black_dice.around(fight::GIANT_AGAIN.0, fight::GIANT_AGAIN.1)
                } else {
                    GIANT_SECS
                };
            self.black_tally.asked[place(Utility::Giant)] += 1;
            // (A Ground Slam after it, as it is thrown: `combos`.)
            self.combo_after(bot, view, Utility::Giant);
            return None;
        }
        // The rest, the most pressing first: a teammate to save before
        // anything, and the car, which takes it out of everything else,
        // last.
        for kind in [
            Utility::Grip,
            Utility::LuckyBox,
            Utility::Slam,
            Utility::Dart,
            Utility::Emp,
            Utility::Graveyard,
            Utility::Knight,
            Utility::RcBomb,
        ] {
            if !ready(bot, kind) {
                continue;
            }
            // The Lifeline (since 2026-12-15) is waited for first, as a
            // potion is drunk, and asked as that runs out
            // (`Squad::lifeline_due`, from where a drink ends): not again
            // for the wait and a moment, as the Giant Potion is not.
            if kind == Utility::Grip && LIFELINE {
                if let Some((case, victim)) = self.lifeline(bot, view, &facts, &nerves, dt) {
                    bot.drinking = Some((now + DRINK_SECS, Utility::Grip));
                    bot.black.summons.waits = Some((case as u8, victim));
                    self.black_tally.summons.waits += 1;
                    bot.black.again[place(kind)] = now + DRINK_SECS + self.black_dice.around(AGAIN.0, AGAIN.1);
                    break;
                }
                continue;
            }
            let used = match kind {
                Utility::Grip => self.grip(bot, view, &facts, &nerves, dt),
                Utility::LuckyBox => self.lucky(bot, view),
                Utility::Slam => self.slam(bot, view, &facts, &nerves, dt),
                Utility::Dart => self.dart(bot, view, &facts, &nerves, dt),
                Utility::Emp => self.emp(bot, view, &facts, &nerves, dt),
                Utility::Graveyard => self.graveyard(bot, view, &facts, &nerves, dt),
                Utility::Knight if crate::bridge_wars::black::knight::GUARDS => self.guard_knight(bot, view, dt),
                Utility::Knight => self.knight(bot, view, &facts, &nerves, dt),
                _ => self.rc(bot, view, &facts, &nerves, dt),
            };
            if let Some(used) = used {
                // (How far, held to the thing's own reach here: offline a
                // bot's order goes to the thing as it is, where a person's
                // is held to it as they aim and the server holds anyone's.)
                let used = match used {
                    Use::Slam { heading, far } => Use::Slam { heading, far: far.clamp(SLAM_NEAREST, SLAM_FURTHEST) },
                    Use::Graveyard { heading, far } => Use::Graveyard { heading, far: far.clamp(DYNAMITE_NEAREST, DYNAMITE_FURTHEST) },
                    used => used,
                };
                order.black = Some(used);
                bot.black.asked = Some((kind, kit.held(kind), now));
                bot.black.again[place(kind)] = now + self.black_dice.around(AGAIN.0, AGAIN.1);
                self.black_tally.asked[place(kind)] += 1;
                // (Something after it, as it is thrown: `combos`.)
                self.combo_after(bot, view, kind);
                break;
            }
        }
        None
    }

    /// Whether the bot opens the Lucky Box it holds now: so long after it
    /// came to hold it, thrown for each box, and not while it is being
    /// hit (the brief's: "opens a Lucky Box after a spread of seconds when
    /// it is not being hit").
    fn lucky(&mut self, bot: &mut Bot, view: &View) -> Option<Use> {
        let now = view.elapsed;
        let dice = &mut self.black_dice;
        let (at, calm) =
            *bot.black.box_at.get_or_insert_with(|| (now + dice.around(BOX_AFTER.0, BOX_AFTER.1), dice.around(BOX_CALM.0, BOX_CALM.1)));
        if now < at || now - bot.hurt_at < calm {
            return None;
        }
        let slot = view.outfits.kit(bot.seat).stacks(Utility::LuckyBox).next()?;
        bot.black.box_at = None;
        bot.black.opened = bot.black.opened.saturating_add(1);
        Some(Use::LuckyBox { slot: slot as u8 })
    }

    /// Whether the bot uses its Life Grip on its teammate now (Hajun: "it
    /// pulls your teammate through the air wherever they are to in front
    /// of you, on solid land or bridge"): for one falling past the ground
    /// with nothing under them, at once, as fast as it is; for one lying
    /// flat (run over, slammed or asleep) or held by a trap with another
    /// team beside them, or hurt among two of them, soon; for one a bus
    /// has laid on the road with nobody by, in a while, before the next
    /// bus. **Never** unless there is ground that is staying in front of
    /// it to put them on (the thing's own rule puts them beside it or at
    /// its feet where there is none in front, and refuses with none at
    /// all, `grip::landing`: a bot asks for the best of those alone, and
    /// is on the ground itself, [`Squad::mind_black`]), nor, but for one
    /// falling, to where as many of the other teams stand as where they
    /// are, nor one near enough to walk over (how near thrown a life, 6.5
    /// to 10 m), nor one who drives an RC car, whose car would be left
    /// where they cannot see to. One who is winning their fight, or stands
    /// at their shop, is in none of these troubles. Now and then, a poor
    /// player's, for a teammate in no trouble at all.
    ///
    /// **And since 2026-12-14 for the fight** (Hajun: "use it when ur in a
    /// fight and u want teammate support to fight the battle, or use it
    /// when u are the only defender in ur base and there is an invader and
    /// u need help to neutralize the enemy raider and ur in ur base, or use
    /// it offensively too to bring ur teammate to go on the raid with u";
    /// `black/summons.rs` has the numbers): home to it, it on its own
    /// island's land with someone of another team's on it or at its anchor
    /// and its teammate away from it; to a raid, as it comes ashore on the
    /// island it raids, a teammate that is whole; and to its fight, from
    /// some way off, a teammate that is whole. In none of the three a
    /// teammate in a fight of their own, at another team's anchor, lying
    /// down or held (mine: for a person as for one of the computer's, never
    /// pulled out of a fight or away from an anchor they hit). Where the
    /// teammate would come down among the other teams is no longer a never
    /// for these three (a pull into a fight is the point) but the less
    /// ready the more of them wait there, a wit the less again; and still
    /// a never for a teammate that is hurt.
    fn grip(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<Use> {
        let nav = view.nav;
        let (mate, at) = facts.mate?;
        let seen = view.seats[mate];
        let here = bot.body.at.xz();
        let front = here + ahead(bot.body.yaw) * GRIP_AHEAD;
        if !nav.stays_at(front) || nav.ground(front).is_none() {
            return None;
        }
        let there = at.xz();
        if there.distance(here) < GRIP_NEAR {
            return None;
        }
        let falling = nav.ground(there).is_none_or(|ground| at.y < ground - 3.0) && at.y < bot.body.at.y - 1.2;
        let drives = view.units.iter().any(|unit| unit.kind == UnitKind::Car && usize::from(unit.owner) == mate);
        if !falling && (drives || there.distance(here) < nerves.sip + 2.0) {
            return None;
        }
        let (theirs, mine) = (facts.about(there, 6.0), facts.about(front, 6.0));
        let pressed = (seen.flat && facts.about(there, 5.0) > 0)
            || (seen.held.is_some() && facts.about(there, 7.0) > 0)
            || (theirs >= 2 && seen.health < nerves.shy + 0.2);
        // Laid flat by a bus, nobody by: on a road, where the next comes.
        let on_the_road = seen.flat && !seen.asleep && theirs == 0 && seen.up_in > 3.0 && view.traffic.is_some();
        // (His three of 2026-12-14.)
        let numbers = self.summons_numbers(bot);
        let pull = summons::Pull::of(bot, view, facts, at, front);
        let team = arena_team(bot.seat);
        let away = there.distance(here);
        let wits = bot.temper.wits;
        let on_land = |region: Region| nav.grid().region(here) == Some(region) && !nav.on_plank(here);
        let free = !pull.mate_fights && !pull.mate_at_an_anchor && !seen.flat && seen.held.is_none() && !(seen.health < nerves.shy + 0.1 && pull.waiting > 0);
        let crowd = 1.0 / (1.0 + (0.4 + 0.6 * wits) * pull.waiting.saturating_sub(1) as f32);
        let mate_defends = self.bots.get(mate).and_then(Option::as_ref).is_some_and(|mate| matches!(mate.goal, Goal::Defend | Goal::Guard));
        let home = summons::GRIP_HOME && free && pull.raided && on_land(Region::Team(team)) && !pull.mate_home && seen.health >= numbers.grip_hale - 0.15;
        let raid = summons::GRIP_TO_A_RAID
            && free
            && !mate_defends
            && !(pull.mate_home && pull.raided)
            && seen.health >= (numbers.grip_hale + 0.1).min(0.9)
            && away >= 0.6 * numbers.grip_far
            && match bot.goal {
                Goal::Raid(victim) => {
                    on_land(Region::Team(victim))
                        && nav.grid().region(there) != Some(Region::Team(victim))
                        && bot.raiding_since.is_some_and(|since| (numbers.grip_after..numbers.grip_after + summons::GRIP_RAID_FOR).contains(&(view.elapsed - since)))
                }
                _ => false,
            };
        let support = summons::GRIP_TO_ITS_FIGHT && free && pull.fights && seen.health >= numbers.grip_hale && away >= numbers.grip_far;
        // (Hurt, the readier for help; past its nerve, no readier, for it
        // may be gone before they are there to help: mine.)
        let hurt = match view.seats[bot.seat].health {
            hp if hp < nerves.shy => 1.0,
            hp if hp < 0.6 => 1.3,
            _ => 1.0,
        };
        let (case, keen) = if falling {
            (0, 6.0 * (0.4 + 0.6 * bot.competence))
        } else if pressed && mine < theirs {
            (1, 1.2 * (0.5 + 0.5 * bot.temper.wits))
        } else if on_the_road && mine == 0 {
            (2, 0.25 * (0.3 + 0.7 * bot.temper.wits))
        } else if home {
            (4, summons::GRIP_KEEN[1] * (0.6 + 0.4 * wits) * crowd)
        } else if raid {
            (5, summons::GRIP_KEEN[2] * (0.5 + 0.5 * wits) * crowd)
        } else if support {
            (3, summons::GRIP_KEEN[0] * (0.5 + 0.5 * wits) * crowd * hurt)
        } else if !pressed && mine == 0 && theirs == 1 {
            (6, 0.05 * slip(bot.competence))
        } else {
            (6, 0.0)
        };
        if self.black_dice.roll() >= dt * keen {
            return None;
        }
        self.noted(bot, summons::GRIP, case, view.elapsed);
        Some(Use::Grip)
    }

    /// Whether the bot begins the wait of its Lifeline now, to be carried
    /// to its teammate (since 2026-12-15; Hajun: "instead of making ur
    /// teammate teleport to you, you teleport to your teammate, after a
    /// shrinking timer effect like the potion effect"), and what for
    /// (`summons::LIFELINE_CASES`; with it, whose island its teammate
    /// raids). His three cases for the Life Grip, from the other of the
    /// two (`black/summons.rs` has his words and the numbers):
    ///
    /// * **home to defend**: its teammate on their island's land with an
    ///   invader on it or at its anchor, and it away from the island;
    /// * **to their raid**: its teammate ashore on another team's island,
    ///   it whole and armed, off that island;
    /// * **to their fight**: its teammate with someone of another team's
    ///   by them anywhere else, it whole and in no fight of its own, some
    ///   way off; the readier with them lying flat, held or hurt.
    ///
    /// And three of mine, for the one who is carried is now itself: **out
    /// of a trap** that holds it; **away, hurt**, with someone about and
    /// nobody by its teammate; and **from where it has no way home**
    /// ([`super::Bot::marooned`]), before it would step off the edge. Now
    /// and then, a poor player's, to a teammate with nothing going on.
    ///
    /// **Never** to a teammate with nothing that stays to come down on by
    /// them (`summons::lands_by`: in the air over nothing, falling, on
    /// planks that are coming down), nor one beside it already; never
    /// with someone of another team's near enough to spill the wait (how
    /// near thrown a life, as for a drink: [`Nerves::sip`]; held by a
    /// trap, a blow's reach and a step), nor within a moment of a blow
    /// (how long thrown a life); never out of a fight of its own, away
    /// from an anchor it is at, or, while its own anchor stands, off its
    /// own island with an invader on it, but to a teammate who is on it
    /// too; never, hurt, in among another team; and never from where it
    /// can jump home itself. Where it would come down among another team
    /// is the less ready the more of them wait there, a wit the less
    /// again.
    fn lifeline(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<(usize, Option<u8>)> {
        let nav = view.nav;
        let (mate, at) = facts.mate?;
        let seen = view.seats[mate];
        let me = view.seats[bot.seat];
        let (here, there) = (bot.body.at.xz(), at.xz());
        let away = there.distance(here);
        if away < GRIP_NEAR || !summons::lands_by(nav, at) || bot.steps_off.is_some() || bot.leaping.is_some() {
            return None;
        }
        let held = me.held.is_some();
        if facts.nearest < if held { summons::LIFELINE_HELD_CALM } else { nerves.sip } {
            return None;
        }
        let numbers = self.summons_numbers(bot);
        // (A blow a moment ago: another is coming, and would spill it.)
        if view.elapsed - bot.hurt_at < numbers.grip_after {
            return None;
        }
        let join = summons::Join::of(bot, view, at);
        let wits = bot.temper.wits;
        let kit = view.outfits.kit(bot.seat);
        let team = usize::from(arena_team(bot.seat)) % ARENA_TEAMS;
        let hurt = me.health < nerves.shy + 0.15;
        let whole = me.health >= numbers.grip_hale;
        // (Its own island's to keep: on it with an invader while its anchor
        // stands, it goes nowhere but to a teammate who is on it too.)
        let keeps = join.home && join.raided && view.anchors[team] > 0.0 && !join.mate_home;
        // (Its own to leave: in no fight, at no anchor of another team's,
        // and not the one at home with an invader.)
        let free = join.mine == 0 && !join.at_an_anchor && !(join.home && join.raided);
        let crowd = 1.0 / (1.0 + (0.4 + 0.6 * wits) * join.theirs.saturating_sub(1) as f32);
        // (A teammate of the computer's that is getting away is on no
        // raid, whatever island they are still on.)
        let mate_leaves = self.bots.get(mate).and_then(Option::as_ref).is_some_and(|mate| matches!(mate.goal, Goal::Retreat));
        // Out of a trap: to a teammate with nobody by them, or, whole, with
        // one.
        let trapped = summons::LIFELINE_OUT_OF_A_TRAP && held && !keeps && join.theirs <= usize::from(whole);
        // Hurt, with someone about: away to a teammate with nobody by them.
        let flees = summons::LIFELINE_AWAY_HURT && hurt && !held && !keeps && facts.nearest < summons::LIFELINE_CHASED && join.theirs == 0 && away >= numbers.grip_far;
        // (His three.)
        let home = summons::LIFELINE_HOME
            && join.mate_home
            && join.raided
            && !join.home
            && !join.at_an_anchor
            && join.mine == 0
            && away >= numbers.grip_far
            && me.health >= numbers.grip_hale - 0.15;
        let raid = join.mate_raids.filter(|&victim| {
            summons::LIFELINE_TO_THEIR_RAID
                && free
                && !mate_leaves
                && kit.sword > 0
                && me.health >= (numbers.grip_hale + 0.1).clamp(0.7, 0.9)
                && away >= 0.6 * numbers.grip_far
                && nav.grid().region(here) != Some(Region::Team(victim))
        });
        let support = summons::LIFELINE_TO_THEIR_FIGHT && free && whole && join.theirs > 0 && !join.mate_home && join.mate_raids.is_none() && away >= numbers.grip_far;
        let trouble = if seen.flat || seen.held.is_some() || seen.health < nerves.shy + 0.2 { summons::LIFELINE_TROUBLE } else { 1.0 };
        // With no way home and no jump of its own to one, to a teammate
        // who has one, or is home (a search, looked into only where none
        // of those above is why).
        let stranded = summons::LIFELINE_NO_WAY_HOME
            && !(trapped || home || raid.is_some() || support)
            && bot.marooned.is_some()
            && !held
            && join.theirs <= usize::from(whole)
            && self.lifeline_home(bot, view, there, join.mate_home);
        // (Out of a trap before anything; then his three, each the more
        // telling reason where it is also one of mine: one cut off out on
        // the map whose teammate has an invader at home goes home to
        // defend.)
        let (case, keen) = if trapped {
            (summons::OUT_OF_A_TRAP, summons::LIFELINE_KEEN[0] * (0.4 + 0.6 * wits))
        } else if home {
            (summons::HOME_TO_DEFEND, summons::GRIP_KEEN[1] * (0.6 + 0.4 * wits) * crowd)
        } else if raid.is_some() {
            (summons::TO_THEIR_RAID, summons::GRIP_KEEN[2] * (0.5 + 0.5 * wits) * crowd)
        } else if support {
            (summons::TO_THEIR_FIGHT, summons::GRIP_KEEN[0] * (0.5 + 0.5 * wits) * crowd * trouble)
        } else if stranded {
            (summons::NO_WAY_HOME, summons::LIFELINE_KEEN[2] * (0.4 + 0.6 * bot.competence))
        } else if flees {
            (summons::AWAY_HURT, summons::LIFELINE_KEEN[1] * (0.5 + 0.5 * wits))
        } else if !hurt && !held && free && join.theirs == 0 && away >= 2.0 * numbers.grip_far {
            (summons::A_SLIP, summons::LIFELINE_SLIP * slip(bot.competence))
        } else {
            (summons::A_SLIP, 0.0)
        };
        if self.black_dice.roll() >= dt * keen {
            return None;
        }
        Some((case, raid.filter(|_| case == summons::TO_THEIR_RAID)))
    }

    /// Whether a bot left with no way home has its Lifeline for one: no
    /// jump home of its own, from where it stands or from somewhere it
    /// can walk to (it takes that, [`super::Squad::jump_home`],
    /// `launch_home`), and a teammate, `there`, who is home or has a way
    /// there (one as cut off as it is, is nowhere to go). A search each,
    /// so looked into once a second while it is left so, and kept
    /// between.
    fn lifeline_home(&mut self, bot: &mut Bot, view: &View, there: Vec2, mate_home: bool) -> bool {
        let now = view.elapsed;
        if let Some((is, until)) = bot.black.summons.cut_off
            && now < until
        {
            return is;
        }
        let nav = view.nav;
        let here = bot.body.at.xz();
        let heart = self.spots(nav)[usize::from(arena_team(bot.seat)) % ARENA_TEAMS].heart;
        let high = bot.body.high;
        let jumps = !bot.leapt_back && (Self::jump_home(nav, here, heart, high).is_some() || Self::launch_home(nav, here, heart, high).is_some());
        let is = !jumps && (mate_home || Self::way_home(nav, there, heart, false));
        bot.black.summons.cut_off = Some((is, now + 1.0));
        is
    }

    /// The wait of the bot's Lifeline has run out ([`Squad::lifeline`]
    /// began it; called from where a drink ends, `Squad::intend`): it asks
    /// to be carried to its teammate, into `order`, as a person's device
    /// asks at the end of theirs; and means, set down, to stay for what it
    /// came for. Let go of with nothing asked, as a person puts it down by
    /// a press elsewhere, where its teammate is no longer there to come
    /// to, or has nothing that stays by them to come down on, or is beside
    /// it by now.
    pub(super) fn lifeline_due(&mut self, bot: &mut Bot, view: &View, order: &mut Order) {
        let Some((case, victim)) = bot.black.summons.waits.take() else {
            return;
        };
        let (now, seat) = (view.elapsed, bot.seat);
        let kit = view.outfits.kit(seat);
        let mate = mate_of(seat);
        let there = view.seats.get(mate).filter(|seen| seen.alive && seen.in_play).map(|seen| seen.at);
        // Why it is let go of, if it is: counted, for the whole games.
        let let_go = match there {
            None => Some(0),
            Some(at) if !summons::lands_by(view.nav, at) => Some(1),
            Some(at) if at.xz().distance(bot.body.at.xz()) < GRIP_NEAR => Some(2),
            Some(_) if kit.held(Utility::Grip) == 0 || order.black.is_some() => Some(3),
            // (Begun for their raid, and they have left the island raided
            // since: `summons::LIFELINE_RAID_LEFT`, since 2026-12-15.)
            Some(at)
                if summons::LIFELINE_RAID_LEFT
                    && usize::from(case) == summons::TO_THEIR_RAID
                    && victim.is_some_and(|victim| !summons::ashore_on(view.nav, at.xz(), victim)) =>
            {
                Some(4)
            }
            Some(_) => None,
        };
        if let Some(why) = let_go {
            self.black_tally.summons.let_go[why] += 1;
            return;
        }
        order.black = Some(Use::Grip);
        bot.black.asked = Some((Utility::Grip, kit.held(Utility::Grip), now));
        self.black_tally.asked[place(Utility::Grip)] += 1;
        self.noted(bot, summons::GRIP, usize::from(case), now);
        // (A Ground Slam as it comes down, as it is thrown: `combos`.)
        self.combo_after(bot, view, Utility::Grip);
        if summons::LIFELINE_STAYS {
            let until = now + self.black_dice.around(summons::LIFELINE_STAYS_FOR.0, summons::LIFELINE_STAYS_FOR.1);
            bot.black.summons.joined = match usize::from(case) {
                summons::TO_THEIR_FIGHT => Some((Goal::Hunt, until)),
                summons::TO_THEIR_RAID => victim.map(|victim| (Goal::Raid(victim), until)),
                _ => None,
            };
        }
    }

    /// Whether the bot slams now, and where (Hajun: "ur player character
    /// will jump/lunge toward the center of where u aimed it at and on
    /// landing, it will flatten every enemy character in that radius for 2
    /// seconds"): onto where two or more of the other teams will stand
    /// together as it lands, the readier the better it reads a game, and
    /// the more so on a raid for their anchor with its defenders about it;
    /// onto one alone, a fighter's; onto an RC car that is coming for it;
    /// and, left on planks with no land it can get to
    /// ([`super::Bot::marooned`]), across the hole to land that it can.
    /// **Never** onto anything but ground that is staying: no bridge that
    /// is coming down, and no place with nothing under it (the thing would
    /// take it out over the void and drop it there; nobody here means to
    /// go down with whom they land on). Nor from where the thing refuses
    /// it: held by a trap, or onto ground more than a slam's height over
    /// or under its own. Whoever is in the air, more than half a metre off
    /// the ground under them, a Leap Potion's jump, is not counted as
    /// caught, which a slam does not lay flat; one alone up there is
    /// slammed at only as a slip. Hurt, it goes in among them only as a
    /// slip.
    fn slam(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<Use> {
        let nav = view.nav;
        let here = bot.body.at.xz();
        let level = bot.body.at.y;
        let team = arena_team(bot.seat);
        let lands = |to: Vec2| nav.stays_at(to) && nav.ground(to).is_some_and(|ground| (ground - level).abs() < SLAM_HIGH);
        let aimed = |to: Vec2| {
            let off = to - here;
            here + off.normalize_or(Vec2::X) * off.length().clamp(SLAM_NEAREST, SLAM_FURTHEST)
        };
        if view.seats[bot.seat].held.is_some() {
            return None;
        }
        let up = |other: usize| view.seats.get(other).is_some_and(|seen| !seen.flat);
        // In the air, as someone on a Leap Potion is: it passes under them.
        // (Only on a Leap Potion, as the slam's own rule has it, since
        // 2026-12-14: `fight::ALOFT_ONLY_ON_A_LEAP`.)
        let now = view.elapsed;
        let aloft = |other: usize, at: Vec3| {
            let high = nav.ground(at.xz()).is_none_or(|ground| at.y > ground + crate::bridge_wars::black::slam::SLAM_ESCAPE_HIGH);
            high && (!fight::ALOFT_ONLY_ON_A_LEAP || view.outfits.kit(other).leaping(now))
        };
        let mut best: Option<(Vec2, f32, fight::Why, Option<usize>)> = None;
        let better = |best: &mut Option<(Vec2, f32, fight::Why, Option<usize>)>, to: Vec2, keen: f32, why: fight::Why, on: Option<usize>| {
            if keen > 0.0 && best.is_none_or(|(_, other, ..)| keen > other) {
                *best = Some((to, keen, why, on));
            }
        };
        let raid = matches!(bot.goal, Goal::Raid(_)) && matches!(bot.aim, Aim::Anchor | Aim::Cover) && bot.raiding_since.is_some();
        let hurt = view.seats[bot.seat].health < nerves.shy;
        let anchor = nav.layout().anchors[usize::from(team) % ARENA_TEAMS];
        for &(foe, at) in &facts.foes {
            let away = at.xz().distance(here);
            if !(SLAM_NEAREST..=SLAM_FURTHEST + 1.0).contains(&away) || !up(foe) {
                continue;
            }
            let secs = slam_secs(away);
            let foreseen = self.foresee(nav, foe, at.xz(), secs);
            let lead = if fight::SLAM_WHEN_SURE { fight::AIM_LEAD } else { 1.0 };
            let to = aimed(at.xz() + (foreseen - at.xz()) * lead);
            if !lands(to) {
                continue;
            }
            // (Higher or lower than where it comes down by more than its
            // reach and a little: not caught, since 2026-12-14.)
            let floor = nav.ground(to).unwrap_or(level);
            // (Where each will be as it comes down, since 2026-12-14, mine:
            // where they stood as it left the ground missed whoever was
            // running, and someone running at it most of all.)
            let then = |other: usize, at: Vec3| if fight::SLAM_WHERE_THEY_WILL_BE { self.foresee(nav, other, at.xz(), secs) } else { at.xz() };
            let caught = facts
                .foes
                .iter()
                .filter(|&&(other, at)| up(other) && !aloft(other, at) && then(other, at).distance(to) < SLAM_RADIUS * 0.85 && (at.y - floor).abs() < SLAM_HIGH - 0.3)
                .count();
            // One alone, by which of Hajun's it is ([`Squad::slam_one`]);
            // two and more, the readier the better it reads a game, and
            // more so on a raid or at its own anchor (Hajun: "or use it
            // when there is multiple ppl fighting").
            let at_anchors = raid || to.distance(anchor) < 6.0;
            let (keen, why) = match caught {
                0 if aloft(foe, at) => (0.3 * slip(bot.competence), fight::Why::Aloft),
                0 => (0.0, fight::Why::Aloft),
                1 => {
                    let (keen, why) = self.slam_one(bot, view, facts, nerves, foe, at);
                    (keen * if at_anchors && why == fight::Why::Engage { 1.5 } else { 1.0 }, why)
                }
                many => (
                    5.0 * (0.45 + 0.55 * bot.temper.wits) * (many - 1) as f32 * if at_anchors { 1.5 } else { 1.0 } * if hurt { slip(bot.competence) } else { 1.0 },
                    fight::Why::Crowd,
                ),
            };
            // (Caught, with a combo of the slam's under way, whatever its
            // own cases say: since later on 2026-12-16, `combos::SLAMS_AFTER`.)
            let keen = if caught > 0 { keen.max(self.slam_after(bot, view, at.xz())) } else { keen };
            let keen = keen * self.slam_sure(bot, foe, slam_secs(away)) * self.slam_not_theirs(bot, view, facts, nerves, foe, at);
            // (The readier for the combo it is in the middle of, onto
            // anyone it goes at, and the less ready while its Giant Potion
            // waits to be drunk for it: since 2026-12-16,
            // `combos::slam_boost`, `combos::slam_waits`.)
            let home = matches!(bot.goal, Goal::Defend | Goal::Guard);
            let keen = if matches!(why, fight::Why::Aloft) { keen } else { keen * self.slam_boost(bot, view, at.xz()) * self.waits_for(bot, view, Utility::Slam, home) };
            better(&mut best, to, keen, why, Some(foe));
        }
        for car in view.units.iter().filter(|unit| unit.kind == UnitKind::Car && unit.team() != team && !unit.unseen) {
            let at = car.at().xz();
            let away = at.distance(here);
            if !(SLAM_NEAREST..=SLAM_FURTHEST).contains(&away) {
                continue;
            }
            let going = (at - car.was.xz()) / dt.max(1e-3);
            let to = aimed(at + going * slam_secs(away));
            if lands(to) {
                better(&mut best, to, 2.0 * (0.2 + 0.8 * bot.temper.wits), fight::Why::Car, None);
            }
        }
        // Cut off: across to land, home's before any other.
        if best.is_none() && bot.marooned.is_some() {
            let home = nav.heart(Region::Team(team));
            let mut across: Option<(Vec2, bool)> = None;
            for far in [10.0, 8.5, 7.0, 5.5, 4.0] {
                for turn in 0..16 {
                    let to = here + Vec2::from_angle(turn as f32 * std::f32::consts::TAU / 16.0) * far;
                    if !lands(to) || nav.grid().height(to).is_none() || nav.connected(here, to) {
                        continue;
                    }
                    let homeward = nav.connected(to, home);
                    if across.is_none_or(|(_, was)| homeward && !was) {
                        across = Some((to, homeward));
                    }
                }
            }
            if let Some((to, _)) = across {
                better(&mut best, to, 3.0, fight::Why::Across, None);
            }
        }
        let (to, keen, why, on) = best?;
        if self.black_dice.roll() >= dt * keen {
            return None;
        }
        self.fight_used(bot, why, view.elapsed, on, None);
        self.combo_used(bot, Utility::Slam, on, view.elapsed);
        let off = to - here;
        // Turned on whoever was after it: in the fight with them now.
        if let (fight::Why::Bait, Some(on)) = (why, on) {
            self.turned_on(bot, on, view.elapsed, slam_secs(off.length()));
        }
        Some(Use::Slam {
            heading: heading(off),
            far: off.length(),
        })
    }

    /// Whether the bot throws a Sleep Dart now, and which way (Hajun: "it
    /// throws a sleep dart toward a line direction ... the first enemy it
    /// hits will go to sleep (flatten on the floor) for 5 seconds. taking
    /// any damage will wake the enemy"): at whoever stands by what it has
    /// come for on a raid, to get at that past them; at whoever is after
    /// it as it gets away, or beats it in a fight; at whoever is at its
    /// own anchor; and, a sneak's, at whoever it fights. Ahead of someone
    /// running, by as far as the dart takes, and off by how well it
    /// plays. **Never** at someone already lying down, nor at someone
    /// higher or lower than a dart at its chest meets. At someone a blow
    /// from dead and in its reach, which is a dart wasted, only as a slip;
    /// so too where the dart, flown out by its own rule
    /// (`bridge_wars::black::dart`: 30 m a second for 16 m, stopped by
    /// land and by an anchor that stands), would not come to them; and
    /// with its teammate in the line, or on them already, whose next blow
    /// wakes them, mostly not.
    fn dart(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<Use> {
        let nav = view.nav;
        let here = bot.body.at.xz();
        let level = bot.body.at.y;
        let team = usize::from(arena_team(bot.seat)) % ARENA_TEAMS;
        let layout = nav.layout();
        let me = view.seats[bot.seat];
        let wanted = match bot.goal {
            Goal::Raid(victim) if bot.raiding_since.is_some() && bot.aim == Aim::Loot => Some(layout.pads[usize::from(victim) % ARENA_TEAMS]),
            Goal::Raid(victim) if bot.raiding_since.is_some() && !fight::DART_THE_DEFENDER => match bot.aim {
                Aim::Anchor | Aim::Cover => Some(layout.anchors[usize::from(victim) % ARENA_TEAMS]),
                _ => None,
            },
            // (Their anchor, ashore for it or on its way in near:
            // `Squad::dart_for_anchor`.)
            _ => self.dart_for_anchor(bot, view),
        };
        // One against two: the one of them it puts to sleep, and the other
        // ([`Squad::one_of_two`]).
        let pair = self.one_of_two(bot, view, facts);
        // Carrying a lot, as it counts a lot; and its teammate, if they are
        // hurt, for whoever is on them.
        let purse = view.purses.get(bot.seat).copied().unwrap_or_default();
        let loaded = f32::from(purse[2] + purse[3]) >= nerves.rich;
        let beset = facts.mate.filter(|&(mate, _)| view.seats[mate].health < 0.5).map(|(_, at)| at.xz());
        let mut best: Option<(usize, Vec2, f32, fight::Why)> = None;
        for &(foe, at) in &facts.foes {
            let seen = view.seats[foe];
            let there = at.xz();
            let away = there.distance(here);
            // (A dart flies at its thrower's chest, and meets a body from
            // a little under its feet to its head.)
            let rise = at.y - level;
            if seen.flat || away > DART_RANGE * nerves.range || away < 1.0 || !(DART_HEIGHT - DART_OVER + 0.15..DART_HEIGHT + DART_UNDER - 0.15).contains(&rise) {
                continue;
            }
            let for_loot = bot.aim == Aim::Loot && bot.raiding_since.is_some();
            let (why, case) = if wanted.is_some_and(|wanted| there.distance(wanted) < 12.0) {
                if for_loot {
                    (1.2 * (0.4 + 0.6 * bot.temper.wits), fight::Why::Loot)
                } else {
                    // (Hajun, 2026-12-14: "use it to sleep the defender when
                    // raiding so that u can break the anchor".)
                    (2.0 * (0.5 + 0.5 * bot.temper.wits), fight::Why::Defender)
                }
            } else if pair.is_some_and(|(sleeper, _)| sleeper == foe) {
                // (Hajun: "or use it when its 1v2 so u sleep one and just
                // focus on one".)
                (2.4 * (0.4 + 0.6 * bot.temper.wits) * (0.6 + 0.4 * bot.temper.pvp), fight::Why::Pair)
            } else if matches!(bot.goal, Goal::Retreat) && away < 12.0 {
                // (Hajun: "or use it when someone is chasing u and ur low
                // hp".)
                (1.5 * if self.after_it(bot, foe, there) { 1.3 } else { 0.7 }, fight::Why::Chased)
            } else if bot.laying.is_some() && away < 10.0 {
                // (Laying its bridge, with someone coming at it over it.)
                (1.2, fight::Why::Getaway)
            } else if me.health < nerves.shy + 0.15 && away < 9.0 && self.after_it(bot, foe, there) {
                (1.2, fight::Why::Chased)
            } else if loaded && away < 8.0 {
                (0.8, fight::Why::Getaway)
            } else if beset.is_some_and(|mate| there.distance(mate) < 4.0) {
                (0.6 * (0.4 + 0.6 * bot.temper.wits), fight::Why::Mate)
            } else if matches!(bot.goal, Goal::Defend | Goal::Guard) && there.distance(layout.anchors[team]) < 6.0 {
                (0.6 * (0.4 + 0.6 * bot.temper.wits), fight::Why::Home)
            } else if let Some(keen) = Some(self.dart_for_fire(bot, view, foe)).filter(|keen| *keen > 0.0) {
                // (Out on a bridge, for the fireball after it, since
                // 2026-12-16: `combos::DART_THEN_FIRE`.)
                (keen, fight::Why::Strand)
            } else if bot.foe == Some(foe) {
                (0.12 + 0.5 * bot.persona.sneaks, fight::Why::Duel)
            } else {
                (0.0, fight::Why::Duel)
            };
            let wasted = seen.health < nerves.finish && away < REACH + 1.5;
            let crossed = facts.mate.is_some_and(|(_, mate)| {
                let along = (mate.xz() - here).dot((there - here).normalize_or_zero());
                (0.0..away).contains(&along) && (mate.xz() - here).perp_dot((there - here).normalize_or_zero()).abs() < DART_BAND
            });
            // (Its teammate at them already: the next blow wakes them.)
            let mobbed = facts.mate.is_some_and(|(_, mate)| mate.xz().distance(there) < REACH + 1.0);
            let keen = why * if wasted { slip(bot.competence) } else { 1.0 } * if crossed { 0.15 } else { 1.0 } * if mobbed { 0.3 } else { 1.0 };
            if keen > 0.0 && best.is_none_or(|(_, _, other, _)| keen > other) {
                best = Some((foe, there, keen, case));
            }
        }
        // (A Knight that guards the anchor it raids for, since later on
        // 2026-12-15: `fight::DART_THE_GUARD`.)
        if let Some((id, at, keen)) = self.guard_to_dart(bot, view, nerves).filter(|(.., keen)| best.is_none_or(|(.., other, _)| *keen > other)) {
            if self.black_dice.roll() >= dt * keen {
                return None;
            }
            let straight = heading(at.xz() - here);
            let anchors = standing_anchors(&layout.anchors, &view.anchors, Some(nav.grid()), level);
            let met = Dart::thrown(bot.body.at, straight).fly(DART_RANGE / DART_SPEED + 1.0, Some(nav.grid()), &anchors, &[(id, at)]);
            if !matches!(met, Some(Stop::Slept(_))) && self.black_dice.roll() >= slip(bot.competence) {
                return None;
            }
            self.fight_used(bot, fight::Why::Guard, view.elapsed, None, None);
            let off = (0.11 - 0.09 * bot.competence) * self.black_dice.bell() * 0.5;
            return Some(Use::Dart { heading: straight + off });
        }
        let (foe, there, keen, case) = best?;
        if self.black_dice.roll() >= dt * keen {
            return None;
        }
        // (For the fireball after it: only where the ball would take the
        // planks from under them, which takes a copy of the map to work
        // out, `combos::fire_takes`.)
        if case == fight::Why::Strand && !self.fire_takes(bot, view, foe) {
            return None;
        }
        let other = pair.filter(|_| case == fight::Why::Pair).map(|(_, other)| other);
        self.dart_at(bot, view, foe, there, case, other)
    }

    /// A Sleep Dart thrown at whoever is in `foe`, standing at `there`, for
    /// `case` (and of one of two, `other`): at where they will be by the
    /// time it comes; one that land or a standing anchor would stop, or
    /// that would not come to them, is a dart thrown away, and only a poor
    /// player throws it ([`slip`]). Told as used, and whoever it is at left
    /// asleep where the case has it ([`Squad::darted`]).
    fn dart_at(&mut self, bot: &mut Bot, view: &View, foe: usize, there: Vec2, case: fight::Why, other: Option<usize>) -> Option<Use> {
        let nav = view.nav;
        let here = bot.body.at.xz();
        let layout = nav.layout();
        let to = self.foresee(nav, foe, there, there.distance(here) / DART_SPEED);
        let straight = heading(to - here);
        // The dart flown out as its own rule flies it, at them where they
        // will be: one that land or a standing anchor would stop, or that
        // would not come to them, is a dart thrown away.
        let anchors = standing_anchors(&layout.anchors, &view.anchors, Some(nav.grid()), bot.body.at.y);
        let met = Dart::thrown(bot.body.at, straight).fly(
            DART_RANGE / DART_SPEED + 1.0,
            Some(nav.grid()),
            &anchors,
            &[(foe, Vec3::new(to.x, view.seats[foe].at.y, to.y))],
        );
        if !matches!(met, Some(Stop::Slept(_))) && self.black_dice.roll() >= slip(bot.competence) {
            return None;
        }
        self.fight_used(bot, case, view.elapsed, Some(foe), other);
        // A defender, or one of two, it leaves asleep ([`Squad::darted`]).
        self.darted(bot, foe, other, case, view.elapsed, to.distance(here) / DART_SPEED);
        let off = (0.11 - 0.09 * bot.competence) * self.black_dice.bell() * 0.5;
        Some(Use::Dart { heading: straight + off })
    }

    /// A Knight that guards the anchor of the island a bot raids, for its
    /// Sleep Dart (since later on 2026-12-15, mine; `fight::DART_THE_GUARD`):
    /// on a raid for that anchor, standing, ashore there for it or on its
    /// way in near, as a defender of it is darted
    /// ([`Squad::dart_for_anchor`]), the nearest of theirs within
    /// [`fight::GUARD_NEAR`] of it, standing, awake and seen, in the dart's
    /// reach as far as the bot trusts it and about as high as a dart meets;
    /// its number, where it stands, and how ready the bot is, the better it
    /// reads a game the readier.
    fn guard_to_dart(&mut self, bot: &mut Bot, view: &View, nerves: &Nerves) -> Option<(u32, Vec3, f32)> {
        if !fight::DART_THE_GUARD || !crate::bridge_wars::black::knight::GUARDS {
            return None;
        }
        let Goal::Raid(victim) = bot.goal else {
            return None;
        };
        let theirs = usize::from(victim) % ARENA_TEAMS;
        if !view.units.iter().any(|unit| unit.kind == UnitKind::Knight && usize::from(unit.team()) == theirs) {
            return None;
        }
        let anchor = self.dart_for_anchor(bot, view)?;
        let (here, level) = (bot.body.at.xz(), bot.body.at.y);
        view.units
            .iter()
            .filter(|unit| unit.kind == UnitKind::Knight && usize::from(unit.team()) == theirs && !unit.unseen && unit.down().is_none())
            .filter(|unit| unit.at().xz().distance(anchor) < fight::GUARD_NEAR)
            .filter(|unit| (1.0..=DART_RANGE * nerves.range).contains(&unit.at().xz().distance(here)))
            .filter(|unit| (DART_HEIGHT - DART_OVER + 0.15..DART_HEIGHT + DART_UNDER - 0.15).contains(&(unit.at().y - level)))
            .min_by(|a, b| a.at().xz().distance_squared(here).total_cmp(&b.at().xz().distance_squared(here)))
            .map(|unit| (unit.id, unit.at(), fight::GUARD_DART * (0.4 + 0.6 * bot.temper.wits)))
    }

    /// How much the readier a bot that holds an EMP is to raid `victim`,
    /// for [`Squad::think`] (since 2026-12-14, mine): with a sentry of
    /// theirs standing on their island, their anchor's laser, or their
    /// blindness trap there for it to switch off, the more the better it
    /// reads a game; nothing with none of them, or with no EMP.
    pub(super) fn emp_pays(bot: &Bot, view: &View, victim: usize) -> f32 {
        if view.outfits.kit(bot.seat).held(Utility::Emp) == 0 {
            return 0.0;
        }
        let nav = view.nav;
        let theirs = view.outfits.team(victim);
        let sentries = view
            .sentries
            .iter()
            .filter(|sentry| sentry.standing && usize::from(sentry.team()) == victim && nav.grid().region(sentry.at().xz()) == Some(Region::Team(victim as u8)))
            .count();
        let laser = view.anchors[victim] > 0.0 && theirs.laser > 0;
        let things = sentries + usize::from(laser) + usize::from(theirs.traps > 0);
        // (0.07 and 0.3 + 0.7 of its wits until 2026-12-14, when it came to
        // press its EMP coming up to the island it raids: four games in
        // five that came by one on the town's map pressed none.)
        summons::EMP_PAYS * things.min(3) as f32 * (0.4 + 0.6 * bot.temper.wits)
    }

    /// Whether the bot presses its EMP now (Hajun: "every enemy sentry,
    /// anchor lasers, traps, blindtraps that ever get inside the emp
    /// radius are disabled until the 8 second timer is up + 5 more
    /// second"): with another team's sentry or their anchor's laser within
    /// as much of the ring as it counts on, or on the island of a team
    /// that has the blindness trap, the readier the more there is and the
    /// better it reads a game; so at its own base against theirs, a sentry
    /// of theirs being one wherever it stands. With nothing for the ring
    /// to switch off, only as a slip, in a fight or on a raid ("and
    /// sometimes does, a bot being a bot").
    ///
    /// **And since 2026-12-14 as Hajun says** ("use it before raiding
    /// someones base to disable their sentries/anchor lasers, or where
    /// there is a lot of sentries anywhere on the map like more than 2, and
    /// u are unavailable to break them directly cuz of another person in
    /// the area"): readiest coming up to the island it raids, where it is
    /// going there guarded by their laser or a sentry, from so far off
    /// that its ring reaches them a moment later; then among as many
    /// sentries of other teams' as it counts a lot (about three) with
    /// someone of theirs about; and by a sentry or two with nobody about,
    /// which it could break by hand, less readily than before.
    fn emp(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<Use> {
        let nav = view.nav;
        let here = bot.body.at.xz();
        let team = arena_team(bot.seat);
        let ring = EMP_RADIUS * nerves.ring;
        let layout = nav.layout();
        let numbers = self.summons_numbers(bot);
        // (Since 2026-12-14, mine.) Its own ring still going, what it
        // reaches is off already: not pressed again. And what a ring of its
        // teammate's reaches, likewise, is not counted.
        if view.pulses.iter().any(|pulse| usize::from(pulse.seat) == bot.seat && pulse.left > numbers.emp_again) {
            return None;
        }
        // (Nor in the five seconds after its ring is gone, while what it
        // reached is off still, `EMP_AFTER`, a little less as it goes.)
        if bot.black.summons.last[summons::EMP].is_some_and(|(_, when)| view.elapsed - when < crate::bridge_wars::black::emp::EMP_SECS + crate::bridge_wars::black::emp::EMP_AFTER - numbers.emp_again) {
            return None;
        }
        let covered = |at: Vec2, width: f32| {
            view.pulses.iter().any(|pulse| {
                usize::from(pulse.seat) != bot.seat
                    && arena_team(usize::from(pulse.seat)) == team
                    && view.seats.get(usize::from(pulse.seat)).is_some_and(|seen| seen.at.xz().distance(at) < EMP_RADIUS + width - 1.0)
            })
        };
        // (Tried twice on 2026-12-14 and taken out: on a raid, whatever
        // stood up to 10 m past the ring counted too, the ring going with
        // whoever pressed it; and then only their laser and the sentries
        // by the anchor it went at, up to 8 m past. Either way four rings
        // of five or six in 100 games on the town's map switched nothing
        // off, one of four or five without it, and it was pressed in no
        // more games. One that holds an EMP is the readier to raid a team
        // with something for it instead: `Squad::emp_pays`.)
        let sentries = view
            .sentries
            .iter()
            .filter(|sentry| sentry.standing && sentry.team() != team && sentry.at().xz().distance(here) < ring && !covered(sentry.at().xz(), 0.0))
            .count();
        let theirs = (0..ARENA_TEAMS).filter(|other| *other != usize::from(team));
        let lasers = theirs
            .clone()
            .filter(|&other| view.anchors[other] > 0.0 && view.outfits.team(other).laser > 0 && layout.anchors[other].distance(here) < ring && !covered(layout.anchors[other], 0.0))
            .count();
        let blinds = theirs
            .filter(|&other| view.outfits.team(other).traps > 0 && nav.grid().region(here) == Some(Region::Team(other as u8)) && !covered(layout.islands[other], layout.island_radius))
            .count();
        // (And the traps of other teams it knows of: those it saw come
        // down, `Squad::see_snares`, which is none while they see none.)
        let traps = view
            .snares
            .iter()
            .filter(|snare| snare.team() != team && snare.at().xz().distance(here) < ring && bot.snares_seen.iter().any(|known| known.id == snare.id))
            .count();
        let off = sentries + lasers + blinds + traps;
        let busy = bot.foe.is_some() || matches!(bot.goal, Goal::Raid(_) | Goal::Defend);
        // (His two of 2026-12-14, `black/summons.rs`.) Coming up to the
        // island it raids: where it is going there (their anchor, or their
        // pad for what lies on it), with their laser at it or a sentry of
        // theirs within the ring's reach of it, no further off than the
        // ring and so much more as this bot leaves itself, so that the
        // ring, going with it, reaches them a moment later.
        let wits = bot.temper.wits;
        let raid = match bot.goal {
            Goal::Raid(victim) if summons::EMP_BEFORE_A_RAID => {
                let victim = usize::from(victim) % ARENA_TEAMS;
                let to = if bot.aim == Aim::Loot && bot.raiding_since.is_some() { layout.pads[victim] } else { layout.anchors[victim] };
                let laser = view.anchors[victim] > 0.0 && view.outfits.team(victim).laser > 0 && to.distance(layout.anchors[victim]) < 1.0 && !covered(layout.anchors[victim], 0.0);
                let guarded = view
                    .sentries
                    .iter()
                    .any(|sentry| sentry.standing && usize::from(sentry.team()) == victim && sentry.at().xz().distance(to) < 0.85 * EMP_RADIUS && !covered(sentry.at().xz(), 0.0));
                // (And their blindness trap, which goes off as it sets foot
                // on their island: pressed as far short of their island as
                // short of what it goes for there. Mine, of his "to disable
                // their sentries/anchor lasers": the ring's own rule has
                // it switch the trap off too.)
                let island = layout.islands[victim];
                let blind = view.outfits.team(victim).traps > 0
                    && nav.grid().region(here) != Some(Region::Team(victim as u8))
                    && here.distance(island) < ring + layout.island_radius + numbers.emp_lead * 0.6
                    && !covered(island, layout.island_radius);
                ((laser || guarded) && here.distance(to) < ring + numbers.emp_lead) || blind
            }
            _ => false,
        };
        // Among a lot of sentries of other teams', with someone of theirs
        // about so that it cannot break them one by one; and by a sentry or
        // two it could break by hand with nobody about, less readily.
        let about = |at: Vec2| facts.foes.iter().any(|(_, foe)| foe.xz().distance(at) < summons::EMP_AREA);
        let guarding = view
            .sentries
            .iter()
            .filter(|sentry| sentry.standing && sentry.team() != team && sentry.at().xz().distance(here) < ring)
            .any(|sentry| about(sentry.at().xz()));
        // (A lot of sentries about it: those its ring would reach a few
        // steps on too, the ring going with it.)
        let crowded = view
            .sentries
            .iter()
            .filter(|sentry| sentry.standing && sentry.team() != team && sentry.at().xz().distance(here) < ring + 4.0 && !covered(sentry.at().xz(), 0.0))
            .count();
        let many = summons::EMP_AMONG_SENTRIES && sentries > 0 && crowded as f32 >= numbers.emp_many && (about(here) || guarding);
        let a_few = summons::EMP_AMONG_SENTRIES && lasers + blinds + traps == 0 && !matches!(bot.goal, Goal::Raid(_));
        let by_hand = summons::EMP_AMONG_SENTRIES && lasers + blinds + traps == 0 && sentries <= 2 && !about(here) && !guarding;
        let (case, keen) = if raid {
            (0, summons::EMP_KEEN[0] * (0.5 + 0.5 * wits))
        } else if many {
            (1, summons::EMP_KEEN[1] * (0.5 + 0.5 * wits))
        } else if off > 0 {
            let fewer = if by_hand {
                summons::EMP_BY_HAND
            } else if a_few {
                summons::EMP_A_FEW
            } else {
                1.0
            };
            (2, 1.1 * (0.35 + 0.65 * wits) * off.min(3) as f32 * fewer)
        } else if busy {
            // (0.08 until 2026-12-14: a third of the rings in 100 games
            // switched nothing off.)
            (3, 0.025 * slip(bot.competence))
        } else {
            (3, 0.0)
        };
        if self.black_dice.roll() >= dt * keen {
            return None;
        }
        self.noted(bot, summons::EMP, case, view.elapsed);
        Some(Use::Emp)
    }

    /// Whether the bot throws its Graveyard now, and where (Hajun: "it
    /// creates a zombie graveyard ... spawns 4 zombies on your team for
    /// every 0.5 second"): beside the anchor it has come for, on its own
    /// side of it; beside its own anchor with another team at it, toward
    /// them; between itself and whoever is after it as it gets away; and,
    /// less readily, at whoever it fights wherever that is.
    ///
    /// **Since 2026-12-14 as Hajun says** ("use it both defensively and
    /// offensively, defensively when someone raiding ur base or they
    /// chasing u when ur low hp, or offensively when u raid a base u can
    /// summon it at the center of their island, or even offensively just
    /// anywhere in the map when ur fighting and ur mid to high hp"): at
    /// whoever raids its base, them and not beside its anchor, the
    /// readiest; on a raid, at whoever of theirs is by what it has come
    /// for, or at that; between itself and whoever is after it, hurt; and
    /// in a fight anywhere only with as much of its health as it counts
    /// "mid" (thrown a life, about half), at whoever it fights.
    /// **Never** but where its ring, as the Graveyard's own rule lays it
    /// (`bridge_wars::black::graveyard::ring_at`), has ground in it for a
    /// zombie to rise on (one with none is refused) and is staying. With
    /// nobody of another team in sight of where the zombies would rise,
    /// only as a slip.
    fn graveyard(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<Use> {
        let nav = view.nav;
        let here = bot.body.at.xz();
        let level = bot.body.at.y;
        let team = usize::from(arena_team(bot.seat)) % ARENA_TEAMS;
        let layout = nav.layout();
        let feet = bot.body.at;
        let fits = |at: Vec2| {
            let off = at - here;
            (DYNAMITE_NEAREST + 0.2..=DYNAMITE_FURTHEST - 0.2).contains(&off.length())
                && nav.stays_at(at)
                && nav.ground(at).is_none_or(|ground| (ground - level).abs() < 1.5)
                && has_ground(nav, ring_at(nav, feet, heading(off), off.length()))
        };
        let mine = layout.anchors[team];
        let at_mine: Vec<Vec2> = facts.foes.iter().map(|(_, at)| at.xz()).filter(|at| at.distance(mine) < 12.0).collect();
        let chaser = facts
            .foes
            .iter()
            .map(|(_, at)| at.xz())
            .filter(|at| at.distance(here) < 9.0)
            .min_by(|a, b| a.distance_squared(here).total_cmp(&b.distance_squared(here)));
        let fleeing = matches!(bot.goal, Goal::Retreat) || view.seats[bot.seat].health < nerves.shy;
        // Whoever is coming over a bridge to its island, with it at home:
        // where their bridge comes ashore.
        let at_home = nav.grid().region(here) == Some(Region::Team(team as u8)) && !nav.on_plank(here);
        let ashore = facts
            .foes
            .iter()
            .map(|(_, at)| at.xz())
            .filter(|at| at_home && out_over_the_void(nav, *at) && at.distance(here) < 14.0)
            .find_map(|from| {
                let way = (here - from).normalize_or_zero();
                (1..12).map(|step| from + way * step as f32).find(|at| nav.grid().height(*at).is_some() && nav.walkable_at(*at))
            });
        // (Since 2026-12-14, his: `black/summons.rs`.) Whoever raids its
        // base, on the land of its island or at its standing anchor, the
        // one nearest the anchor: at them, the Graveyard's ring on them or
        // just past them, wherever the bot is that its throw reaches.
        let hp = view.seats[bot.seat].health;
        let numbers = self.summons_numbers(bot);
        let wits = bot.temper.wits;
        let on_its_land = |at: Vec2| nav.grid().region(at) == Some(Region::Team(team as u8)) && !nav.on_plank(at);
        let raider = facts
            .foes
            .iter()
            .map(|(_, at)| at.xz())
            .filter(|at| on_its_land(*at) || (view.anchors[team] > 0.0 && at.distance(mine) < 12.0))
            .min_by(|a, b| a.distance_squared(mine).total_cmp(&b.distance_squared(mine)))
            .and_then(|foe| summons::graveyard_at(here, foe))
            .filter(|at| summons::GRAVEYARD_AT_RAIDERS && fits(*at));
        // On a raid, on their island: at whoever of theirs is by what it
        // has come for, or at that (their anchor, their pad, or, there for
        // the people, the middle of their island: "u can summon it at the
        // center of their island").
        let raiding = match bot.goal {
            // (Ashore, or, since later on 2026-12-14, mine, coming up to
            // their island, where the defenders meet a raider on Mars's
            // landings.)
            Goal::Raid(victim) if bot.raiding_since.is_some() || here.distance(layout.islands[usize::from(victim) % ARENA_TEAMS]) < layout.island_radius + 8.0 => {
                let victim = usize::from(victim) % ARENA_TEAMS;
                let spot = match bot.aim {
                    Aim::Anchor | Aim::Cover if view.anchors[victim] > 0.0 => Some(layout.anchors[victim]),
                    Aim::Loot => Some(layout.pads[victim]),
                    Aim::Players => Some(layout.islands[victim]),
                    _ => None,
                };
                spot.and_then(|spot| {
                    let defender = facts
                        .foes
                        .iter()
                        .filter(|(seat, at)| usize::from(arena_team(*seat)) % ARENA_TEAMS == victim && (at.xz().distance(spot) < 12.0 || at.xz().distance(here) < 9.0))
                        .map(|(_, at)| at.xz())
                        .min_by(|a, b| a.distance_squared(here).total_cmp(&b.distance_squared(here)));
                    summons::graveyard_at(here, defender.unwrap_or(spot))
                })
            }
            _ => None,
        };
        // (Getting away hurt from whoever is after it, between them first,
        // on its own island too: mine.)
        // (And, since 2026-12-14, hurt under its "mid" with someone on it:
        // "they chasing u when ur low hp". Mine, that someone on it within
        // 9 m is chasing it, whether or not it has turned to run yet.)
        let getaway = chaser.filter(|_| fleeing || (summons::GRAVEYARD_WHOLE_IN_A_FIGHT && hp < numbers.mid));
        let found = if let Some(at) = raider.filter(|_| getaway.is_none()) {
            Some((at, summons::GRAVEYARD_KEEN[0] * (0.6 + 0.4 * wits), 0))
        } else if let Some(at) = raiding {
            Some((at, summons::GRAVEYARD_KEEN[1] * (0.5 + 0.5 * bot.temper.zeal), 2))
        } else if view.anchors[team] > 0.0 && !at_mine.is_empty() {
            let toward = at_mine.iter().copied().sum::<Vec2>() / at_mine.len() as f32;
            Some((mine + (toward - mine).normalize_or(Vec2::X) * 2.6, 1.0 * (0.5 + 0.5 * bot.temper.wits), 0))
        } else if let Some(end) = ashore {
            Some((end, 0.7 * (0.4 + 0.6 * bot.temper.wits), 0))
        } else if let Some(chaser) = getaway {
            let off = chaser - here;
            Some((here + off.normalize_or(Vec2::X) * (off.length() * 0.5).max(DYNAMITE_NEAREST + 0.3), 1.2, 1))
        } else if let Some(foe) = bot
            .foe
            .and_then(|foe| view.seats.get(foe))
            .map(|seen| seen.at.xz())
            .filter(|at| at.distance(here) < 9.0)
            .filter(|_| !summons::GRAVEYARD_WHOLE_IN_A_FIGHT || hp >= numbers.mid)
        {
            // (In a fight wherever it is, since 2026-12-14: at whoever it
            // fights, the readier the more it is one for a fight; and, as
            // Hajun has it, only with half its health or so, "when ur
            // fighting and ur mid to high hp".)
            if summons::GRAVEYARD_WHOLE_IN_A_FIGHT {
                summons::graveyard_at(here, foe).map(|at| (at, summons::GRAVEYARD_KEEN[2] * (0.4 + 0.6 * bot.temper.pvp), 3))
            } else {
                let off = foe - here;
                Some((here + off.normalize_or(Vec2::X) * (off.length() * 0.6).max(DYNAMITE_NEAREST + 0.3), 0.3 * (0.3 + 0.7 * bot.temper.pvp), 3))
            }
        } else {
            None
        };
        let (at, keen, case) = found?;
        if !fits(at) {
            return None;
        }
        let watched = facts.about(at, GHOUL_SIGHT) > 0;
        let keen = keen * if watched { 1.0 } else { 0.3 * slip(bot.competence) };
        // (At what it raids for, the readier for the EMP's combo under way:
        // since 2026-12-16, `combos::EMP_THEN_GRAVEYARD`.)
        let keen = if case == 2 { keen * self.graveyard_boost(bot, view.elapsed) } else { keen };
        // (And the less ready for the EMP it holds, but at home: since
        // later on 2026-12-16, `combos::SECONDS_WAIT`.)
        let keen = keen * self.waits_for(bot, view, Utility::Graveyard, case < 2);
        if self.black_dice.roll() >= dt * keen {
            return None;
        }
        self.noted(bot, summons::GRAVEYARD, if watched { case } else { 4 }, view.elapsed);
        self.combo_used(bot, Utility::Graveyard, None, view.elapsed);
        let off = at - here;
        Some(Use::Graveyard {
            heading: heading(off),
            far: off.length(),
        })
    }

    /// Whether the bot calls its Knight now (Hajun: "it will spawn a
    /// replica of your character but an ai that will follow u around and
    /// fight for you for 60s"): on a raid, as it comes up to their island,
    /// from so far off as it likes; at home with more of the other teams
    /// about than of its own; out hunting or seeing someone off, with them
    /// near; hurt in a fight; and, less readily, in any fight. With nobody anywhere about and nowhere
    /// to go, a minute of it thrown away, only as a slip. **Never** while
    /// it has one, nor with no ground under it (each is refused).
    ///
    /// **Since 2026-12-14 as Hajun says** ("use it both defensively and
    /// offensively, usually before u fight or during the fight, not before
    /// u go to a sapphire island to just collect resource, use both in
    /// raids or just normal pvp, or even defensively when someone raid
    /// u"): readier in a fight and going to one, and at home with someone
    /// of another team's on its island; on a raid only with someone of
    /// another team's within 40 m; **never** on its way to a pad, a shop or
    /// a bridge to lay with nobody to fight (the careful one's Knight far
    /// from home is gone). And once called, it goes looking for the fight
    /// while its Knight lives ([`Squad::summons_offers`]).
    ///
    /// **Not played since later on 2026-12-15**, when a Knight came to guard
    /// its owner's anchor (`bridge_wars::black::knight::GUARDS`): it is
    /// pressed for what the island wants instead ([`Squad::guard_knight`]),
    /// and this is kept, with its tests, behind that switch.
    fn knight(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<Use> {
        let now = view.elapsed;
        let nav = view.nav;
        if view.outfits.kit(bot.seat).knighted(now) {
            return None;
        }
        let here = bot.body.at.xz();
        // (Over the void it is refused: a Knight comes on ground.)
        if nav.ground(here).is_none() {
            return None;
        }
        let team = arena_team(bot.seat);
        let layout = nav.layout();
        let at_home = nav.grid().region(here) == Some(Region::Team(team));
        // (Since 2026-12-14, mine: of the other teams, only whoever its
        // Knight can get at, over ground and bridges, as a Knight goes for
        // nobody else (`bridge_wars::black::walkers`), and no more than a
        // Knight sees up or down. Someone across a hole, or on a roof, is no
        // fight for a Knight, which lands no blow.)
        let level = bot.body.at.y;
        let gettable: Vec<Vec2> = facts
            .foes
            .iter()
            .filter(|(_, at)| !summons::KNIGHT_NOT_WASTED || at.xz().distance(here) > 40.0 || (nav.connected(here, at.xz()) && (at.y - level).abs() < 2.5))
            .map(|(_, at)| at.xz())
            .collect();
        let nearest = gettable.iter().map(|at| at.distance(here)).fold(f32::INFINITY, f32::min);
        let near = gettable.iter().filter(|at| at.distance(here) < 14.0).count();
        let friends = 1 + usize::from(facts.mate.is_some_and(|(_, mate)| mate.xz().distance(here) < 14.0));
        let mine = usize::from(team) % ARENA_TEAMS;
        let anchor_beset = view.anchors[mine] > 0.0 && facts.about(layout.anchors[mine], 8.0) > 0 && here.distance(layout.anchors[mine]) < 16.0;
        let far_alone = here.distance(layout.islands[mine]) > 60.0 && friends == 1;
        // (Since 2026-12-14, Hajun's: `black/summons.rs`.) Someone of
        // another team's on its island's land, it at home.
        let raided = at_home && gettable.iter().any(|at| nav.grid().region(*at) == Some(Region::Team(team)) && !nav.on_plank(*at) && at.distance(here) < 20.0);
        let mended = summons::KNIGHT_NOT_FOR_RESOURCES;
        let pvp = bot.temper.pvp;
        let (case, keen) = match bot.goal {
            // (On a raid, from 2026-12-14 only with someone of another
            // team's within 40 m: their island empty, it is a minute of
            // a Knight for nothing.)
            Goal::Raid(victim)
                if here.distance(layout.islands[usize::from(victim) % ARENA_TEAMS]) < layout.island_radius + nerves.knight_near
                    && (!mended || nearest < 40.0) =>
            {
                (0, if mended { summons::KNIGHT_KEEN[0] } else { 0.6 } * (0.5 + 0.5 * bot.temper.zeal))
            }
            _ if at_home && near > friends => (2, 1.5),
            _ if anchor_beset => (2, 1.2),
            _ if mended && raided => (2, summons::KNIGHT_KEEN[1]),
            _ if view.seats[bot.seat].health < nerves.shy + 0.1 && nearest < 6.0 => (3, 1.0),
            Goal::Hunt | Goal::Defend | Goal::Guard if nearest < if mended { 20.0 } else { 14.0 } => (1, if mended { summons::KNIGHT_KEEN[2] * (0.4 + 0.6 * pvp) } else { 0.5 * (0.3 + 0.7 * pvp) }),
            // (In a fight wherever it is, since 2026-12-14: out in the
            // middle too, where most of them are.)
            // (Since 2026-12-14, mine: the less ready the nearer it is to
            // getting away, its Knight being little use to one that is gone.)
            _ if bot.foe.is_some() && nearest < 8.0 => (
                1,
                if mended {
                    summons::KNIGHT_KEEN[3] * (0.4 + 0.6 * pvp) * (view.seats[bot.seat].health - nerves.shy).clamp(0.1, 0.4) / 0.4
                } else {
                    0.3 * (0.3 + 0.7 * pvp)
                },
            ),
            // (The careful, out alone a long way from home: until
            // 2026-12-14, when Hajun said "not before u go to a sapphire
            // island to just collect resource". Half the Knights of 100
            // games on the town's map were called so, and eleven of twelve
            // were called with nobody within 40 m.)
            Goal::Fetch(..) | Goal::Scout(_) | Goal::Lay(..) if far_alone && !mended => (4, 0.04 * bot.temper.minds),
            // (A slip, nobody about: not on its way to a pad or a shop.)
            Goal::Idle if facts.nearest > 40.0 => (5, if mended { 0.01 } else { 0.02 } * slip(bot.competence)),
            Goal::Collect if facts.nearest > 40.0 && !mended => (5, 0.02 * slip(bot.competence)),
            _ => (5, 0.0),
        };
        if self.black_dice.roll() >= dt * keen {
            return None;
        }
        self.noted(bot, summons::KNIGHT, case, now);
        Some(Use::Knight)
    }

    /// Whether the bot puts its Giant Potion to its mouth now (Hajun: "it
    /// make u big and strong for 10 seconds, 2x as big ... heal 50 hp"):
    /// going in to fight, with whoever it goes at near enough for the ten
    /// seconds to be spent on them and far enough off for it to be drunk,
    /// each as far as this bot has it, the bolder the readier. With nobody
    /// about, only as a slip.
    fn giant(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> bool {
        if view.outfits.kit(bot.seat).giant(view.elapsed) {
            return false;
        }
        let nav = view.nav;
        let here = bot.body.at.xz();
        let going_in = !matches!(bot.goal, Goal::Retreat)
            && (bot.foe.is_some()
                || matches!(bot.goal, Goal::Defend | Goal::Hunt | Goal::Guard)
                || (matches!(bot.goal, Goal::Raid(_)) && bot.raiding_since.is_some()));
        // (Its blows knock twice as far: the readier where whoever it goes
        // at stands by an edge or out on a bridge.)
        let edge = facts
            .foes
            .iter()
            .filter(|(_, at)| at.xz().distance(here) < nerves.giant_near)
            .any(|(_, at)| out_over_the_void(nav, at.xz()) || flung(nav, here, at.xz()) > 0.3);
        let hurt = view.seats[bot.seat].health < nerves.shy + 0.15;
        // Hajun's three first (since 2026-12-14, `Squad::giant_case`): at
        // home against an invader, holding the middle's amethyst, and on
        // its way into a raid.
        // (Whoever of another team is nearest that it could get at on foot,
        // since 2026-12-14: `fight::GIANT_FOR_WHOM_IT_CAN_REACH`.)
        let nearest = self.nearest_at_hand(bot, view, facts);
        let (keen, why) = if let Some(case) = self.giant_case(bot, view, facts, nerves) {
            case
        } else if going_in && facts.nearest > nerves.sip && nearest < nerves.giant_near {
            // (1.5 until 2026-12-14: half of the potions come by in 100
            // games were never drunk.)
            // (Seeing someone off its island, as readily as it drinks
            // against an invader: `fight::INVADED`.)
            let (keen, why) = match bot.goal {
                Goal::Defend | Goal::Guard => (fight::INVADED, fight::Why::Invaded),
                _ => (fight::GIANT_IN_A_FIGHT, fight::Why::Fight),
            };
            (keen * (0.4 + 0.6 * daring(bot.temper.bold)) * if edge { 1.5 } else { 1.0 }, why)
        } else if going_in && hurt && facts.nearest > nerves.sip && nearest < 14.0 {
            // (Hurt in a fight it means to stay in: the fifty more.)
            (1.2, fight::Why::Hurt)
        } else if facts.nearest > 40.0 {
            // (A fiftieth as often since 2026-12-14, mine: a slip so often
            // a second, over minutes of nobody about, was a fifth of all
            // the potions drunk, and spent on nobody.)
            (0.02 * slip(bot.competence) * if fight::GIANT_SELDOM_ALONE { 0.02 } else { 1.0 }, fight::Why::Alone)
        } else {
            (0.0, fight::Why::Alone)
        };
        // (For the slam it holds, at least as readily, and drunk for it:
        // since 2026-12-16, `combos::GIANT_FOR_THE_SLAM`. Nobody within the
        // slam's nearest and a little more, to drink first.)
        let for_the_slam = if facts.nearest > SLAM_NEAREST + 1.5 { self.giant_for_the_slam(bot, view, facts) } else { 0.0 };
        let (keen, why) = if for_the_slam > 0.0 { (keen.max(for_the_slam), fight::Why::ForTheSlam) } else { (keen, why) };
        let drinks = self.black_dice.roll() < dt * keen;
        if drinks {
            self.fight_used(bot, why, view.elapsed, bot.foe, None);
        }
        drinks
    }

    /// Whom or what an RC car at `from` would best be driven at, if
    /// anything, and how good a mark that is: someone out on a bridge over
    /// the void, the planks going with them; two and more together;
    /// another team's sentry; another team's anchor that stands, the more
    /// so one the blast would break (Hajun: "55 off an anchor"); someone
    /// alone. **Never** with one of its own team in the blast (itself
    /// too), and only where there is a way for the car that is no longer
    /// than it trusts the car's seconds for.
    fn car_mark(&mut self, bot: &Bot, view: &View, facts: &Facts, nerves: &Nerves, from: Vec2) -> Option<(Mark, Vec2, f32)> {
        let nav = view.nav;
        let team = arena_team(bot.seat);
        let here = bot.body.at.xz();
        let own = |at: Vec2| at.distance(here) < RC_RADIUS + 1.0 || facts.mate.is_some_and(|(_, mate)| mate.xz().distance(at) < RC_RADIUS + 1.0);
        let mut marks: Vec<(Mark, Vec2, f32)> = Vec::new();
        for &(foe, at) in &facts.foes {
            let there = at.xz();
            if own(there) {
                continue;
            }
            let worth = if out_over_the_void(nav, there) {
                1.3
            } else if facts.about(there, RC_RADIUS * 1.3) >= 2 {
                1.2
            } else {
                0.25 + 0.5 * bot.temper.pvp
            };
            marks.push((Mark::Seat(foe), there, worth));
        }
        for sentry in view.sentries.iter().filter(|sentry| sentry.standing && sentry.team() != team) {
            let there = sentry.at().xz();
            if there.distance(here) < LOOKS && !own(there) {
                marks.push((Mark::Sentry(sentry.id), there, 0.3 + 0.5 * bot.temper.wits));
            }
        }
        let most = RC_SPEED * RC_SECS * nerves.rc_far;
        for (other, &anchor) in nav.layout().anchors.iter().enumerate() {
            let stands = view.anchors.get(other).copied().unwrap_or(0.0);
            if other == usize::from(team) % ARENA_TEAMS || stands <= 0.0 || anchor.distance(from) > most || own(anchor) {
                continue;
            }
            // One the blast would break, before anything; one its raid
            // is for, or that is hurt already, readily; one whole and far
            // from anything it is about, which mends in fifteen seconds,
            // seldom.
            let breaks = stands <= crate::bridge_wars::black::rc::RC_DAMAGE;
            let raided = bot.goal == Goal::Raid(other as u8);
            let worth = if breaks {
                1.25
            } else if raided || stands < crate::bridge_wars::ANCHOR_HEALTH {
                0.35 + 0.45 * bot.temper.wits
            } else {
                0.04 + 0.1 * bot.temper.wits
            };
            marks.push((Mark::Anchor(other as u8), anchor, worth));
        }
        marks.sort_by(|a, b| b.2.total_cmp(&a.2));
        marks.into_iter().take(3).find(|&(_, there, _)| {
            let to = nav.nearest_walkable_within(there, 2.0).unwrap_or(there);
            nav.path(from, to).is_some_and(|path| {
                let mut at = from;
                let mut long = 0.0;
                for next in path {
                    long += at.distance(next);
                    at = next;
                }
                long <= most
            })
        })
    }

    /// Whether the bot sends its RC car off now (Hajun: "it lets u control
    /// a remote control (rc) car ... if u press it again it'll explode"):
    /// standing on land with nobody of another team within as far as it
    /// feels safe, ground in front of it for the car, and something worth
    /// driving it at that the car has a way to ([`Squad::car_mark`]),
    /// looked for now and then, not every frame. From then on it drives it
    /// ([`Squad::drive`]).
    fn rc(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, dt: f32) -> Option<Use> {
        // (From somewhere safe, as Hajun asked on 2026-12-14: `black/car.rs`.)
        if car::FROM_SAFETY {
            return self.send_car(bot, view, facts, nerves, dt);
        }
        let nav = view.nav;
        let now = view.elapsed;
        let here = bot.body.at.xz();
        let front = here + ahead(bot.body.yaw) * RC_AHEAD;
        let settled = nav.grid().height(here).is_some()
            && !nav.on_plank(here)
            && nav.stays_at(front)
            && bot.laying.is_none()
            && !matches!(bot.goal, Goal::Retreat | Goal::Lay(..))
            && facts.nearest > nerves.rc_safe;
        if !settled {
            return None;
        }
        if self.black_dice.roll() >= dt * 0.5 {
            return None;
        }
        let Some((mark, _, worth)) = self.car_mark(bot, view, facts, nerves, front) else {
            // Nothing to drive it at: it looks again in a while.
            bot.black.again[place(Utility::RcBomb)] = now + self.black_dice.around(2.0, 6.0);
            return None;
        };
        if self.black_dice.roll() >= worth {
            return None;
        }
        self.black_tally.car.sent[car::sent_from(nav, arena_team(bot.seat), here, &facts.foes)] += 1;
        self.black_tally.car.set_out[car::mark_kind(view, Some(mark))] += 1;
        bot.black.wheel = Some(Wheel::new(now, Some(mark)));
        Some(Use::Rc)
    }

    /// The bot's RC car, while it has one out (found among the units: a
    /// car that is its own): it stands where it is and drives, the car's
    /// way found again a few times a second toward whom or what it is
    /// driven at, wherever they have got to, and says where the car goes
    /// this frame and whether it blows up ([`Order::drive`]). It blows it
    /// up as near what it drives at as this bot waits for, or with the car
    /// all but broken and someone in the blast; **never with one of its
    /// own team in the blast**. Hit with the stick in its hand, it blows
    /// the car up where it is or lets it go, as it is thrown the first
    /// time, the better players oftener the first; and it has let go from
    /// then on (with `car::DRIVES_TO_THE_MIDDLE` off; on, `drive_car`, which
    /// since 2026-12-16 drives it on rather than let go). Nothing, and the
    /// way it walks left to the rest, with no car out or the stick let go.
    fn drive(&mut self, bot: &mut Bot, view: &View, dt: f32, order: &mut Order) -> Option<Vec2> {
        // (Toward the middle, at anyone it sees, as Hajun asked on
        // 2026-12-14: `black/car.rs`.)
        if car::DRIVES_TO_THE_MIDDLE {
            return self.drive_car(bot, view, dt, order);
        }
        let (now, seat, nav) = (view.elapsed, bot.seat, view.nav);
        let Some(car) = view.units.iter().find(|unit| unit.kind == UnitKind::Car && usize::from(unit.owner) == seat) else {
            // (A car asked for comes a frame later, or not at all.)
            if bot.black.wheel.as_ref().is_some_and(|wheel| now - wheel.since > 0.5) {
                bot.black.wheel = None;
            }
            return None;
        };
        let nerves = self.nerves(bot);
        let facts = Facts::of(bot, view);
        let here = bot.body.at.xz();
        let at = car.at().xz();
        let mut wheel = bot.black.wheel.take().unwrap_or(Wheel::new(now, None));
        let own = at.distance(here) < RC_RADIUS + 0.4 || facts.mate.is_some_and(|(_, mate)| mate.xz().distance(at) < RC_RADIUS + 0.4);
        // Hit, or someone right on it (it cannot fight with the stick in
        // its hand): the car blown up where it is, or stood there and let
        // go, which the host keeps to until the car's own clock ends it.
        if wheel.hit.is_none() && (bot.hurt_at > wheel.since || facts.nearest < nerves.sip * 0.7) {
            wheel.hit = Some(self.black_dice.roll() < 0.3 + 0.45 * bot.temper.wits);
            order.rc = Some(Drive {
                blow: wheel.hit == Some(true) && !own,
                ..Drive::default()
            });
            if wheel.hit == Some(true) && !own {
                self.black_tally.car.blew_at[car::mark_kind(view, wheel.mark)] += 1;
            }
        }
        if wheel.hit.is_some() {
            bot.black.wheel = Some(wheel);
            return None;
        }
        // Where what it drives at is now; with that gone, something else.
        let spot = |mark: Mark| match mark {
            Mark::Seat(who) => view.seats.get(who).filter(|seen| seen.alive && seen.in_play && !seen.unseen).map(|seen| seen.at.xz()),
            Mark::Sentry(id) => view.sentries.iter().find(|sentry| sentry.id == id && sentry.standing).map(|sentry| sentry.at().xz()),
            Mark::Anchor(team) => {
                let team = usize::from(team) % ARENA_TEAMS;
                (view.anchors[team] > 0.0).then(|| nav.layout().anchors[team])
            }
        };
        let mut there = wheel.mark.and_then(spot);
        if there.is_none() && now - wheel.looked_at >= 0.5 {
            wheel.looked_at = now;
            wheel.path.clear();
            let was = wheel.mark;
            wheel.mark = self.car_mark(bot, view, &facts, &nerves, at).map(|(mark, _, _)| mark);
            self.black_tally.car.changed += u32::from(was.is_some() && wheel.mark.is_some() && was != wheel.mark);
            there = wheel.mark.and_then(spot);
        }
        let Some(there) = there else {
            order.rc = Some(Drive::default());
            bot.black.wheel = Some(wheel);
            return Some(Vec2::ZERO);
        };
        if now - wheel.looked_at >= 0.3 || wheel.path.is_empty() {
            wheel.looked_at = now;
            let to = nav.nearest_walkable_within(there, 2.0).unwrap_or(there);
            wheel.path = nav.path(nav.nearest_walkable_within(at, 1.5).unwrap_or(at), to).unwrap_or_default();
        }
        while wheel.path.first().is_some_and(|next| next.distance(at) < 0.8) {
            wheel.path.remove(0);
        }
        let to = wheel.path.first().copied().unwrap_or(there);
        let away = at.distance(there);
        let caught = facts.about(at, RC_RADIUS * 0.9) > 0;
        let failing = car.health < car.full * 0.5 && car.last_hit.is_some();
        // Near enough: what it waits for of the blast's reach; an anchor,
        // which the car cannot drive into, from as far past its side.
        let near = match wheel.mark {
            Some(Mark::Anchor(_)) => {
                let foot = nav.ground(there).unwrap_or(car.at().y);
                reaches_anchor(car.at(), there, foot) && away < ANCHOR_RADIUS + RC_RADIUS * (0.5 + 0.4 * nerves.rc_within)
            }
            _ => away < RC_RADIUS * nerves.rc_within + RC_SPEED * dt,
        };
        // Getting no nearer for a second or two (a wall, a hole, no way):
        // blown up there with someone in its blast, else sent at something
        // else. And with its clock all but run out and someone in its
        // blast, now, rather than a moment later with them gone: the car
        // blows up at its 20 s whatever its driver does.
        if away < wheel.stuck.1 - 0.5 {
            wheel.stuck = (now, away);
        }
        let stuck = now - wheel.stuck.0 > 1.0 + nerves.rc_far * 2.0;
        if stuck && !near && !caught {
            wheel.mark = None;
            wheel.path.clear();
            wheel.stuck = (now, f32::INFINITY);
        }
        let ending = now - wheel.since > RC_SECS - 0.3 - nerves.rc_within;
        let blow = !own && (near || ((failing || stuck || ending) && caught));
        if blow {
            self.black_tally.car.blew_at[car::mark_kind(view, wheel.mark)] += 1;
        }
        order.rc = Some(Drive {
            to: Some(to),
            blow,
            ..Drive::default()
        });
        self.black_tally.driven += 1;
        let off = at - here;
        if off.length() > 0.5 {
            bot.face = Some(heading(off));
        }
        bot.black.wheel = Some(wheel);
        Some(Vec2::ZERO)
    }

    // --------------------------------------------------------- answering

    /// What the bot makes of other people's use of the nine, a mind made
    /// up once about each and kept to:
    ///
    /// * **someone asleep** (a Sleep Dart's, a blow being what wakes
    ///   them): left to sleep, mostly, by one with something to do that
    ///   they were in the way of (an anchor, a pad, getting away), and
    ///   about as often as not by one with nothing else to do; hit, by
    ///   one whose blow would finish them, and since 2026-12-15 by one
    ///   that has just darted them where a punch throws them off the
    ///   land, the blow that wakes them knocking them as anyone
    ///   ([`fight::DART_FOLLOW_UP`]). Whoever it leaves is nobody to
    ///   fight until they wake ([`Squad::foe`]).
    /// * **whoever carries an EMP's ring onto its island**: gone for
    ///   before anyone else, by one that is for it, a fighter and one that
    ///   reads a game the likelier, until the ring is over
    ///   ([`presser`]).
    ///
    /// (Whoever lies flat for a Ground Slam is as anyone a bus has run
    /// over, and is stayed over or left as they are, by how long they lie
    /// yet: [`Squad::mind_downed`].)
    pub(super) fn mind_others(&mut self, bot: &mut Bot, view: &View) {
        let now = view.elapsed;
        // A defender it put to sleep on its way in: their anchor, ashore
        // (since 2026-12-14, `fight::DART_THEN_THE_ANCHOR`).
        self.mind_darted(bot, view);
        let seat = bot.seat;
        let team = arena_team(seat);
        let here = bot.body.at.xz();
        if !bot.black.sleepers.is_empty() {
            bot.black.sleepers.retain(|&(_, _, until)| now < until);
        }
        for (other, seen) in view.seats.iter().enumerate().take(ARENA_SEATS) {
            let asleep = seen.asleep && seen.alive && seen.in_play && arena_team(other) != team;
            if !asleep || seen.at.xz().distance(here) > 16.0 || bot.black.sleepers.iter().any(|&(minded, _, _)| minded == other) {
                continue;
            }
            let nerves = self.nerves(bot);
            let busy = matches!(bot.goal, Goal::Fetch(..) | Goal::Retreat | Goal::Lay(..) | Goal::Shop(_))
                || (matches!(bot.goal, Goal::Raid(_)) && matches!(bot.aim, Aim::Anchor | Aim::Loot | Aim::Cover));
            // One it has just put to sleep itself where a punch throws them
            // off the land it follows up on with a punch toward the void,
            // busy or not, mostly (since 2026-12-15, a sleeper knocked by
            // the blow that wakes them: `fight::DART_FOLLOW_UP`).
            let follows = self.follows_up(bot, view, other);
            let sense = if follows {
                fight::FOLLOW_UP_SPARES
            } else if seen.health < nerves.finish {
                0.08
            } else if busy {
                0.92
            } else {
                0.5
            };
            // (A poor player's mind is nearer a coin's.)
            let odds = sense + (0.5 - sense) * 1.5 * slip(bot.competence);
            let spares = self.black_dice.roll() < odds;
            bot.black.sleepers.push((other, spares, now + seen.up_in.max(0.5) + 0.3));
            // (Getting away, it fights only whoever is on top of it, as
            // ever: `Squad::foe`.)
            if follows && !spares && bot.goal != Goal::Retreat && bot.prey.is_none() {
                self.follow_up(bot, other, now);
            }
        }
        if bot.black.hunts.is_some_and(|(_, _, until)| now >= until) {
            bot.black.hunts = None;
        }
        if bot.black.hunts.is_none() && !view.pulses.is_empty() {
            let nav = view.nav;
            let anchor = nav.layout().anchors[usize::from(team) % ARENA_TEAMS];
            let home = Some(Region::Team(team));
            let on_its_island = |at: Vec2| nav.grid().region(at) == home || at.distance(anchor) < EMP_RADIUS;
            let ring = view.pulses.iter().find(|pulse| {
                let who = usize::from(pulse.seat);
                arena_team(who) != team && view.seats.get(who).is_some_and(|seen| seen.alive && seen.in_play && on_its_island(seen.at.xz()))
            });
            if let Some(ring) = ring {
                let odds = 0.15 + 0.4 * bot.temper.pvp + 0.3 * bot.temper.wits;
                let goes = self.black_dice.roll() < odds;
                bot.black.hunts = Some((usize::from(ring.seat), goes, now + ring.left + 0.5));
            }
        }
    }

    /// How the bot stands toward the unit with this number, made up by
    /// `throw` the first time and kept to for a few seconds.
    fn regard(&mut self, bot: &mut Bot, now: f32, id: u32, throw: impl FnOnce(&mut Dice) -> Regard) -> Regard {
        if let Some(&(_, stance, _)) = bot.black.units.iter().find(|&&(minded, _, until)| minded == id && now < until) {
            return stance;
        }
        bot.black.units.retain(|&(minded, _, until)| minded != id && now < until);
        let stance = throw(&mut self.black_dice);
        bot.black.units.push((id, stance, now + self.black_dice.around(4.0, 9.0)));
        stance
    }

    /// A Knight or a Graveyard's zombie of another team's that the bot
    /// sees, nearer than whoever it fights (`foe_away`): whether it
    /// fights it, goes on past it or runs from it, made up once for each
    /// by a throw ([`Regard`]: the bolder the likelier to fight, one that
    /// is hurt less so, one with its teammate by more so; a Knight is
    /// oftener left than run from, a ghoul, which is as fast as a run,
    /// oftener fought), and what it does about it this frame: the way it
    /// walks, and its blows ([`Order::unit`]). Nothing, with none it minds,
    /// and it goes on with what it was about; one it leaves alone it still
    /// hits back at when that is on it. Sudden death's zombies are not
    /// these, and are run from as they were ([`Squad::mind_zombies`]).
    pub(super) fn mind_units(&mut self, bot: &mut Bot, view: &View, pace: f32, foe_away: Option<f32>, order: &mut Order) -> Option<Vec2> {
        if view.units.is_empty() || bot.laying.is_some() {
            return None;
        }
        let (now, nav) = (view.elapsed, view.nav);
        let team = arena_team(bot.seat);
        let here = bot.body.at.xz();
        let level = bot.body.at.y;
        // (A Knight asleep by the anchor it raids for it leaves be, since
        // later on 2026-12-15: a blow wakes it. `fight::LET_THE_GUARD_SLEEP`.)
        let raided = match bot.goal {
            Goal::Raid(victim) if fight::LET_THE_GUARD_SLEEP && bot.raiding_since.is_some() && matches!(bot.aim, Aim::Anchor | Aim::Cover) => {
                Some(nav.layout().anchors[usize::from(victim) % ARENA_TEAMS])
            }
            _ => None,
        };
        let sleeps = |unit: &Unit| {
            unit.kind == UnitKind::Knight && unit.down() == Some(crate::bridge_wars::Down::Asleep) && raided.is_some_and(|anchor| unit.at().xz().distance(anchor) < fight::GUARD_NEAR)
        };
        let walker = |unit: &&Unit| unit.kind != UnitKind::Car && unit.team() != team && !unit.unseen && (unit.at().y - level).abs() < UNIT_HIGH && !sleeps(unit);
        if !view.units.iter().any(|unit| walker(&unit)) {
            return None;
        }
        let nerves = self.nerves(bot);
        let unit = view
            .units
            .iter()
            .filter(walker)
            .filter(|unit| unit.at().xz().distance(here) < nerves.unit_sight)
            .min_by(|a, b| a.at().xz().distance_squared(here).total_cmp(&b.at().xz().distance_squared(here)))?;
        let there = unit.at().xz();
        let away = there.distance(here);
        if foe_away.is_some_and(|foe| foe <= away) {
            return None;
        }
        // (On a map whose land is in pieces a jump apart, one with no
        // way to walk to the bot is nothing to it, out of reach: a
        // Knight and a Graveyard's zombie walk and never jump, and on
        // the volcano, since later on 2026-12-14, one that ran from
        // such a one across the lava ran out of its sight, went back to
        // what it was about, into its sight again, and so to and fro on
        // the spot.)
        if nav.layout().leaps.is_some() && away > REACH + UNIT_RADIUS && !nav.connected(there, here) {
            return None;
        }
        let me = view.seats[bot.seat];
        let backed = view.seats.get(mate_of(bot.seat)).is_some_and(|mate| mate.alive && mate.in_play && mate.at.xz().distance(here) < 8.0);
        let temper = bot.temper;
        let knight = unit.kind == UnitKind::Knight;
        let hurt = me.health < nerves.shy;
        // (By what it came for on a raid: in its way.)
        let layout = nav.layout();
        let guards = match bot.goal {
            Goal::Raid(victim) if bot.raiding_since.is_some() => {
                let theirs = usize::from(victim) % ARENA_TEAMS;
                there.distance(layout.anchors[theirs]) < 6.0 || there.distance(layout.pads[theirs]) < 6.0
            }
            _ => false,
        };
        let stance = self.regard(bot, now, unit.id, |dice| {
            let bold = daring(temper.bold);
            let fights = if knight { 0.25 + 0.45 * bold + 0.2 * temper.pvp } else { 0.3 + 0.4 * bold + 0.15 * temper.craft }
                - if hurt { 0.3 } else { 0.0 }
                + if backed { 0.12 } else { 0.0 }
                + if guards { 0.3 } else { 0.0 };
            let thrown = dice.roll();
            if thrown < fights {
                Regard::Fights
            } else if dice.roll() < if knight { 0.6 } else { 0.5 } {
                Regard::Leaves
            } else {
                Regard::Runs
            }
        });
        let in_reach = away <= REACH + UNIT_RADIUS - 0.2;
        let hit = |squad: &mut Squad, bot: &mut Bot, order: &mut Order| {
            let off = there - here;
            if off.length() > 0.05 {
                bot.face = Some(heading(off));
            }
            if now >= bot.strike_at {
                let (least, most) = bot.skill.anchor_every;
                bot.strike_at = now + squad.black_dice.around(least, most).max(HURT_TIME + 0.02);
                order.unit = Some(unit.id);
                squad.black_tally.blows += 1;
            }
        };
        match stance {
            Regard::Leaves => {
                if in_reach {
                    hit(self, bot, order);
                }
                None
            }
            Regard::Fights => {
                if in_reach {
                    hit(self, bot, order);
                    return Some(Vec2::ZERO);
                }
                let to = nav.nearest_walkable_within(there, 2.0).unwrap_or(there);
                Some(self.walk_to(bot, view, to, pace, 0.5))
            }
            Regard::Runs => {
                // Away over ground, home if there is a way; with nowhere
                // to go and it on it, at it after all.
                let off = (here - there).normalize_or(Vec2::X);
                let home = self.spots(nav)[usize::from(team) % ARENA_TEAMS].pad;
                if home.distance(here) > 12.0 && nav.connected(here, home) && (home - here).dot(off) > 0.0 {
                    return Some(self.walk_to(bot, view, home, pace, 1.0));
                }
                let free = [0.0f32, 0.6, -0.6, 1.2, -1.2].into_iter().map(|turn| Vec2::from_angle(turn).rotate(off)).find(|way| nav.walkable_at(here + *way * 1.5));
                match free {
                    Some(way) => Some(way * pace),
                    None => {
                        if in_reach {
                            hit(self, bot, order);
                        }
                        Some(Vec2::ZERO)
                    }
                }
            }
        }
    }

    /// Another team's RC car that the bot sees, and what it does about it,
    /// given the way it was going to `walk`: made up once for each car by a
    /// throw. One that does not look about it sees none (as with the
    /// buses, [`super::Temper::minds`]); of those that do, a bold or a
    /// crafty one goes at it and hits it, which breaks it, and the rest
    /// run from it over ground. Its own team's it lets by.
    pub(super) fn mind_cars(&mut self, bot: &mut Bot, view: &View, walk: Vec2, order: &mut Order) -> Vec2 {
        if view.units.is_empty() {
            return walk;
        }
        let (now, nav) = (view.elapsed, view.nav);
        let team = arena_team(bot.seat);
        let here = bot.body.at.xz();
        let level = bot.body.at.y;
        let theirs = |unit: &&Unit| unit.kind == UnitKind::Car && unit.team() != team && !unit.unseen && (unit.at().y - level).abs() < UNIT_HIGH;
        if !view.units.iter().any(|unit| theirs(&unit)) {
            return walk;
        }
        let nerves = self.nerves(bot);
        let nearest = view
            .units
            .iter()
            .filter(theirs)
            .min_by(|a, b| a.at().xz().distance_squared(here).total_cmp(&b.at().xz().distance_squared(here)));
        let Some(car) = nearest.filter(|unit| unit.at().xz().distance(here) < nerves.car_sight) else {
            // One it has run from, a little way out of its sight still
            // and where it was going: it waits there, looking at it,
            // until the car is gone or it has made up its mind afresh
            // ([`CARS_WAITED_OUT`]).
            if CARS_WAITED_OUT && let Some(car) = nearest {
                let off = car.at().xz() - here;
                let ran = bot.black.units.iter().any(|&(minded, stance, until)| minded == car.id && stance == Regard::Runs && now < until);
                if ran && off.length() < nerves.car_sight * (1.0 + CAR_WAIT) && walk.dot(off) > 0.0 {
                    if off.length() > 0.05 {
                        bot.face = Some(heading(off));
                    }
                    bot.progress = (here, now);
                    return Vec2::ZERO;
                }
            }
            return walk;
        };
        let there = car.at().xz();
        let away = there.distance(here);
        let temper = bot.temper;
        let competence = bot.competence;
        let stance = self.regard(bot, now, car.id, |dice| {
            if dice.roll() >= 0.3 + 0.7 * temper.minds * (0.5 + 0.5 * competence) {
                Regard::Leaves
            } else if dice.roll() < 0.2 + 0.3 * temper.craft + 0.3 * daring(temper.bold) {
                Regard::Fights
            } else {
                Regard::Runs
            }
        });
        match stance {
            Regard::Leaves => walk,
            Regard::Fights => {
                let off = there - here;
                if away <= REACH + UNIT_RADIUS - 0.2 {
                    if off.length() > 0.05 {
                        bot.face = Some(heading(off));
                    }
                    if now >= bot.strike_at {
                        let (least, most) = bot.skill.anchor_every;
                        bot.strike_at = now + self.black_dice.around(least, most).max(HURT_TIME + 0.02);
                        order.unit = Some(car.id);
                        self.black_tally.blows += 1;
                    }
                    return Vec2::ZERO;
                }
                if away < 6.0 && nav.walkable_at(here + off.normalize_or_zero() * 1.0) {
                    return off.normalize_or_zero() * RUN_SPEED;
                }
                walk
            }
            Regard::Runs => {
                let off = (here - there).normalize_or(Vec2::X);
                [0.0f32, 0.7, -0.7, 1.4, -1.4]
                    .into_iter()
                    .map(|turn| Vec2::from_angle(turn).rotate(off))
                    .find(|way| nav.walkable_at(here + *way * 1.5))
                    .map_or(walk, |way| way * RUN_SPEED)
            }
        }
    }

    /// Whoever the bot fights is a giant (Hajun: "u knockback people 2x
    /// more and u get knocked back 2x less"): a bold one meets them as it
    /// would anyone, and so does one that is a giant itself; a wary one
    /// keeps from the edges, away from them and in toward the middle of
    /// the land it is on wherever a blow of theirs would put it off, or
    /// with them all but on it. Made up once for each giant, by a throw.
    /// The way it walks this frame, `walk` as the fight had it or that.
    pub(super) fn mind_giant(&mut self, bot: &mut Bot, view: &View, foe: usize, walk: Vec2) -> Vec2 {
        let now = view.elapsed;
        if foe >= ARENA_SEATS || !view.outfits.kit(foe).giant(now) {
            return walk;
        }
        let nav = view.nav;
        let here = bot.body.at.xz();
        let there = view.seats[foe].at.xz();
        let away = there.distance(here);
        if away > 9.0 || view.outfits.kit(bot.seat).giant(now) {
            return walk;
        }
        bot.black.giants.retain(|&(_, _, until)| now < until);
        let meets = match bot.black.giants.iter().find(|&&(who, _, _)| who == foe) {
            Some(&(_, meets, _)) => meets,
            None => {
                let meets = self.black_dice.roll() < 0.1 + 0.8 * daring(bot.temper.bold);
                bot.black.giants.push((foe, meets, now + GIANT_SECS + 1.0));
                meets
            }
        };
        if meets || !(flung(nav, there, here) > 0.25 || away < 3.5) {
            return walk;
        }
        // In toward the middle of the land, and not into the giant's arms:
        // round them, if they stand between it and there.
        let heart = nav.grid().region(here).map_or(here, |region| nav.heart(region));
        if here.distance(heart) <= ARRIVED {
            return walk;
        }
        let inland = (heart - here).normalize_or_zero();
        let toward = (there - here).normalize_or_zero();
        let way = [0.0f32, 0.6, -0.6, 1.2, -1.2]
            .into_iter()
            .map(|turn| Vec2::from_angle(turn).rotate(inland))
            .filter(|way| nav.walkable_at(here + *way))
            .max_by(|a, b| {
                let worth = |way: &Vec2| way.dot(inland) - 1.5 * way.dot(toward).max(0.0);
                worth(a).total_cmp(&worth(b))
            });
        way.map_or(walk, |way| way * walk.length().max(RUN_SPEED * 0.9))
    }
}

// What Hajun asked of them on 2026-12-14, a file to each part of it.
mod car;
mod fight;
mod stall;
mod summons;
// And on 2026-12-15, what they buy at the stall by the game as it stands.
mod situations;
pub(super) use situations::Fights;
// And on 2026-12-16, one thing used for another after it.
mod combos;

#[cfg(test)]
mod tests;
