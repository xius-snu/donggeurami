//! Hajun's ask of 2026-12-16 about the computer's players: one thing used
//! for another after it (Hajun, having played with them on the volcano:
//! "and i think i only ever saw ai using 1 black market item at a time,
//! there should be some combo plays as well sometimes, black market +
//! blackmarket, or even regular item + black market combos. sometimes.").
//!
//! Which combos there are, when one is played, how often, and every
//! number are mine (`docs/black-market/1216-combos.md`). Five, each a
//! first thing whose use makes the moment for a second, held already:
//!
//! * **a Sleep Dart, then a fireball** ([`DART_THEN_FIRE`]): someone of
//!   another team out on a bridge darted from a fireball's reach, and the
//!   ball thrown at them as they sleep: its hole takes the planks from
//!   under them, and asleep they cannot jump. One of the stall's things
//!   and one of the red stand's;
//! * **a Sleep Dart, then the RC Bomb** ([`DART_THEN_CAR`]): whoever sleeps
//!   cannot get away from the car driven at them;
//! * **a Giant Potion, then the Ground Slam** ([`GIANT_THEN_SLAM`]): the
//!   giant leaps in onto whoever it goes at;
//! * **the Lifeline, then the Ground Slam** ([`LIFELINE_THEN_SLAM`]):
//!   carried to its teammate's fight, onto whoever is on them;
//! * **an EMP, then the Graveyard** ([`EMP_THEN_GRAVEYARD`]): coming up to
//!   the island it raids, their sentries and laser off, and the zombies
//!   raised at what it raids for while they are;
//! * **a Sleep Dart, then a stick of dynamite** ([`DART_THEN_DYNAMITE`],
//!   since later that day): someone of another team out on a long bridge
//!   that the stick would be thrown at, darted, and the stick thrown at
//!   them as they sleep: they cannot get off the planks that go. One of
//!   the red stand's and one of the stall's, and every never of the
//!   stick's kept.
//!
//! Hajun's "sometimes" is each bot's: how keen a life is on combos at all
//! is thrown once, none in one life of five, the better it reads a game
//! and the more it is one for schemes the keener ([`Squad::combo_keen`]);
//! each first use with the second in hand is thrown again for whether it
//! is meant so ([`MEANS`]); and the second is the readier for it while the
//! first's moment lasts, by a number thrown for each ([`BOOST`]), never
//! where its own rules have it not; and the moment it would throw a
//! fireball at someone out on a bridge with a dart in hand, it now and then
//! darts them first and holds the ball ([`Squad::dart_before_fire`]). A
//! life buys few of the stall's things, so that two at once were seldom
//! held: one that means to hold one half now and then means to hold the
//! other with it ([`BUYS_BOTH`]), and of two of the stall's buys both on
//! one visit ([`BUYS_TOGETHER`]). Every throw here is on dice of their own
//! ([`Squad::combo_dice`]), so that with every combo off the game is
//! thrown as it was.

#[allow(unused_imports)]
use super::super::*;
#[allow(unused_imports)]
use super::*;
use crate::bridge_wars::black::dart::{DART_SLEEP, DART_SPEED};
use crate::bridge_wars::black::emp::EMP_SECS;
use crate::bridge_wars::black::giant::GIANT_SECS;
use crate::bridge_wars::black::grip::GRIP_MOST;
use crate::bridge_wars::{FIREBALL_PLANKS, FIREBALL_RANGE};

/// Whether a bot holding a fireball darts someone of another team out on a
/// bridge within a fireball's reach, for the ball after it, and throws the
/// ball at them as they sleep ([`Squad::dart_for_fire`],
/// [`Squad::combo_fire`]); whether, the moment it would throw the ball at
/// someone on a bridge with a dart in hand, it now and then darts them
/// first ([`Squad::dart_before_fire`]); and whether one that has darted
/// someone so for its own reasons follows it up so, as it is thrown: on.
pub(super) const DART_THEN_FIRE: bool = true;
/// Whether a bot with its RC Bomb in hand that has darted someone sends
/// its car the readier while they sleep, and drives it at them before
/// anything else ([`Squad::car_for_a_sleeper`]): on.
pub(super) const DART_THEN_CAR: bool = true;
/// Whether a bot that has drunk a Giant Potion with a Ground Slam in hand
/// slams the readier while it is a giant ([`Squad::slam_boost`]): on.
pub(super) const GIANT_THEN_SLAM: bool = true;
/// Whether a bot carried by its Lifeline to its teammate's fight, to their
/// raid or home to defend, with a Ground Slam in hand, slams the readier
/// onto whoever is by its teammate as it comes down ([`Squad::slam_boost`]):
/// on.
pub(super) const LIFELINE_THEN_SLAM: bool = true;
/// Whether a bot that has pressed its EMP coming up to the island it raids,
/// with a Graveyard in hand, throws the Graveyard the readier at what it
/// raids for while the ring is on: on.
pub(super) const EMP_THEN_GRAVEYARD: bool = true;
/// Whether a life that means to hold one half of a combo now and then
/// means to hold the other with it, the stall's or the red stand's
/// ([`Squad::pair_up`]): on. Off, a bot holds both only as its kind's
/// leanings had it mean to hold both.
pub(super) const BUYS_BOTH: bool = true;
/// Whether a life keen on combos that means to hold both halves of one of
/// the stall's own, holding neither, buys them on one visit, keeping its
/// skulls until it can pay for both ([`held_back_for`]): on. A thing is
/// mostly used soon after it is bought, so that two bought on two visits
/// were seldom held at once (in 100 games on Mars before this, the five
/// came to 0.09 a game). Off, it buys each as soon as it can pay for it.
pub(super) const BUYS_TOGETHER: bool = true;
/// Whether such a pair is saved for over the bot's deaths until it holds
/// both: each life after the one it meant to buy them in means to buy them
/// too, first, so that what it keeps back is not spent on something else
/// as the next life throws what it means to buy afresh ([`Lasting`]): on.
/// And how keen a bot is on combos is its own for the game, not thrown
/// again each life. With a bot dying ten times a game and more, and the
/// skulls for both halves coming one a minute or so, the pairs bought
/// together came to little more than one a game on Mars without it. **It
/// saves so for a thrown none to two lives more** ([`SAVED_LIVES`]): saved
/// for until it was got, a pair came first in some 37 lives' wishes a game
/// on Mars, and the stall's other things were bought the less, the Knight
/// a third less. Off, each life is on its own, as it was.
pub(super) const SAVES_FOR_A_PAIR: bool = true;
/// Whether a bot holding a Ground Slam and a Giant Potion, keen on combos,
/// drinks the potion for the slam the moment someone of another team comes
/// into the slam's reach as it goes in to fight ([`Squad::giant_for_the_slam`]),
/// and slams the less readily until it has ([`Squad::waits_for`]): on.
/// Off, the potion is drunk for its own reasons alone, the slam after it
/// only if it came so.
pub(super) const GIANT_FOR_THE_SLAM: bool = true;
/// Whether, as its slam waits for its Giant Potion, a bot keen on combos
/// uses the second half of the stall's other pairs the less readily while
/// it holds the first ready ([`Squad::waits_for`]): the Ground Slam for its
/// Lifeline (its teammate up), the RC Bomb for its Sleep Dart, the
/// Graveyard for its EMP; never while it sees to its own island: on.
/// Bought together, the second was mostly used by itself before the
/// first's moment came, and of these three pairs, held together some five
/// seconds a game each, hardly one was played in a hundred games on Mars.
/// Off, each is used for its own reasons alone.
pub(super) const SECONDS_WAIT: bool = true;

/// Whether a bot holding a stick of dynamite and a Sleep Dart, keen on
/// combos (since later on 2026-12-16), the moment it would throw the stick at someone of another team
/// out on a long bridge, or would wait for them to be further out, now and
/// then darts them first and holds the stick ([`Squad::dart_before_stick`]),
/// and throws it at them as they sleep, as soon as it may
/// ([`Squad::stick_for_a_sleeper`]): asleep, they cannot get off the
/// planks that go, so the stick needs them no further out. Every never of
/// the stick's stays (Hajun's of 2026-12-14: only at a bridge with someone
/// of another team on it, only a long one, never one its own team stands
/// on). One of the red stand's and one of the stall's, as Hajun asked
/// for, and the two likeliest to be held together: a stick is kept longer
/// than anything else bought, so few of them being thrown (on Mars 6.4
/// bought a game and 0.3 thrown), where a fireball is thrown almost as it
/// is bought, so that a dart and a ball were held together some six
/// seconds a game. **Off**: in a hundred games on Mars and a hundred on
/// the volcano it was held together 28 and 37 s a game and never once
/// played, nor a dart thrown for it: a stick goes, by Hajun's rules, only
/// at someone on a long bridge within its 10 m, 0.38 and 0.15 times a game
/// in all, and seldom with a dart in hand. On, it would come as often as
/// those rules let it.
pub(super) const DART_THEN_DYNAMITE: bool = false;

/// Whether, with a combo of the slam's under way (a giant with its
/// potion's, or come by its Lifeline to its teammate's fight), the slam
/// goes at whoever of another team it would catch in its ring, so often a
/// second ([`SLAM_AFTER`], times [`BOOST`]), whatever its own cases say
/// of them ([`Squad::slam_after`]): it was drunk or carried for it. Never
/// past the slam's own nevers, nor what it makes of how sure the slam is
/// and of whose fight it is: on. Until now the combo made the slam only
/// the readier in its own cases, which took none of some of those it
/// caught, and three giants in five went without it.
pub(super) const SLAMS_AFTER: bool = true;

/// The combos, by their number in [`Counts`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Combo {
    DartThenFire = 0,
    DartThenCar = 1,
    GiantThenSlam = 2,
    LifelineThenSlam = 3,
    EmpThenGraveyard = 4,
    DartThenDynamite = 5,
}

/// How many [`Combo`]s there are.
pub const COMBOS: usize = 6;

impl Combo {
    pub(super) const ALL: [Combo; COMBOS] =
        [Combo::DartThenFire, Combo::DartThenCar, Combo::GiantThenSlam, Combo::LifelineThenSlam, Combo::EmpThenGraveyard, Combo::DartThenDynamite];

    /// Whether its switch is on.
    pub(super) fn on(self) -> bool {
        match self {
            Combo::DartThenFire => DART_THEN_FIRE,
            Combo::DartThenCar => DART_THEN_CAR,
            Combo::GiantThenSlam => GIANT_THEN_SLAM,
            Combo::LifelineThenSlam => LIFELINE_THEN_SLAM,
            Combo::EmpThenGraveyard => EMP_THEN_GRAVEYARD,
            Combo::DartThenDynamite => DART_THEN_DYNAMITE,
        }
    }

    /// Its first thing and its second.
    fn halves(self) -> (Utility, Utility) {
        match self {
            Combo::DartThenFire => (Utility::Dart, Utility::Fireball),
            Combo::DartThenCar => (Utility::Dart, Utility::RcBomb),
            Combo::GiantThenSlam => (Utility::Giant, Utility::Slam),
            Combo::LifelineThenSlam => (Utility::Grip, Utility::Slam),
            Combo::EmpThenGraveyard => (Utility::Emp, Utility::Graveyard),
            Combo::DartThenDynamite => (Utility::Dart, Utility::Dynamite),
        }
    }

    /// Its name in the whole games' lines.
    fn name(self) -> &'static str {
        match self {
            Combo::DartThenFire => "dart then fireball",
            Combo::DartThenCar => "dart then rc bomb",
            Combo::GiantThenSlam => "giant then slam",
            Combo::LifelineThenSlam => "lifeline then slam",
            Combo::EmpThenGraveyard => "emp then graveyard",
            Combo::DartThenDynamite => "dart then dynamite",
        }
    }
}

/// How keen a bot is on combos at all, thrown once a game between these
/// (once a life with [`SAVES_FOR_A_PAIR`] off) and held between none and
/// one (none in one bot of five, a whole one in three of ten), then times
/// (0.6 to 1) by how well it reads a game and (0.8 to 1.16) by how much it
/// is one for schemes ([`Squad::combo_keen`]): a keen bot holding both
/// halves mostly plays them so, and the "sometimes" is mostly how seldom
/// both are held. Mine.
const KEEN: (f32, f32) = (-0.4, 1.6);
/// How likely a first use with the second in hand is meant as a combo, at
/// a keenness of one, in [`Combo`]'s order: the readier the surer the
/// second pays. Mine.
const MEANS: [f32; COMBOS] = [1.3, 1.1, 1.3, 1.1, 1.1, 1.3];
/// How readily a bot holding both drinks its Giant Potion for the slam,
/// so often a second at a keenness of one ([`GIANT_FOR_THE_SLAM`]): about
/// as readily as it drinks it going in to fight. Mine.
const GIANT_SLAM_RATE: f32 = 2.0;
/// How much keener a bot is to go to the stall for a pair it saves for,
/// once it can pay for both, at a keenness of one ([`Squad::combo_urge`]):
/// against a stall's offer of half a point and the stall's own urge of
/// up to 0.22 (`stall::STALL_URGE`). Mine.
const SAVED_URGE: f32 = 0.2;
/// How much less readily it uses the second half of a pair while the
/// first waits for its moment ([`Squad::waits_for`]), thrown between these
/// for each life, at a keenness of one. Mine.
const WAITS: (f32, f32) = (0.6, 0.85);
/// How many lives more than the one that chose it a bot saves for a pair
/// it has not got, thrown between these and rounded down: none, one or
/// two, as likely each ([`SAVES_FOR_A_PAIR`]). Mine.
const SAVED_LIVES: (f32, f32) = (0.0, 3.0);
/// How much readier the second is while the first's moment lasts, thrown
/// for each between these. Mine.
const BOOST: (f32, f32) = (3.0, 7.0);
/// How readily a bot holding a fireball darts someone of another team out
/// on a bridge for it, so often a second at a keenness of one
/// ([`Squad::dart_for_fire`]): about as readily as it darts a defender for
/// their anchor. Mine.
const DART_FOR_FIRE: f32 = 1.6;
/// How readily the ball follows once they sleep, so often a second: within
/// a moment, as a person's thumb goes from one button to the next. Mine.
const FIRE_AFTER: f32 = 6.0;
/// How readily the slam of a combo under way goes at whoever it would
/// catch, so often a second before [`BOOST`] ([`SLAMS_AFTER`]): within a
/// moment or two of someone coming into its reach. Mine.
const SLAM_AFTER: f32 = 1.5;
/// How likely a life that means to hold one half of a combo means to hold
/// the other with it, at a keenness of one, in [`Combo`]'s order. Mine.
const PAIRS: [f32; COMBOS] = [0.8, 0.5, 0.7, 0.6, 0.6, 0.6];
/// As many of the stall's things as a wish ever means to buy, one to a
/// button (`stall::wished_buttons`, at its most; the Lucky Box, a box to a
/// button, is not sold): no combo makes it more.
const MOST_BUTTONS: usize = 3;
/// How long the Lifeline's moment lasts once it is down beside its
/// teammate, in seconds, thrown between these. Mine.
const LANDED: (f32, f32) = (2.5, 5.0);
/// How near its teammate whoever the slam goes onto stands, for the
/// Lifeline's slam, in metres. Mine.
const BY_THE_MATE: f32 = 8.0;
/// How long after the second the one it was on is watched, to count them
/// dead of it, in seconds. Mine.
const WATCHED: f32 = 6.0;

/// What a bot has in mind of combos: how keen it is this life, and the
/// combo it is in the middle of. Forgotten as it dies, as all of the Black
/// Market's mind is (`black::Mind`).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) struct State {
    pub(super) plan: Option<Plan>,
    /// The pairs of the stall's it means to buy together this life
    /// ([`BUYS_TOGETHER`]).
    pub(super) together: [Option<(Utility, Utility)>; 2],
    /// What of its mind for combos outlives the life ([`SAVES_FOR_A_PAIR`]).
    pub(super) lasting: Lasting,
    /// How much less readily it uses the second half of a pair while the
    /// first waits for its moment, once thrown ([`WAITS`]).
    pub(super) waits: Option<f32>,
}

/// What of a bot's mind for combos is its own for the game, whatever it
/// dies of ([`SAVES_FOR_A_PAIR`]): how keen it is on them ([`KEEN`]), and
/// the pair of the stall's own it saves for, until it holds both, and for
/// how many more lives than this one ([`SAVED_LIVES`]).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) struct Lasting {
    pub(super) keen: Option<f32>,
    pub(super) saving: Option<(Utility, Utility)>,
    pub(super) lives: u8,
}

impl State {
    /// A new life's: nothing of the last but what lasts, and the pair saved
    /// for only while it has lives left for it.
    pub(super) fn reborn(&self) -> State {
        let mut lasting = if SAVES_FOR_A_PAIR { self.lasting } else { Lasting::default() };
        if lasting.saving.is_some() {
            match lasting.lives.checked_sub(1) {
                Some(left) => lasting.lives = left,
                None => lasting.saving = None,
            }
        }
        State { lasting, ..State::default() }
    }
}

/// A combo begun: which, on whom if on anyone, from when the second may
/// come and until when, how much readier the second is meanwhile, and
/// when the second came, if it has.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Plan {
    pub(super) combo: Combo,
    pub(super) on: Option<usize>,
    pub(super) from: f32,
    pub(super) until: f32,
    pub(super) boost: f32,
    pub(super) done: Option<f32>,
}

/// What the computer's players of a game have done of combos so far, each
/// in [`Combo`]'s order ([`Squad::combo_names`]): how many lives meant to
/// hold the other half with one, how many first uses were meant as one,
/// how many seconds came in their moment, and of those on someone, how
/// many of them were dead within [`WATCHED`] seconds of it; and how many
/// darts were thrown for a fireball after them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    pub paired: [u32; COMBOS],
    pub meant: [u32; COMBOS],
    pub done: [u32; COMBOS],
    pub dead: [u32; COMBOS],
    pub darts_for_fire: u32,
    /// How many lives meant to buy, first, a pair saved for from a life
    /// before ([`SAVES_FOR_A_PAIR`]), and how many times one was got.
    pub saved: u32,
    pub got: u32,
    /// How long each combo's two were held at once, in milliseconds.
    pub held: [u32; COMBOS],
}

/// How much more than its own price the bot keeps in hand to buy `kind` at
/// the stall: of a pair it means to buy together ([`BUYS_TOGETHER`]),
/// holding neither half, the other's price, that it buys both on one
/// visit; of anything else, while it saves for a pair ([`SAVES_FOR_A_PAIR`]),
/// the price of what it does not yet hold of the pair; nothing otherwise.
pub(super) fn held_back_for(bot: &Bot, view: &View, kind: Utility) -> u16 {
    if !BUYS_TOGETHER {
        return 0;
    }
    let kit = view.outfits.kit(bot.seat);
    let team = view.outfits.team(bot.seat);
    let cost = |kind: Utility| price(Ware::Utility(kind), &kit, &team).map_or(0, |(_, cost)| cost);
    let half = bot.black.combos.together.iter().flatten().find_map(|&(first, second)| {
        let other = if kind == first {
            second
        } else if kind == second {
            first
        } else {
            return None;
        };
        if kit.held(first) > 0 || kit.held(second) > 0 {
            return Some(0);
        }
        Some(cost(other))
    });
    if let Some(more) = half {
        return more;
    }
    match bot.black.combos.lasting.saving.filter(|_| SAVES_FOR_A_PAIR) {
        Some((first, second)) => [first, second].into_iter().filter(|&half| kit.held(half) == 0).map(cost).sum(),
        None => 0,
    }
}

impl Squad {
    /// How much keener the bot is to go to the stall for `ware`, a half
    /// of a pair it saves for, with what it holds paying for both
    /// ([`SAVES_FOR_A_PAIR`], [`SAVED_URGE`]): to have them before its
    /// next death takes the chance away. Nothing otherwise.
    pub(super) fn combo_urge(&mut self, bot: &mut Bot, ware: Ware) -> f32 {
        let Ware::Utility(kind) = ware else {
            return 0.0;
        };
        if !SAVES_FOR_A_PAIR || !bot.black.combos.lasting.saving.is_some_and(|(first, second)| kind == first || kind == second) {
            return 0.0;
        }
        SAVED_URGE * self.combo_keen(bot)
    }

    /// The combos' names, in the order [`Counts`] counts them by.
    pub fn combo_names() -> [&'static str; COMBOS] {
        Combo::ALL.map(Combo::name)
    }

    /// How keen the bot is on combos ([`KEEN`]): thrown the first time it is
    /// asked, which only a combo's switch being on asks, and kept over its
    /// deaths ([`SAVES_FOR_A_PAIR`]).
    pub(super) fn combo_keen(&mut self, bot: &mut Bot) -> f32 {
        if let Some(keen) = bot.black.combos.lasting.keen {
            return keen;
        }
        let roll = self.combo_dice.between(KEEN.0, KEEN.1);
        let keen = roll.clamp(0.0, 1.0) * (0.6 + 0.4 * bot.temper.wits.clamp(0.0, 1.0)) * (0.8 + 0.4 * bot.persona.schemes.clamp(0.0, 0.9));
        bot.black.combos.lasting.keen = Some(keen);
        keen
    }

    /// The bot has just thrown what it means to buy at the stall this life
    /// ([`Squad::wish`]): of each combo it means to hold one half of and not
    /// the other, now and then the other too, a thing of the stall's to
    /// what it means to buy there and one of the red stand's to what it
    /// carries ([`BUYS_BOTH`], [`PAIRS`]): one of it, after the rest, and
    /// only what its kind leans to at all ([`super::super::Persona::carries`]),
    /// the stall's only of what it sells this game, `sold`, and the game as
    /// it stands does not rule out (by its `weight`, `situations`), on no
    /// more buttons than a wish ever keeps ([`MOST_BUTTONS`]). Whether the red stand's is bought is the red
    /// stand's to say, as anything it carries is, by when it is ready for
    /// it and whether it has a button for it.
    pub(super) fn pair_up(&mut self, bot: &mut Bot, sold: &[Utility], weight: &[f32; 9]) {
        // The pair it saves for, from a life before, first and both: in the
        // place of what would leave too few buttons for them
        // ([`SAVES_FOR_A_PAIR`]).
        if let Some((first, second)) = bot.black.combos.lasting.saving.filter(|_| SAVES_FOR_A_PAIR && BUYS_TOGETHER) {
            let may = |kind: Utility| sold.contains(&kind) && joined(kind) && weight[place(kind)] > 0.0;
            if may(first) && may(second) {
                bot.black.wish.retain(|&(kind, _)| kind != first && kind != second);
                bot.black.wish.insert(0, (second, 1));
                bot.black.wish.insert(0, (first, 1));
                while bot.black.wish.iter().map(|&(kind, many)| if kind == Utility::LuckyBox { usize::from(many) } else { 1 }).sum::<usize>() > MOST_BUTTONS {
                    bot.black.wish.pop();
                }
                bot.black.combos.together[0] = Some((first, second));
                self.black_tally.combos.saved += 1;
                return;
            }
        }
        self.pair_others(bot, sold, weight);
        // Of the stall's own pairs it now means to hold both of, those it
        // buys together, keen on combos at all ([`BUYS_TOGETHER`]); and
        // the first of them it saves for over its deaths.
        if !BUYS_TOGETHER {
            return;
        }
        let mut place = 0;
        for combo in Combo::ALL.into_iter().filter(|combo| combo.on()) {
            let (first, second) = combo.halves();
            let wished = |kind: Utility| bot.black.wish.iter().any(|&(wished, _)| wished == kind);
            if place < 2 && Utility::BLACK.contains(&first) && Utility::BLACK.contains(&second) && wished(first) && wished(second) && self.combo_keen(bot) > 0.0 {
                bot.black.combos.together[place] = Some((first, second));
                if place == 0 && SAVES_FOR_A_PAIR {
                    bot.black.combos.lasting.saving = Some((first, second));
                    bot.black.combos.lasting.lives = self.combo_dice.between(SAVED_LIVES.0, SAVED_LIVES.1) as u8;
                }
                place += 1;
            }
        }
    }

    /// [`Squad::pair_up`]'s first half: the other half now and then
    /// ([`BUYS_BOTH`]).
    fn pair_others(&mut self, bot: &mut Bot, sold: &[Utility], weight: &[f32; 9]) {
        if !BUYS_BOTH || !Combo::ALL.iter().any(|combo| combo.on()) {
            return;
        }
        for combo in Combo::ALL.into_iter().filter(|combo| combo.on()) {
            let (first, second) = combo.halves();
            let means = |bot: &Bot, kind: Utility| {
                if Utility::BLACK.contains(&kind) {
                    bot.black.wish.iter().any(|&(wished, _)| wished == kind)
                } else {
                    bot.loadout.iter().any(|&(carried, _)| carried == kind)
                }
            };
            let (has_first, has_second) = (means(bot, first), means(bot, second));
            if has_first == has_second {
                continue;
            }
            let other = if has_first { second } else { first };
            let leans = KINDS.iter().position(|kind| *kind == other).is_some_and(|place| bot.persona.carries[place] > 0.0);
            let buttons: usize = bot.black.wish.iter().map(|&(kind, many)| if kind == Utility::LuckyBox { usize::from(many) } else { 1 }).sum();
            // (Nor what the game as it stands has nobody wish: a Lifeline
            // with its teammate out, `situations`.)
            let room = !Utility::BLACK.contains(&other) || (sold.contains(&other) && joined(other) && weight[place(other)] > 0.0 && buttons < MOST_BUTTONS);
            if !leans || !room {
                continue;
            }
            // (Thrown only for a life that means to hold one half and could
            // hold the other: one that means to hold neither throws
            // nothing for it.)
            let keen = self.combo_keen(bot);
            if self.combo_dice.roll() >= PAIRS[combo as usize] * keen {
                continue;
            }
            if Utility::BLACK.contains(&other) {
                bot.black.wish.push((other, 1));
            } else {
                bot.loadout.push((other, 1));
            }
            self.black_tally.combos.paired[combo as usize] += 1;
        }
    }

    /// The bot has just used `kind`, one of the Black Market's things, this
    /// frame: if it is the first half of a combo whose second it holds,
    /// whether it means it so, as it is thrown ([`MEANS`]); a dart thrown
    /// for the fireball after it surely.
    pub(super) fn combo_after(&mut self, bot: &mut Bot, view: &View, kind: Utility) {
        let now = view.elapsed;
        let kit = view.outfits.kit(bot.seat);
        match kind {
            Utility::Dart if DART_THEN_FIRE || DART_THEN_CAR || DART_THEN_DYNAMITE => {
                let Some(used) = bot.black.fight.last.filter(|used| used.kind == Utility::Dart && used.at == now) else {
                    return;
                };
                let Some(on) = used.on else {
                    return;
                };
                let flight = view.seats[on].at.xz().distance(bot.body.at.xz()) / DART_SPEED;
                let (from, until) = (now + flight, now + flight + DART_SLEEP - 0.3);
                if used.why == fight::Why::Strand as usize {
                    self.black_tally.combos.darts_for_fire += 1;
                    self.begin_combo(bot, Combo::DartThenFire, Some(on), from, until);
                } else if used.why == fight::Why::ForAStick as usize {
                    self.begin_combo(bot, Combo::DartThenDynamite, Some(on), from, until);
                } else if DART_THEN_FIRE && kit.held(Utility::Fireball) > 0 && self.fire_takes(bot, view, on) {
                    self.mean(bot, Combo::DartThenFire, Some(on), from, until);
                } else if DART_THEN_CAR && kit.held(Utility::RcBomb) > 0 && bot.black.wheel.is_none() {
                    self.mean(bot, Combo::DartThenCar, Some(on), from, until);
                }
            }
            Utility::Giant if GIANT_THEN_SLAM && kit.held(Utility::Slam) > 0 => {
                let (from, until) = (now + DRINK_SECS, now + DRINK_SECS + GIANT_SECS);
                // (Drunk for the slam: [`GIANT_FOR_THE_SLAM`].)
                if bot.black.fight.last.is_some_and(|used| used.kind == Utility::Giant && used.at == now && used.why == fight::Why::ForTheSlam as usize) {
                    self.begin_combo(bot, Combo::GiantThenSlam, bot.foe, from, until);
                } else {
                    self.mean(bot, Combo::GiantThenSlam, bot.foe, from, until);
                }
            }
            Utility::Emp if EMP_THEN_GRAVEYARD && kit.held(Utility::Graveyard) > 0 && matches!(bot.goal, Goal::Raid(_)) => {
                // (Pressed coming up to the island it raids: the EMP's
                // first case, `Squad::emp`.)
                if bot.black.summons.last[summons::EMP].is_some_and(|(case, when)| case == 0 && when == now) {
                    self.mean(bot, Combo::EmpThenGraveyard, None, now, now + EMP_SECS);
                }
            }
            Utility::Grip if LIFELINE_THEN_SLAM && kit.held(Utility::Slam) > 0 => {
                // (To their fight, home to defend, or to their raid: the
                // Lifeline's cases of a fight, `Squad::lifeline`.)
                let fight = [summons::TO_THEIR_FIGHT, summons::HOME_TO_DEFEND, summons::TO_THEIR_RAID];
                if bot.black.summons.last[summons::GRIP].is_some_and(|(case, when)| fight.contains(&usize::from(case)) && when == now) {
                    let landed = self.combo_dice.around(LANDED.0, LANDED.1);
                    self.mean(bot, Combo::LifelineThenSlam, None, now, now + GRIP_MOST + landed);
                }
            }
            _ => {}
        }
    }

    /// Whether the bot means `combo` now, as it is thrown, and begins it if
    /// it does.
    fn mean(&mut self, bot: &mut Bot, combo: Combo, on: Option<usize>, from: f32, until: f32) {
        if !combo.on() {
            return;
        }
        let keen = self.combo_keen(bot);
        if keen <= 0.0 || self.combo_dice.roll() >= MEANS[combo as usize] * keen {
            return;
        }
        self.begin_combo(bot, combo, on, from, until);
    }

    /// Begins `combo`, the second the readier by [`BOOST`] from `from` to
    /// `until`.
    fn begin_combo(&mut self, bot: &mut Bot, combo: Combo, on: Option<usize>, from: f32, until: f32) {
        let boost = self.combo_dice.between(BOOST.0, BOOST.1);
        bot.black.combos.plan = Some(Plan { combo, on, from, until, boost, done: None });
        self.black_tally.combos.meant[combo as usize] += 1;
    }

    /// The combo the bot is in the middle of, if it is `combo` and its
    /// second may come now.
    fn live(bot: &Bot, combo: Combo, now: f32) -> Option<Plan> {
        bot.black.combos.plan.filter(|plan| plan.combo == combo && plan.done.is_none() && (plan.from..=plan.until).contains(&now))
    }

    /// The bot has just used `kind`: if it is the second of the combo it is
    /// in the middle of, that combo is played, on `on` if on anyone.
    pub(in crate::bots) fn combo_used(&mut self, bot: &mut Bot, kind: Utility, on: Option<usize>, now: f32) {
        let Some(plan) = bot.black.combos.plan.as_mut() else {
            return;
        };
        if plan.done.is_some() || plan.combo.halves().1 != kind || !(plan.from..=plan.until).contains(&now) {
            return;
        }
        plan.done = Some(now);
        plan.on = plan.on.or(on);
        self.black_tally.combos.done[plan.combo as usize] += 1;
    }

    /// The combo the bot is in the middle of, each frame: let go of once its
    /// moment is over, or, of a dart's, once whoever it was for is not
    /// asleep after all (missed, or woken); and once played, whether
    /// whoever it was on dies within [`WATCHED`] seconds of the second.
    pub(super) fn mind_combo(&mut self, bot: &mut Bot, view: &View, dt: f32) {
        // (Holding both of what it saved for: saved.)
        let kit = view.outfits.kit(bot.seat);
        if bot.black.combos.lasting.saving.is_some_and(|(first, second)| kit.held(first) > 0 && kit.held(second) > 0) {
            bot.black.combos.lasting.saving = None;
            self.black_tally.combos.got += 1;
        }
        // (How long each combo's two are held at once, for the tally.)
        for combo in Combo::ALL {
            let (first, second) = combo.halves();
            if kit.held(first) > 0 && kit.held(second) > 0 {
                self.black_tally.combos.held[combo as usize] += (dt * 1000.0).round() as u32;
            }
        }
        let Some(plan) = bot.black.combos.plan else {
            return;
        };
        let now = view.elapsed;
        let seen = plan.on.and_then(|on| view.seats.get(on));
        let gone = match plan.done {
            Some(at) => {
                if seen.is_some_and(|seen| !seen.alive) {
                    self.black_tally.combos.dead[plan.combo as usize] += 1;
                    true
                } else {
                    seen.is_none() || now - at > WATCHED
                }
            }
            None => {
                let missed = matches!(plan.combo, Combo::DartThenFire | Combo::DartThenCar | Combo::DartThenDynamite)
                    && now > plan.from + 0.3
                    && seen.is_none_or(|seen| !seen.alive || !seen.asleep);
                now > plan.until || missed
            }
        };
        if gone {
            bot.black.combos.plan = None;
        }
    }

    /// How readily the bot darts whoever of another team is in `foe` for
    /// the fireball after it ([`DART_THEN_FIRE`]), so often a second, by
    /// what is quickly seen ([`Squad::fire_reaches`]); nothing where the
    /// bot holds no fireball, or is not keen on combos this life. What
    /// takes longer to work out is the dart's own to ask once it is thrown
    /// ([`Squad::fire_takes`]).
    pub(super) fn dart_for_fire(&mut self, bot: &mut Bot, view: &View, foe: usize) -> f32 {
        if !DART_THEN_FIRE || view.outfits.kit(bot.seat).held(Utility::Fireball) == 0 || !Self::fire_reaches(bot, view, foe) {
            return 0.0;
        }
        DART_FOR_FIRE * self.combo_keen(bot)
    }

    /// The moment the bot would throw a fireball at whoever is in `whom`,
    /// with a Sleep Dart in hand ([`DART_THEN_FIRE`]): now and then the
    /// dart first, asked for in `order`, the ball held for after it while
    /// they sleep ([`Squad::combo_fire`]); whether it is, as it is thrown for
    /// each such moment ([`MEANS`]), only at someone awake and standing,
    /// in the dart's reach and where the ball would take the planks from
    /// under them ([`Squad::fire_takes`]). And while a dart of its own for
    /// the ball is on its way, the ball is held. True where the fireball
    /// is not to be thrown now.
    pub(in crate::bots) fn dart_before_fire(&mut self, bot: &mut Bot, view: &View, whom: Option<usize>, order: &mut Order) -> bool {
        if !DART_THEN_FIRE {
            return false;
        }
        let now = view.elapsed;
        if bot.black.combos.plan.is_some_and(|plan| plan.combo == Combo::DartThenFire && plan.done.is_none() && now < plan.from + 0.3) {
            return true;
        }
        let Some(foe) = whom.filter(|&foe| foe < ARENA_SEATS && arena_team(foe) != arena_team(bot.seat)) else {
            return false;
        };
        let kit = view.outfits.kit(bot.seat);
        if order.black.is_some() || bot.black.wheel.is_some() || !joined(Utility::Dart) || kit.held(Utility::Dart) == 0 || now < bot.black.again[place(Utility::Dart)] {
            return false;
        }
        let Some(seen) = view.seats.get(foe).copied().filter(|seen| seen.alive && seen.in_play && !seen.asleep && !seen.flat && !seen.unseen) else {
            return false;
        };
        let (here, there) = (bot.body.at.xz(), seen.at.xz());
        let rise = seen.at.y - bot.body.at.y;
        if there.distance(here) > DART_RANGE - 1.0 || !(DART_HEIGHT - DART_OVER + 0.15..DART_HEIGHT + DART_UNDER - 0.15).contains(&rise) {
            return false;
        }
        // (The roll first: what it asks after takes a copy of the map.)
        let keen = self.combo_keen(bot);
        if keen <= 0.0 || self.combo_dice.roll() >= MEANS[Combo::DartThenFire as usize] * keen || !self.fire_takes(bot, view, foe) {
            return false;
        }
        let Some(dart) = self.dart_at(bot, view, foe, there, fight::Why::Strand, None) else {
            return false;
        };
        order.black = Some(dart);
        bot.black.asked = Some((Utility::Dart, kit.held(Utility::Dart), now));
        bot.black.again[place(Utility::Dart)] = now + self.combo_dice.around(AGAIN.0, AGAIN.1);
        self.black_tally.asked[place(Utility::Dart)] += 1;
        self.combo_after(bot, view, Utility::Dart);
        true
    }

    /// Whether the bot, holding a stick, may now dart whoever it would throw
    /// it at, for the stick after it ([`DART_THEN_DYNAMITE`]): a Sleep Dart
    /// ready, nothing else of the stall's under way, keen on combos.
    /// Nothing is thrown for it here.
    pub(in crate::bots) fn dart_for_a_stick(&mut self, bot: &mut Bot, view: &View) -> bool {
        let (now, kit) = (view.elapsed, view.outfits.kit(bot.seat));
        DART_THEN_DYNAMITE
            && joined(Utility::Dart)
            && kit.held(Utility::Dart) > 0
            && kit.held(Utility::Dynamite) > 0
            && now >= bot.black.again[place(Utility::Dart)]
            && bot.black.wheel.is_none()
            && self.combo_keen(bot) > 0.0
    }

    /// The moment the bot would throw a stick at whoever is in `whom` out
    /// on a long bridge, or would wait for them to be further out, with a
    /// Sleep Dart in hand ([`DART_THEN_DYNAMITE`], [`Squad::dart_for_a_stick`]):
    /// now and then the dart first, asked for in `order`, as it is thrown
    /// for each such moment ([`MEANS`]), only at someone awake, standing
    /// and seen, out over the void, in the dart's reach. True where it has
    /// darted them.
    pub(in crate::bots) fn dart_before_stick(&mut self, bot: &mut Bot, view: &View, whom: Option<usize>, order: &mut Order) -> bool {
        let now = view.elapsed;
        let Some(foe) = whom.filter(|&foe| foe < ARENA_SEATS && arena_team(foe) != arena_team(bot.seat)) else {
            return false;
        };
        if order.black.is_some() || !self.dart_for_a_stick(bot, view) {
            return false;
        }
        let Some(seen) = view.seats.get(foe).copied().filter(|seen| seen.alive && seen.in_play && !seen.asleep && !seen.flat && !seen.unseen) else {
            return false;
        };
        let (here, there) = (bot.body.at.xz(), seen.at.xz());
        let rise = seen.at.y - bot.body.at.y;
        if there.distance(here) > DART_RANGE - 1.0
            || !(DART_HEIGHT - DART_OVER + 0.15..DART_HEIGHT + DART_UNDER - 0.15).contains(&rise)
            || !out_over_the_void(view.nav, there)
        {
            return false;
        }
        if self.combo_dice.roll() >= MEANS[Combo::DartThenDynamite as usize] * self.combo_keen(bot) {
            return false;
        }
        let Some(dart) = self.dart_at(bot, view, foe, there, fight::Why::ForAStick, None) else {
            return false;
        };
        let kit = view.outfits.kit(bot.seat);
        order.black = Some(dart);
        bot.black.asked = Some((Utility::Dart, kit.held(Utility::Dart), now));
        bot.black.again[place(Utility::Dart)] = now + self.combo_dice.around(AGAIN.0, AGAIN.1);
        self.black_tally.asked[place(Utility::Dart)] += 1;
        self.combo_after(bot, view, Utility::Dart);
        true
    }

    /// Whether the bot holds its stick for the dart it has thrown for it,
    /// on its way or just come ([`DART_THEN_DYNAMITE`]).
    pub(in crate::bots) fn stick_waits(bot: &Bot, now: f32) -> bool {
        bot.black.combos.plan.is_some_and(|plan| plan.combo == Combo::DartThenDynamite && plan.done.is_none() && now < plan.from + 0.3)
    }

    /// Whoever the bot has darted for its stick ([`DART_THEN_DYNAMITE`]),
    /// asleep and seen out over the void with the dart's combo under way:
    /// who, where they lie, and how much readier the stick is for them
    /// ([`BOOST`]). Whether the stick may go there is the stick's own to
    /// say, by its nevers.
    pub(in crate::bots) fn stick_for_a_sleeper(&self, bot: &Bot, view: &View) -> Option<(usize, Vec2, f32)> {
        let plan = Self::live(bot, Combo::DartThenDynamite, view.elapsed)?;
        let on = plan.on?;
        let seen = view.seats.get(on).filter(|seen| seen.alive && seen.asleep && !seen.unseen && out_over_the_void(view.nav, seen.at.xz()))?;
        Some((on, seen.at.xz(), plan.boost))
    }

    /// Whether a fireball the bot threw at whoever is in `foe` as they
    /// stand would come to them over a bridge, by what is quickly seen:
    /// they out on a bridge, in the ball's reach (and the bot clear of its
    /// hole), level with it, and nobody else met by it first.
    fn fire_reaches(bot: &Bot, view: &View, foe: usize) -> bool {
        let Some(seen) = view.seats.get(foe) else {
            return false;
        };
        let (here, there) = (bot.body.at.xz(), seen.at.xz());
        let away = there.distance(here);
        let rise = seen.at.y - bot.body.at.y;
        (FIREBALL_PLANKS + 1.5..=FIREBALL_RANGE - 1.0).contains(&away)
            && (-0.9..1.1).contains(&rise)
            && out_over_the_void(view.nav, there)
            && Self::burst_on(view, arena_team(bot.seat), bot.body.at, there).distance(there) <= 1.5
    }

    /// Whether a fireball the bot threw at whoever is in `foe` as they
    /// stand would take the planks from under them ([`Squad::fire_reaches`]
    /// and this): none of its own team on the planks that go, itself
    /// neither, they on them, and neither the bot nor its teammate parted
    /// from home by the hole. The last is worked out on a copy of the map,
    /// so this is asked only once a throw is rolled.
    pub(super) fn fire_takes(&mut self, bot: &Bot, view: &View, foe: usize) -> bool {
        if !Self::fire_reaches(bot, view, foe) {
            return false;
        }
        let nav = view.nav;
        let (here, there) = (bot.body.at.xz(), view.seats[foe].at.xz());
        let team = arena_team(bot.seat);
        let mates: Vec<Vec2> = view
            .seats
            .iter()
            .enumerate()
            .filter(|&(other, seen)| other != bot.seat && other < ARENA_SEATS && seen.alive && arena_team(other) == team)
            .map(|(_, seen)| seen.at.xz())
            .collect();
        let burst = Self::burst_on(view, team, bot.body.at, there);
        let (spared, going) = Self::spares(nav, burst, here, &mates);
        if !spared || !going.is_some_and(|going| going.under(nav, there)) {
            return false;
        }
        let home = self.spots(nav)[usize::from(team) % ARENA_TEAMS].heart;
        !Self::parts_from_home(nav, burst, here, &mates, home)
    }

    /// The fireball after a dart ([`DART_THEN_FIRE`]): with the dart's
    /// combo under way and whoever it was for asleep where the ball takes
    /// the planks from under them, at them, within a moment ([`FIRE_AFTER`]).
    /// Before any of the fireball's other cases, and counted as they are.
    pub(in crate::bots) fn combo_fire(&mut self, bot: &mut Bot, view: &View, dt: f32) -> Option<(Vec2, blasts::Fire, Option<usize>)> {
        let now = view.elapsed;
        let plan = Self::live(bot, Combo::DartThenFire, now)?;
        let on = plan.on?;
        let seen = view.seats.get(on).filter(|seen| seen.alive && seen.asleep && !seen.unseen)?;
        // (The roll first: what it asks after takes a copy of the map.)
        if !bot.body.free(view.nav) || self.combo_dice.roll() >= dt * FIRE_AFTER || !self.fire_takes(bot, view, on) {
            return None;
        }
        self.combo_used(bot, Utility::Fireball, Some(on), now);
        Some((seen.at.xz(), blasts::Fire::Engage, Some(on)))
    }

    /// Whoever the bot darted for its car, while the dart's combo is under
    /// way and they sleep ([`DART_THEN_CAR`]): who, where, and how much
    /// readier the car is for them.
    pub(super) fn car_for_a_sleeper(&self, bot: &Bot, view: &View) -> Option<(usize, Vec2, f32)> {
        // (Sent or not: once sent, the car is driven at them.)
        let now = view.elapsed;
        let plan = bot.black.combos.plan.filter(|plan| plan.combo == Combo::DartThenCar && (plan.from..=plan.until).contains(&now))?;
        let on = plan.on?;
        let seen = view.seats.get(on).filter(|seen| seen.alive && seen.asleep && !seen.unseen)?;
        Some((on, seen.at.xz(), plan.boost))
    }

    /// How readily the bot drinks its Giant Potion for the slam it holds,
    /// so often a second ([`GIANT_FOR_THE_SLAM`]): keen on combos, its slam
    /// ready, going in to fight (at whoever it goes at, defending, hunting,
    /// guarding or on a raid begun), with someone of another team on their
    /// feet and seen in the slam's reach and not so near that there is no
    /// drinking first. Nothing otherwise.
    pub(super) fn giant_for_the_slam(&mut self, bot: &mut Bot, view: &View, facts: &Facts) -> f32 {
        if !GIANT_FOR_THE_SLAM || !GIANT_THEN_SLAM || !self.slam_ready(bot, view) {
            return 0.0;
        }
        let going_in = !matches!(bot.goal, Goal::Retreat)
            && (bot.foe.is_some()
                || matches!(bot.goal, Goal::Defend | Goal::Hunt | Goal::Guard)
                || (matches!(bot.goal, Goal::Raid(_)) && bot.raiding_since.is_some()));
        let here = bot.body.at.xz();
        let in_reach = facts.foes.iter().any(|&(foe, at)| {
            let far = at.xz().distance(here);
            (SLAM_NEAREST + 1.5..SLAM_FURTHEST + 2.0).contains(&far) && view.seats.get(foe).is_some_and(|seen| !seen.flat && !seen.asleep)
        });
        if !going_in || !in_reach {
            return 0.0;
        }
        GIANT_SLAM_RATE * self.combo_keen(bot)
    }

    /// Whether the bot holds a Ground Slam it may use now, and a Giant
    /// Potion it may drink, being no giant yet: the two for the potion's
    /// slam ([`GIANT_FOR_THE_SLAM`]).
    fn slam_ready(&self, bot: &Bot, view: &View) -> bool {
        let (now, kit) = (view.elapsed, view.outfits.kit(bot.seat));
        let ready = |kind: Utility| joined(kind) && kit.held(kind) > 0 && now >= bot.black.again[place(kind)];
        ready(Utility::Slam) && ready(Utility::Giant) && !kit.giant(now)
    }

    /// How much less readily the bot uses `kind` now, the second half of a
    /// pair whose first it holds ready, keen on combos and with no combo of
    /// the pair under way ([`WAITS`]): the Ground Slam with its Giant Potion
    /// ready to be drunk for it ([`GIANT_FOR_THE_SLAM`]); and since later on
    /// 2026-12-16, but while it sees to its own island (`at_home`), the
    /// Ground Slam with its Lifeline ready and its teammate up, the RC Bomb
    /// with its Sleep Dart ready, and the Graveyard with its EMP
    /// ([`SECONDS_WAIT`]). One otherwise.
    pub(super) fn waits_for(&mut self, bot: &mut Bot, view: &View, kind: Utility, at_home: bool) -> f32 {
        let (now, kit) = (view.elapsed, view.outfits.kit(bot.seat));
        let ready = |kind: Utility| joined(kind) && kit.held(kind) > 0 && now >= bot.black.again[place(kind)];
        let mate_up = view.seats.get(mate_of(bot.seat)).is_some_and(|seen| seen.alive && seen.in_play);
        let others = SECONDS_WAIT && !at_home;
        let waiting = Combo::ALL
            .into_iter()
            .filter(|combo| combo.on() && combo.halves().1 == kind && Self::live(bot, *combo, now).is_none())
            .any(|combo| match combo {
                Combo::GiantThenSlam => GIANT_FOR_THE_SLAM && self.slam_ready(bot, view),
                Combo::LifelineThenSlam => others && ready(Utility::Grip) && mate_up,
                Combo::DartThenCar => others && ready(Utility::Dart),
                Combo::EmpThenGraveyard => others && ready(Utility::Emp),
                Combo::DartThenFire | Combo::DartThenDynamite => false,
            });
        if !waiting {
            return 1.0;
        }
        let keen = self.combo_keen(bot);
        if keen <= 0.0 {
            return 1.0;
        }
        let waits = match bot.black.combos.waits {
            Some(waits) => waits,
            None => {
                let waits = self.combo_dice.between(WAITS.0, WAITS.1);
                bot.black.combos.waits = Some(waits);
                waits
            }
        };
        1.0 - waits * keen.min(1.0)
    }

    /// How much readier the bot's Ground Slam is onto someone of another
    /// team at `at` for the combo it is in the middle of: a giant with its
    /// potion's combo under way ([`GIANT_THEN_SLAM`]), and come by its
    /// Lifeline to its teammate with them within [`BY_THE_MATE`]
    /// ([`LIFELINE_THEN_SLAM`]); one otherwise.
    pub(super) fn slam_boost(&self, bot: &Bot, view: &View, at: Vec2) -> f32 {
        let now = view.elapsed;
        let giant = Self::live(bot, Combo::GiantThenSlam, now).filter(|_| view.outfits.kit(bot.seat).giant(now)).map_or(1.0, |plan| plan.boost);
        let mate = view.seats.get(mate_of(bot.seat)).filter(|seen| seen.alive && seen.in_play).map(|seen| seen.at.xz());
        let lifeline = Self::live(bot, Combo::LifelineThenSlam, now)
            .filter(|_| mate.is_some_and(|mate| mate.distance(at) < BY_THE_MATE))
            .map_or(1.0, |plan| plan.boost);
        giant * lifeline
    }

    /// How readily the bot slams someone of another team at `at` it would
    /// catch, for the combo it is in the middle of, whatever the slam's own
    /// cases say of them ([`SLAMS_AFTER`]): [`SLAM_AFTER`] where
    /// [`Squad::slam_boost`] makes the slam any readier there, nothing
    /// otherwise.
    pub(super) fn slam_after(&self, bot: &Bot, view: &View, at: Vec2) -> f32 {
        if SLAMS_AFTER && self.slam_boost(bot, view, at) > 1.0 { SLAM_AFTER } else { 0.0 }
    }

    /// How much readier the bot's Graveyard is at what it raids for, with
    /// its EMP's combo under way ([`EMP_THEN_GRAVEYARD`]); one otherwise.
    pub(super) fn graveyard_boost(&self, bot: &Bot, now: f32) -> f32 {
        Self::live(bot, Combo::EmpThenGraveyard, now).map_or(1.0, |plan| plan.boost)
    }
}
