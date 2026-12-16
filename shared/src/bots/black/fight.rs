//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the Ground Slam, the Sleep Dart and the Giant Potion: when one of the
//! computer's players uses each (`docs/black-market/1214-fight.md`). His
//! words for it, whole:
//!
//! > - for ground slam: use to engage in a fight, or to engage in a raid,
//! >   or use like a bait like run away and then turn back and then use it
//! >   at the chaser and kill them, or use it when there is multiple ppl
//! >   fighting.
//! > - for sleep dart: use it to sleep the defender when raiding so that u
//! >   can break the anchor, or use it when someone is chasing u and ur low
//! >   hp, or use it when its 1v2 so u sleep one and just focus on one.
//! > - for giant potion: use it both defensively and offensively, when ur
//! >   defending ur anchor from an invader, or when ur trying to defend ur
//! >   position near the center of the map to horde ur amethyst gens or
//! >   right before u engage in a raid, safe enough time and distance before
//! >   engaging so u can drink it safely.
//!
//! The three things' own functions stay where they were
//! (`Squad::slam`, `Squad::dart`, `Squad::giant` in `black.rs`); whatever
//! this part adds to the brain for them is here: why a use was made
//! ([`Why`], counted in [`Counts`] and kept as the bot's last use,
//! [`Used`]), what a bot keeps in mind for it ([`State`]), and the moments
//! Hajun named, each a rate by who the bot is.

#[allow(unused_imports)]
use super::super::*;
#[allow(unused_imports)]
use super::*;

/// Why one of the computer's players used one of the three, case by case
/// of Hajun's words, and the cases it had before them. For counting them
/// over whole games ([`Counts`], [`Used`]); a number, so that the server's
/// tally can go by it ([`Squad::fight_names`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Why {
    // The Ground Slam.
    /// Going at someone, one alone (Hajun: "use to engage in a fight").
    Engage,
    /// Coming ashore on the island it raids, or by the anchor there (Hajun:
    /// "or to engage in a raid").
    Raid,
    /// Getting away, turned back on whoever is after it (Hajun: "use like
    /// a bait like run away and then turn back and then use it at the
    /// chaser and kill them").
    Bait,
    /// Onto two or more together (Hajun: "or use it when there is multiple
    /// ppl fighting").
    Crowd,
    /// Onto an RC car coming (the first session's).
    Car,
    /// Cut off on planks, across the hole to land (the first session's).
    Across,
    /// Onto one alone up in the air, a slip.
    Aloft,
    // The Sleep Dart.
    /// Whoever stands by the anchor it raids for (Hajun: "use it to sleep
    /// the defender when raiding so that u can break the anchor").
    Defender,
    /// Whoever is after it as it gets away or is hurt (Hajun: "or use it
    /// when someone is chasing u and ur low hp").
    Chased,
    /// One of two it is up against, the other fought (Hajun: "or use it
    /// when its 1v2 so u sleep one and just focus on one").
    Pair,
    /// Whoever stands by the pad it raids for (the first session's).
    Loot,
    /// Whoever is at its own anchor (the first session's).
    Home,
    /// Whoever is on its teammate (the first session's).
    Mate,
    /// Whoever it fights, a sneak's (the first session's).
    Duel,
    /// Laying a bridge, or carrying a lot, with someone coming (the first
    /// session's).
    Getaway,
    // The Giant Potion.
    /// At home, against someone come onto its island or at its anchor
    /// (Hajun: "when ur defending ur anchor from an invader").
    Invaded,
    /// By an amethyst pad of the middle, someone coming to take it (Hajun:
    /// "when ur trying to defend ur position near the center of the map to
    /// horde ur amethyst gens").
    Hold,
    /// On its way to the island it raids, soon enough before it gets there
    /// (Hajun: "or right before u engage in a raid, safe enough time and
    /// distance before engaging so u can drink it safely").
    Before,
    /// Going in to fight whoever it goes at (the first session's).
    Fight,
    /// Hurt in a fight it stays in (the first session's).
    Hurt,
    /// With nobody about, a slip.
    Alone,
    // The Sleep Dart, since later on 2026-12-15.
    /// A Knight that guards the anchor it raids for (mine,
    /// [`DART_THE_GUARD`]).
    Guard,
    // The Sleep Dart, since 2026-12-16.
    /// Someone of another team out on a bridge in a fireball's reach, for
    /// the fireball after it, which takes the planks from under them while
    /// they sleep (mine, of Hajun's "some combo plays": `combos::DART_THEN_FIRE`).
    Strand,
    // The Giant Potion, since 2026-12-16.
    /// With a Ground Slam in hand and someone of another team in its reach,
    /// for the slam after it (mine, of the same: `combos::GIANT_THEN_SLAM`).
    ForTheSlam,
    // The Sleep Dart, since later on 2026-12-16.
    /// Someone of another team out on a long bridge that a stick of
    /// dynamite in hand would be thrown at, for the stick after it, whose
    /// planks they cannot get off while they sleep (mine, of the same:
    /// `combos::DART_THEN_DYNAMITE`).
    ForAStick,
}

/// How many [`Why`]s there are.
pub const WHYS: usize = 25;

impl Why {
    pub(in crate::bots::black) const ALL: [Why; WHYS] = [
        Why::Engage,
        Why::Raid,
        Why::Bait,
        Why::Crowd,
        Why::Car,
        Why::Across,
        Why::Aloft,
        Why::Defender,
        Why::Chased,
        Why::Pair,
        Why::Loot,
        Why::Home,
        Why::Mate,
        Why::Duel,
        Why::Getaway,
        Why::Invaded,
        Why::Hold,
        Why::Before,
        Why::Fight,
        Why::Hurt,
        Why::Alone,
        Why::Guard,
        Why::Strand,
        Why::ForTheSlam,
        Why::ForAStick,
    ];

    /// Which of the three it is a case of.
    fn kind(self) -> Utility {
        match self {
            Why::Engage | Why::Raid | Why::Bait | Why::Crowd | Why::Car | Why::Across | Why::Aloft => Utility::Slam,
            Why::Defender | Why::Chased | Why::Pair | Why::Loot | Why::Home | Why::Mate | Why::Duel | Why::Getaway | Why::Guard | Why::Strand | Why::ForAStick => Utility::Dart,
            _ => Utility::Giant,
        }
    }

    /// Its name in the tally.
    fn name(self) -> &'static str {
        match self {
            Why::Engage => "engage",
            Why::Raid => "raid",
            Why::Bait => "bait",
            Why::Crowd => "crowd",
            Why::Car => "car",
            Why::Across => "across",
            Why::Aloft => "aloft",
            Why::Defender => "defender",
            Why::Chased => "chased",
            Why::Pair => "one of two",
            Why::Loot => "loot",
            Why::Home => "home",
            Why::Mate => "mate",
            Why::Duel => "duel",
            Why::Getaway => "getaway",
            Why::Invaded => "invaded",
            Why::Hold => "hold",
            Why::Before => "before a raid",
            Why::Fight => "fight",
            Why::Hurt => "hurt",
            Why::Alone => "alone",
            Why::Guard => "their Knight",
            Why::Strand => "for a fireball",
            Why::ForTheSlam => "for a slam",
            Why::ForAStick => "for a stick",
        }
    }

    /// Whether it is one of the cases Hajun named on 2026-12-14.
    fn his(self) -> bool {
        matches!(
            self,
            Why::Engage | Why::Raid | Why::Bait | Why::Crowd | Why::Defender | Why::Chased | Why::Pair | Why::Invaded | Why::Hold | Why::Before
        )
    }
}

/// One use of the three by a bot, as its brain made it: which, why (an
/// index of [`Squad::fight_names`]), when, at whom, and, of one against
/// two, the other of the two. The last is kept with the bot
/// ([`Bot::fight_used`]), for the server's whole-games tally to tell what
/// came of each by why it was made.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Used {
    pub kind: Utility,
    pub why: usize,
    pub at: f32,
    pub on: Option<usize>,
    pub other: Option<usize>,
}

/// What a bot keeps in mind for this part: forgotten as it dies, as all of
/// the Black Market's mind is (`black::Mind`).
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    /// The last of the three it used, and why.
    pub(in crate::bots::black) last: Option<Used>,
    /// Its own numbers for this part, thrown the first time any is wanted
    /// in a life ([`Numbers`]).
    numbers: Option<Numbers>,
    /// Having slammed whoever was after it as it got away (a bait): who,
    /// and until when it stays in the fight with them rather than getting
    /// away again ([`Squad::fight_stays`]).
    pub(in crate::bots::black) turned: Option<(usize, f32)>,
    /// Having put one of two to sleep: the sleeper, the other, and until
    /// when it is the other it fights ([`Squad::fight_stays`]).
    pub(in crate::bots::black) pair: Option<(usize, usize, f32)>,
    /// Having put a defender of their anchor to sleep on its way in: whose
    /// anchor, and until when it is there for that anchor as it comes
    /// ashore and while they sleep ([`Squad::mind_darted`]).
    pub(in crate::bots::black) for_anchor: Option<(usize, f32)>,
}

/// A bot's own numbers for this part, thrown once a life: one bot's "near"
/// is another's "far". Every pair mine.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Numbers {
    /// How near both of two of another team have to be for it to count
    /// itself one against two, in metres.
    pair_near: f32,
    /// How far off everyone must be, or how far off and not coming at it,
    /// for it to drink a Giant Potion at home, by the middle's pads, or on
    /// its way into a raid, in metres: a drink takes 1.6 s at half pace and
    /// a blow spills it.
    room: f32,
    /// How many seconds before it comes ashore on the island it raids it
    /// puts a Giant Potion to its mouth.
    lead: f32,
    /// How near an amethyst pad of the middle it counts itself holding it,
    /// and how near someone has to come for it to think them coming for
    /// it, in metres.
    pad_near: f32,
    coming: f32,
    /// How far off whoever of another team may be for it to go at them as
    /// a giant, in metres ([`GIANT_REACH`]), and the share of its health
    /// under which it does not ([`GIANT_HALE`]). (Thrown since the check of
    /// 2026-12-14: one reach and one share for every giant was a definite
    /// if-then.)
    giant_reach: f32,
    giant_hale: f32,
    /// How near someone of another team on its island has to be for it to
    /// drink against them at home, in metres ([`INVADER_NEAR`]).
    invader_near: f32,
    /// How far out from the shore of the island it raids it darts a
    /// defender of the anchor on its way in, in metres ([`DEFENDER_FROM`]).
    defender_from: f32,
    /// The share of its health under which turning on whoever is after it
    /// is all but dead, and a slip ([`BAIT_DEAD`]).
    bait_dead: f32,
}

// ------------------------------------------------------------- switches

/// Whether a bot slams whoever it goes at, one alone, from the slam's
/// reach, before it is on them (Hajun, 2026-12-14: "use to engage in a
/// fight"): on. Off, one alone is slammed as before, a fighter's now and
/// then.
pub(super) const SLAM_ENGAGES: bool = true;
/// Whether a bot on a raid slams whoever stands on the island it raids, or
/// by its anchor, as it comes ashore (Hajun: "or to engage in a raid"): on.
pub(super) const SLAM_ON_A_RAID: bool = true;
/// Whether a bot getting away turns back and slams whoever is after it,
/// and then stays in the fight with them (Hajun: "use like a bait like run
/// away and then turn back and then use it at the chaser and kill them"):
/// on.
pub(super) const SLAM_AS_A_BAIT: bool = true;
/// Whether a good player waits to slam until whoever it slams at is going
/// where it can count on finding them as it comes down (standing, or going
/// straight), and leaves be one its teammate is finishing, who will not be
/// there to lay flat, so that a slam lays someone flat (mine; the brief's
/// "a slam lays someone flat nine times in ten"): on.
pub(super) const SLAM_WHEN_SURE: bool = true;
/// Whether a bot counts who a slam will catch by where each will be as it
/// comes down, as it aims at where the one it goes at will be, and not by
/// where they stood as it left the ground (mine): on.
pub(super) const SLAM_WHERE_THEY_WILL_BE: bool = true;
/// Whether only someone up on a Leap Potion counts as out of a slam's way
/// in the air, as the slam's own rule has it (`slam::escapes`: "A plain
/// jump saves nobody"): on. Off, anyone half a metre up, a plain hop too,
/// was counted out of it, and a slam at them was a slip.
pub(super) const ALOFT_ONLY_ON_A_LEAP: bool = true;
/// Whether a bot on a raid for an anchor darts whoever defends it, and
/// leaves them asleep while it hits the anchor (Hajun: "use it to sleep
/// the defender when raiding so that u can break the anchor"): on.
pub(super) const DART_THE_DEFENDER: bool = true;
/// Whether, having put a defender to sleep on its way in to a raid, a bot
/// is there for their anchor as it comes ashore, whatever else it would
/// have gone for, and while they sleep (Hajun, 2026-12-14: "use it to
/// sleep the defender when raiding so that u can break the anchor"); a
/// poor player now and then forgets what it slept them for
/// ([`Squad::mind_darted`]). Mine: on. Off, what it was there for was
/// thrown as it came ashore, as before, the dart forgotten.
pub(super) const DART_THEN_THE_ANCHOR: bool = true;
/// Whether a bot one against two darts one of them and fights the other
/// (Hajun: "or use it when its 1v2 so u sleep one and just focus on
/// one"): on.
pub(super) const DART_ONE_OF_TWO: bool = true;
/// Whether a bot on a raid for an anchor darts a Knight that guards it
/// (since later on 2026-12-15, mine, the Knight guarding its owner's anchor
/// since then: `bridge_wars::black::knight::GUARDS`; [`Why::Guard`]), one
/// of theirs within [`GUARD_NEAR`] of that anchor, as readily as
/// [`GUARD_DART`] a second before how well it reads a game leans it; and
/// whether it leaves a Knight asleep there be while it is about that
/// anchor, a blow being what wakes it (`Squad::mind_units`): on.
pub(super) const DART_THE_GUARD: bool = true;
pub(super) const LET_THE_GUARD_SLEEP: bool = true;
/// How near their anchor a Knight is guarding it, for [`DART_THE_GUARD`],
/// in metres; and how readily, so often a second, before how well it reads
/// a game leans it (as readily as a defender of the anchor is darted,
/// near enough). Mine.
pub(super) const GUARD_NEAR: f32 = 10.0;
pub(super) const GUARD_DART: f32 = 1.8;
/// Whether a bot that has just put someone to sleep where a punch throws
/// them off the land, out on a bridge or by an edge, follows up with a
/// punch toward the void, mostly (since 2026-12-15, the brief's, a sleeper
/// being knocked by the blow that wakes them as anyone is: Hajun, that
/// day, "someone hit by sleep dart should be able to be knocked back";
/// `Down::knocked`; [`Squad::follows_up`]): on. Off, it makes of them what
/// it makes of anyone it comes upon asleep (`Squad::mind_others`). Never
/// a defender it darted for their anchor, nor one of two it darted to
/// fight the other: those it leaves to sleep, as Hajun said.
pub(super) const DART_FOLLOW_UP: bool = true;
/// The share of the time a bot that would follow up on whoever it has
/// just darted leaves them to sleep after all, before a poor player's
/// slip toward a coin's. Mine.
pub(super) const FOLLOW_UP_SPARES: f32 = 0.12;
/// Whether a bot drinks a Giant Potion at home against someone come onto
/// its island or at its anchor (Hajun: "when ur defending ur anchor from
/// an invader"): on.
pub(super) const GIANT_AT_HOME: bool = true;
/// Whether a bot drinks a Giant Potion by an amethyst pad of the middle
/// with someone coming to take it (Hajun: "when ur trying to defend ur
/// position near the center of the map to horde ur amethyst gens"): on.
pub(super) const GIANT_BY_THE_MIDDLE: bool = true;
/// Whether a bot drinks a Giant Potion on its way to the island it raids,
/// soon enough before it gets there for its ten seconds to be spent there
/// (Hajun: "or right before u engage in a raid, safe enough time and
/// distance before engaging so u can drink it safely"): on.
pub(super) const GIANT_BEFORE_A_RAID: bool = true;
/// Whether a giant goes at whoever of another team is near, rather than on
/// with whatever else it was about (the brief's "a giant goes at someone,
/// or at the anchor it came for"): on.
pub(super) const GIANT_GOES_AT_THEM: bool = true;
/// Whether a bot drinks a Giant Potion going into a fight, at home or
/// holding the middle only for someone of another team it can get at on
/// foot, on its own piece of ground and within a jump's height of it, not
/// for whoever stands nearest across the void (mine; the brief's "a giant
/// goes at someone": a giant drunk for someone across a gap landed no
/// blow): on. Off, whoever was nearest, as the first session had it.
pub(super) const GIANT_FOR_WHOM_IT_CAN_REACH: bool = true;
/// Whether a bot whose drink a blow spilt may put another to its mouth as
/// soon as the drink would have been drunk, and not only ten seconds after
/// (mine: half the drinks were spilt, and the potion was then mostly lost
/// with its life): on.
pub(super) const GIANT_AGAIN_SOON: bool = true;
/// How readily a bot going into a fight drinks its Giant Potion, a rate
/// (so often a second) before its boldness: 2.2 until 2026-12-14 (mine:
/// in a third of the games it was come by in it was never drunk, and was
/// lost with a life).
pub(super) const GIANT_IN_A_FIGHT: f32 = 3.2;
/// Whether a Giant Potion drunk with nobody about, a poor player's slip, is
/// a fiftieth as likely as the first session had it (mine: over minutes of
/// nobody about it was a fifth of all the potions drunk, and spent on
/// nobody; at a twentieth, still one in fifty, nearly all of them spent on
/// nobody): on.
pub(super) const GIANT_SELDOM_ALONE: bool = true;

// -------------------------------------------------------------- numbers

/// How long a bot that turned on whoever was after it stays in the fight
/// with them, in seconds after it comes down, thrown for each: their two
/// seconds flat and a while after. Mine.
const TURNED: (f32, f32) = (5.0, 10.0);
/// How much of how far someone goes in a slam's flight a bot reckons they
/// may be off where it foresees them, going straight: a body in a fight
/// weaves ([`Squad::slam_sure`]). Mine.
const WEAVE: f32 = 0.7;
/// How far toward where it foresees the one it slams at it aims, from
/// where they are: a little short, so that one who slows is caught as well
/// as one who keeps on (mine; half way, tried, put whoever ran fast out of
/// the ring where it foresaw them, and nobody running was slammed).
pub(super) const AIM_LEAD: f32 = 0.75;
/// The share of its health under which a bot getting away is all but
/// dead, and turning on whoever is after it a slip, thrown a life and the
/// lower the bolder it is. Mine (0.15 for every bot until the check of
/// 2026-12-14).
const BAIT_DEAD: (f32, f32) = (0.1, 0.2);
/// How near both of two have to be for one against two, thrown a life.
/// Mine.
const PAIR_NEAR: (f32, f32) = (6.0, 11.0);
/// How long before the sleep runs out a bot that darted one of two leaves
/// them be until, in seconds, thrown for each: "the sleeper left be until
/// the other is dealt with or the sleep is nearly out" (the brief). Mine.
const PAIR_SPARES: (f32, f32) = (0.4, 1.6);
/// Room to drink in, thrown a life, in metres. Mine.
const ROOM: (f32, f32) = (7.0, 12.0);
/// How many seconds before it comes ashore it drinks on its way into a
/// raid, thrown a life: its ten seconds mostly spent on the island. Mine.
const LEAD: (f32, f32) = (3.0, 6.5);
/// How far off whoever of another team may be for a giant to go at them,
/// in metres, thrown a life, the further the more of a fighter it is: at
/// four fifths of its pace, two or three seconds of its ten. Mine (16 until
/// the fourth round of 2026-12-14, when a giant at home waited at its
/// anchor and a third of those drunk against an invader landed no blow; 20
/// for every bot from then until the check of that day, which made it a
/// spread about the 20: one from 14 to 20, tried, left a third more giants
/// drunk against an invader with no blow).
pub(in crate::bots::black) const GIANT_REACH: (f32, f32) = (17.0, 23.0);
/// The share of its health over which a giant goes at whoever is near,
/// thrown a life, the lower the bolder it is. Mine (a half for every bot
/// until the check of 2026-12-14).
const GIANT_HALE: (f32, f32) = (0.35, 0.65);
/// How long after a Giant Potion is put to its mouth a bot whose drink a
/// blow spilt may put another to it, in seconds after the drink's own
/// 1.6 s ([`GIANT_AGAIN_SOON`]), thrown each time. Mine (half a second
/// every time until the check of 2026-12-14).
pub(super) const GIANT_AGAIN: (f32, f32) = (0.25, 0.75);
/// How near an amethyst pad of the middle it holds it, and how near
/// someone is coming to it, thrown a life, in metres. Mine.
const PAD_NEAR: (f32, f32) = (6.0, 11.0);
const COMING: (f32, f32) = (12.0, 20.0);
/// How far out from the middle of the map, as a share of the middle's
/// reach (`Layout::middle_radius`), an amethyst pad is one of the middle's.
/// Mine.
const MIDDLE_PADS: f32 = 0.6;

/// Whether someone `there` lies where a punch throws them off the land:
/// out on a bridge with the void under them, or by an edge, a punch from
/// one of the twelve places round them a fight is fought from
/// (`Squad::spot`), that a body can walk to from `here`, carrying them off
/// it more likely than not (`flung`). Mine.
fn by_the_void(nav: &Nav, here: Vec2, there: Vec2) -> bool {
    out_over_the_void(nav, there)
        || (0..12).any(|place| {
            let at = there + Vec2::from_angle(place as f32 * std::f32::consts::TAU / 12.0) * RING;
            nav.walkable_at(at) && nav.connected(here, at) && flung(nav, at, there) > 0.3
        })
}

/// Whether `pad` is one of the middle's amethyst pads on the map `layout`
/// is ([`MIDDLE_PADS`]). On the volcano (since later on 2026-12-14) every
/// one within the middle's reach is: its four on the pieces of land round
/// the crater are 23 m out of that land's 29, and the fifth is in the
/// lava.
fn of_the_middle(layout: &Layout, pad: Vec2) -> bool {
    pad.length() < layout.middle_radius * if layout.lava.is_some() { 1.0 } else { MIDDLE_PADS }
}
/// How near someone of another team on its island has to be for a bot at
/// home to drink against them, in metres, thrown a life. Mine (12 for every
/// bot until the check of 2026-12-14).
const INVADER_NEAR: (f32, f32) = (10.0, 14.0);
/// How far out from the shore of the island it raids a bot on its way in
/// darts a defender of the anchor, in metres, thrown a life. Mine (8 for
/// every bot until the check of 2026-12-14).
const DEFENDER_FROM: (f32, f32) = (5.0, 11.0);
/// How readily a bot at home drinks against an invader, a rate (so often a
/// second) before its boldness and wits: one drinks as it sees them, another
/// a moment later, another not at all before they are on it. Mine.
pub(super) const INVADED: f32 = 2.4;

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// ([`Squad::fight_tally`]): how many times one used each of the three for
/// each [`Why`], in [`Squad::fight_names`]'s order.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    pub used: [u32; WHYS],
}

impl Bot {
    /// The last of the Ground Slam, the Sleep Dart and the Giant Potion
    /// this bot used in this life, and why ([`Used`]).
    pub fn fight_used(&self) -> Option<Used> {
        self.black.fight.last
    }
}

impl Squad {
    /// What they have done in this part so far ([`Counts`]).
    pub fn fight_tally(&self) -> Counts {
        self.black_tally.fight
    }

    /// The cases [`Counts::used`] and [`Used::why`] count by, in their
    /// order: which of the three each is a case of, its name, and whether
    /// it is one Hajun named on 2026-12-14.
    pub fn fight_names() -> [(Utility, &'static str, bool); WHYS] {
        Why::ALL.map(|why| (why.kind(), why.name(), why.his()))
    }

    /// The bot has used one of the three, for `why`, at whoever is in
    /// `on`: counted, and kept as its last.
    pub(super) fn fight_used(&mut self, bot: &mut Bot, why: Why, now: f32, on: Option<usize>, other: Option<usize>) {
        self.black_tally.fight.used[why as usize] += 1;
        bot.black.fight.last = Some(Used {
            kind: why.kind(),
            why: why as usize,
            at: now,
            on,
            other,
        });
    }

    /// The bot's own numbers for this part ([`Numbers`]), thrown the first
    /// time any is wanted in a life: only ever by one that holds one of the
    /// three, or is a giant, so that a game with none of them throws none
    /// of these dice.
    fn fight_numbers(&mut self, bot: &mut Bot) -> Numbers {
        if let Some(numbers) = bot.black.fight.numbers {
            return numbers;
        }
        let dice = &mut self.black_dice;
        let temper = bot.temper;
        let numbers = Numbers {
            pair_near: dice.around(PAIR_NEAR.0, PAIR_NEAR.1),
            room: dice.around(ROOM.0, ROOM.1),
            lead: dice.around(LEAD.0, LEAD.1),
            pad_near: dice.around(PAD_NEAR.0, PAD_NEAR.1),
            coming: dice.around(COMING.0, COMING.1),
            giant_reach: (dice.around(GIANT_REACH.0, GIANT_REACH.1) + 2.0 * (temper.pvp - 0.5)).clamp(GIANT_REACH.0, GIANT_REACH.1),
            giant_hale: dice.around(GIANT_HALE.0, GIANT_HALE.1) - 0.1 * (daring(temper.bold) - 0.5),
            invader_near: dice.around(INVADER_NEAR.0, INVADER_NEAR.1),
            defender_from: dice.around(DEFENDER_FROM.0, DEFENDER_FROM.1),
            bait_dead: dice.around(BAIT_DEAD.0, BAIT_DEAD.1) - 0.04 * (daring(temper.bold) - 0.5),
        };
        bot.black.fight.numbers = Some(numbers);
        numbers
    }

    /// How far off the nearest of another team is that the bot could get at
    /// on foot ([`GIANT_FOR_WHOM_IT_CAN_REACH`]): on its own piece of
    /// ground and within 3 m of its height; with the switch off, the
    /// nearest of all, as [`Facts::nearest`] has it.
    pub(super) fn nearest_at_hand(&self, bot: &Bot, view: &View, facts: &Facts) -> f32 {
        if !GIANT_FOR_WHOM_IT_CAN_REACH {
            return facts.nearest;
        }
        let here = bot.body.at;
        facts
            .foes
            .iter()
            .filter(|(_, at)| (at.y - here.y).abs() < 3.0 && view.nav.connected(here.xz(), at.xz()))
            .map(|(_, at)| at.xz().distance(here.xz()))
            .fold(f32::INFINITY, f32::min)
    }

    /// Whether whoever is in `seat`, now `at`, is coming at `to`: going
    /// toward it faster than a walk, as the bot's track of them has it.
    /// Not known to be, for someone not seen moving.
    fn coming_at(&self, seat: usize, at: Vec2, to: Vec2) -> bool {
        self.tracks
            .get(seat)
            .filter(|track| track.known)
            .is_some_and(|track| track.velocity.dot((to - at).normalize_or_zero()) > 2.0)
    }

    /// Whether whoever is in `foe`, now `there`, is after the bot: near it
    /// and not going away from it, as its track of them has it (one not
    /// seen moving is taken to be).
    pub(super) fn after_it(&self, bot: &Bot, foe: usize, there: Vec2) -> bool {
        let here = bot.body.at.xz();
        let away = there.distance(here);
        let going_off = self
            .tracks
            .get(foe)
            .filter(|track| track.known)
            .is_some_and(|track| track.velocity.dot((here - there).normalize_or_zero()) < -1.0);
        away < 10.0 && !going_off
    }

    /// Whether the slow layer keeps the bot in the fight it is in rather
    /// than off to get its health back ([`Squad::think`]'s `stays`, beside
    /// a fight it is winning and an anchor it is finishing): having turned
    /// on whoever was after it with a slam, for a while, while they are
    /// alive and near; having put one of two to sleep, while the other is
    /// alive and near and the sleep lasts. Its own health low enough sends
    /// it off all the same (`think` has it so).
    pub(in crate::bots) fn fight_stays(&self, bot: &Bot, view: &View) -> bool {
        let now = view.elapsed;
        let here = bot.body.at.xz();
        let near = |who: usize| view.seats.get(who).is_some_and(|seen| seen.alive && seen.in_play && seen.at.xz().distance(here) < 14.0);
        bot.black.fight.turned.is_some_and(|(who, until)| now < until && near(who))
            || bot.black.fight.pair.is_some_and(|(sleeper, other, until)| now < until && near(other) && view.seats[sleeper].alive)
    }

    /// How readily the bot slams whoever is in `foe`, now `at`, the one
    /// person of another team where the slam would come down, and which
    /// case of Hajun's that is (each a rate, so often a second):
    ///
    /// * **a bait** (Hajun: "use like a bait like run away and then turn
    ///   back and then use it at the chaser and kill them"): getting away
    ///   with them after it and near, readier the more of its health it has
    ///   left; with others after it too, or all but dead, only as a slip, a
    ///   poor player's;
    /// * **a raid** (Hajun: "or to engage in a raid"): on a raid, near the
    ///   island it raids, at whoever stands on it or by its anchor, the
    ///   bolder and the keener on a fight or on the anchor the readier;
    /// * **engaging** (Hajun: "use to engage in a fight"): going at them,
    ///   one alone, before it is on them, the opener, by how much of a
    ///   fighter it is and not by that alone;
    /// * and one alone otherwise, as the first session had it: a fighter's
    ///   now and then, the more the more hurt they are and with its
    ///   teammate by.
    ///
    /// Hurt itself, it goes in among them only as a slip (but for a bait,
    /// above). Its numbers mine.
    pub(super) fn slam_one(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves, foe: usize, at: Vec3) -> (f32, Why) {
        let here = bot.body.at.xz();
        let there = at.xz();
        let away = there.distance(here);
        let temper = bot.temper;
        let me = view.seats[bot.seat].health;
        let them = view.seats[foe].health;
        let hurt = if me < nerves.shy { slip(bot.competence) } else { 1.0 };
        if SLAM_AS_A_BAIT && bot.goal == Goal::Retreat && self.after_it(bot, foe, there) {
            let others = facts
                .foes
                .iter()
                .filter(|&&(other, at)| other != foe && at.xz().distance(here) < 12.0 && view.seats.get(other).is_some_and(|seen| !seen.flat))
                .count();
            // (And the readier the more hurt they are: it turns on them to
            // kill them.)
            let keen = 9.0 * (0.35 + 0.65 * temper.pvp.max(temper.wits)) * (me / 0.4).clamp(0.3, 1.4) * ((1.2 - them) / 0.6).clamp(0.35, 1.2);
            // (All but dead, or with more after it than the one, a slip.)
            let sound = others == 0 && me > self.fight_numbers(bot).bait_dead;
            return (keen * if sound { 1.0 } else { 0.3 * slip(bot.competence) }, Why::Bait);
        }
        let backed = facts.mate.is_some_and(|(_, mate)| mate.xz().distance(there) < 8.0);
        let worn = (1.5 - them).max(0.5);
        if SLAM_ON_A_RAID && let Goal::Raid(victim) = bot.goal {
            let layout = view.nav.layout();
            let victim = usize::from(victim) % ARENA_TEAMS;
            let island = Some(Region::Team(victim as u8));
            let theirs = view.nav.grid().region(there) == island || there.distance(layout.anchors[victim]) < 8.0;
            let near = view.nav.grid().region(here) == island || here.distance(layout.islands[victim]) < layout.island_radius + 16.0;
            if theirs && near {
                let keen = 2.2 * (0.4 + 0.6 * daring(temper.bold)) * (0.5 + 0.5 * temper.pvp.max(temper.zeal)) * if backed { 1.3 } else { 1.0 };
                return (keen * hurt, Why::Raid);
            }
        }
        let going_at = bot.foe == Some(foe) || (matches!(bot.goal, Goal::Defend | Goal::Guard | Goal::Hunt) && away <= facts.nearest + 0.1);
        if SLAM_ENGAGES && going_at && away > REACH + 0.8 {
            let keen = 0.9 * (0.3 + 0.7 * temper.pvp) * (0.6 + 0.4 * daring(temper.bold)) * worn.clamp(0.7, 1.2) * if backed { 1.3 } else { 1.0 };
            return (keen * hurt, Why::Engage);
        }
        let keen = 0.25 * (0.2 + 0.8 * temper.pvp) * worn * if backed { 1.5 } else { 1.0 };
        (keen * hurt, Why::Engage)
    }

    /// How much of its rate a slam at whoever is in `foe`, coming down
    /// `secs` from now, keeps for how sure the bot can be of finding them
    /// where it foresees them ([`SLAM_WHEN_SURE`]): all of it for someone
    /// standing or going straight, less the faster and the more they turn,
    /// so that a good player waits for its moment; a poor one slams all the
    /// same. Mine.
    pub(super) fn slam_sure(&self, bot: &Bot, foe: usize, secs: f32) -> f32 {
        if !SLAM_WHEN_SURE {
            return 1.0;
        }
        let Some(track) = self.tracks.get(foe).filter(|track| track.known) else {
            return 1.0;
        };
        // (How far off where it reckons them to be they may be by then:
        // the further the faster they go and the more they turn, a body in
        // a fight weaving as it goes.)
        let off = track.velocity.length() * secs * (WEAVE + (track.turning.abs() * secs).min(1.0));
        let sure = ((SLAM_RADIUS - 0.45) / off.max(1e-3)).min(1.0).powi(2);
        sure.powf(0.6 + 0.9 * bot.competence.clamp(0.0, 1.0))
    }

    /// How much of its rate a slam at whoever is in `foe`, now `at`, keeps
    /// for their being someone else's to finish ([`SLAM_WHEN_SURE`]): none
    /// but a slip's, a poor player's, for one with less health than the bot
    /// would finish (its own number, [`Nerves`]) and its teammate on them,
    /// who will be dead before it comes down. Mine.
    pub(super) fn slam_not_theirs(&self, bot: &Bot, view: &View, facts: &Facts, nerves: &Nerves, foe: usize, at: Vec3) -> f32 {
        let finished = view.seats[foe].health < nerves.finish && facts.mate.is_some_and(|(_, mate)| mate.xz().distance(at.xz()) < REACH + BODY + 0.5);
        if SLAM_WHEN_SURE && finished { slip(bot.competence) } else { 1.0 }
    }

    /// The bot has slammed whoever was after it (a bait), to come down in
    /// `secs`: it stays in the fight with them for a while after
    /// ([`TURNED`], [`Squad::fight_stays`]), on them before anyone else
    /// while they lie flat, and stays over them there rather than making up
    /// its mind again to leave them (`Squad::foe`'s prey, `mind_downed`).
    pub(super) fn turned_on(&mut self, bot: &mut Bot, foe: usize, now: f32, secs: f32) {
        let until = now + secs + self.black_dice.around(TURNED.0, TURNED.1) * (0.8 + 0.2 * daring(bot.temper.bold));
        bot.black.fight.turned = Some((foe, until));
        bot.prey = Some(foe);
        bot.downed = Some((foe, None));
        bot.think_at = bot.think_at.min(now);
    }

    /// Whether the bot would follow up on whoever is in `other`, asleep,
    /// with a punch toward the void ([`DART_FOLLOW_UP`]): one it put to
    /// sleep itself a moment ago, lying out on a bridge, or where a punch
    /// from some place round them that it can walk to throws them off the
    /// land ([`by_the_void`]). Whether it does is thrown
    /// (`Squad::mind_others`, [`FOLLOW_UP_SPARES`]).
    pub(super) fn follows_up(&self, bot: &Bot, view: &View, other: usize) -> bool {
        use crate::bridge_wars::black::dart::{DART_RANGE, DART_SPEED};
        if !DART_FOLLOW_UP || !crate::bridge_wars::Down::Asleep.knocked() {
            return false;
        }
        let now = view.elapsed;
        let darted = bot
            .black
            .fight
            .last
            .is_some_and(|used| used.kind == Utility::Dart && used.on == Some(other) && now - used.at < DART_RANGE / DART_SPEED + 1.0);
        darted && by_the_void(view.nav, bot.body.at.xz(), view.seats[other].at.xz())
    }

    /// The bot follows up on whoever it put to sleep in `other`
    /// ([`DART_FOLLOW_UP`]): on them before anyone else while they sleep,
    /// and over them rather than making up its mind again to leave them,
    /// as on one it slammed as a bait (`Squad::foe`'s prey,
    /// `mind_downed`); where it stands to punch is where its punch throws
    /// them off, if there is such a place (`Squad::spot`).
    pub(super) fn follow_up(&mut self, bot: &mut Bot, other: usize, now: f32) {
        bot.prey = Some(other);
        bot.downed = Some((other, None));
        bot.think_at = bot.think_at.min(now);
    }

    /// The anchor the bot is on a raid for, while one of its defenders put
    /// to sleep would be a way to it ([`DART_THE_DEFENDER`]): on their
    /// island there for the anchor, or on its way in, all but ashore, with
    /// anchors fair game to it.
    pub(super) fn dart_for_anchor(&mut self, bot: &mut Bot, view: &View) -> Option<Vec2> {
        if !DART_THE_DEFENDER {
            return None;
        }
        let Goal::Raid(victim) = bot.goal else {
            return None;
        };
        let victim = usize::from(victim) % ARENA_TEAMS;
        let layout = view.nav.layout();
        let here = bot.body.at.xz();
        // (Ashore, there for the anchor itself, not by it for a teammate
        // at it; on its way in, all but ashore, so that it is at the anchor
        // while they sleep. Mine.)
        let for_it = if bot.raiding_since.is_some() {
            bot.aim == Aim::Anchor
        } else {
            view.elapsed >= bot.anchors_from && here.distance(layout.islands[victim]) < layout.island_radius + self.fight_numbers(bot).defender_from
        };
        (for_it && view.anchors[victim] > 0.0).then_some(layout.anchors[victim])
    }

    /// One against two ([`DART_ONE_OF_TWO`]): two of another team near it,
    /// both up, and its teammate not, nor getting away: which of them to
    /// put to sleep, and the other, whom it fights. The one it is not
    /// fighting sleeps; fighting neither, the healthier.
    pub(super) fn one_of_two(&mut self, bot: &mut Bot, view: &View, facts: &Facts) -> Option<(usize, usize)> {
        if !DART_ONE_OF_TWO || bot.goal == Goal::Retreat {
            return None;
        }
        let here = bot.body.at.xz();
        let up = |other: usize| view.seats.get(other).is_some_and(|seen| !seen.flat);
        let two = facts.foes.iter().filter(|&&(other, at)| at.xz().distance(here) < PAIR_NEAR.1 && up(other)).count();
        if two != 2 {
            return None;
        }
        let near = self.fight_numbers(bot).pair_near;
        let two: Vec<usize> = facts.foes.iter().filter(|&&(other, at)| at.xz().distance(here) < near && up(other)).map(|&(other, _)| other).collect();
        if two.len() != 2 || facts.mate.is_some_and(|(_, mate)| mate.xz().distance(here) < near) {
            return None;
        }
        let (a, b) = (two[0], two[1]);
        let sleeper = if bot.foe == Some(a) {
            b
        } else if bot.foe == Some(b) || view.seats[a].health >= view.seats[b].health {
            a
        } else {
            b
        };
        Some((sleeper, if sleeper == a { b } else { a }))
    }

    /// The bot has thrown a dart at whoever is in `foe` for `why`, to come
    /// to them in `secs`: a defender it leaves asleep while it hits their
    /// anchor, and one of two it leaves asleep while it fights the other,
    /// until the sleep is nearly out (`Mind::spares`, made up here rather
    /// than thrown as it would be for someone it came upon asleep).
    pub(super) fn darted(&mut self, bot: &mut Bot, foe: usize, other: Option<usize>, why: Why, now: f32, secs: f32) {
        use crate::bridge_wars::black::dart::DART_SLEEP;
        let until = match why {
            Why::Defender => now + secs + DART_SLEEP + 0.3,
            // (Darted for the fireball after it, since 2026-12-16: not
            // woken by a blow of its own before the ball comes.)
            Why::Strand | Why::ForAStick => now + secs + DART_SLEEP + 0.3,
            Why::Pair => now + secs + DART_SLEEP - self.black_dice.around(PAIR_SPARES.0, PAIR_SPARES.1),
            _ => return,
        };
        bot.black.sleepers.retain(|&(seat, ..)| seat != foe);
        bot.black.sleepers.push((foe, true, until));
        // (Its mind on their anchor through the sleep, unless it is a poor
        // player who forgets: half of the worst do. Mine.)
        if why == Why::Defender && DART_THEN_THE_ANCHOR && self.black_dice.roll() >= 0.5 * slip(bot.competence) {
            bot.black.fight.for_anchor = Some((usize::from(arena_team(foe)) % ARENA_TEAMS, until));
        }
        if let (Why::Pair, Some(other)) = (why, other) {
            bot.black.fight.pair = Some((foe, other, until));
        }
    }

    /// The bot put a defender of their anchor to sleep on its way in
    /// ([`DART_THEN_THE_ANCHOR`]): ashore on their island, on that raid, it
    /// is there for their anchor while they sleep, unless the anchor is
    /// broken or a teammate of its own is already at it (one at an anchor at
    /// a time, as ever), and then as it would be.
    pub(super) fn mind_darted(&mut self, bot: &mut Bot, view: &View) {
        let Some((victim, until)) = bot.black.fight.for_anchor else {
            return;
        };
        let raiding = bot.goal == Goal::Raid(victim as u8);
        if view.elapsed >= until || view.anchors[victim] <= 0.0 || !(raiding || bot.raiding_since.is_none()) {
            bot.black.fight.for_anchor = None;
            return;
        }
        let striker = self.strikers[victim].filter(|&striker| striker != bot.seat);
        if raiding && bot.raiding_since.is_some() && bot.aim != Aim::Anchor && striker.is_none() {
            bot.aim = Aim::Anchor;
        }
    }

    /// How readily the bot puts its Giant Potion to its mouth for one of
    /// the cases Hajun named, if one is the case (each a rate, so often a
    /// second; never getting away, and only with room to drink: everyone of
    /// another team further off than it wants, or at least further than it
    /// would drink at anyway and not coming at it):
    ///
    /// * **at home against an invader** (Hajun: "when ur defending ur
    ///   anchor from an invader"): on its island or by its anchor, someone
    ///   of another team on its island or at its anchor;
    /// * **holding the middle's amethyst** (Hajun: "when ur trying to
    ///   defend ur position near the center of the map to horde ur amethyst
    ///   gens"): by one of the middle's amethyst pads, whatever it is about
    ///   there but passing on a raid or laying a bridge, with someone by
    ///   the pad or coming at it;
    /// * **before a raid** (Hajun: "or right before u engage in a raid, safe
    ///   enough time and distance before engaging so u can drink it
    ///   safely"): on its way in, so soon before it comes ashore that its
    ///   ten seconds are mostly spent on their island ([`Numbers::lead`]),
    ///   and not from its own island's end of a long bridge.
    ///
    /// Numbers mine.
    pub(super) fn giant_case(&mut self, bot: &mut Bot, view: &View, facts: &Facts, nerves: &Nerves) -> Option<(f32, Why)> {
        if bot.goal == Goal::Retreat || !(GIANT_AT_HOME || GIANT_BY_THE_MIDDLE || GIANT_BEFORE_A_RAID) {
            return None;
        }
        let numbers = self.fight_numbers(bot);
        let nav = view.nav;
        let layout = nav.layout();
        let here = bot.body.at.xz();
        let room = facts.foes.iter().all(|&(other, at)| {
            let away = at.xz().distance(here);
            away > numbers.room || (away > nerves.sip && !self.coming_at(other, at.xz(), here))
        });
        if !room {
            return None;
        }
        let temper = bot.temper;
        let team = usize::from(arena_team(bot.seat)) % ARENA_TEAMS;
        if GIANT_AT_HOME {
            let home = Some(Region::Team(team as u8));
            let anchor = layout.anchors[team];
            let at_home = nav.grid().region(here) == home || here.distance(anchor) < 22.0;
            // (One there to stay, standing or coming in, toward its anchor
            // or toward it, not one passing over or on their way off it, a
            // raider with what it came for: a giant would not catch them.
            // Mine.)
            let invaded = facts.foes.iter().any(|&(other, at)| {
                let there = at.xz();
                let on_it = (nav.grid().region(there) == home && !nav.on_plank(there) && at.y > -1.0) || there.distance(anchor) < 10.0;
                let staying = self.speed_of(other) < 2.0 || self.coming_at(other, there, anchor) || self.coming_at(other, there, here);
                on_it && staying
            });
            if at_home && invaded && self.nearest_at_hand(bot, view, facts) < numbers.invader_near {
                return Some((INVADED * (0.5 + 0.5 * daring(temper.bold)) * (0.7 + 0.3 * temper.wits), Why::Invaded));
            }
        }
        if GIANT_BY_THE_MIDDLE {
            // (The pads of the middle: on the town's map the five round the
            // void and on the island in it, on Mars the one under the dome,
            // not those on the landings before the teams' islands.)
            for &pad in layout.amethyst_pads.iter().filter(|pad| of_the_middle(layout, **pad)) {
                // (Holding its place there, whatever it is about there but
                // passing by on a raid or laying a bridge.)
                let by_it = here.distance(pad) < numbers.pad_near + 8.0 && !matches!(bot.goal, Goal::Raid(_) | Goal::Lay(..));
                let coming = facts.foes.iter().any(|&(other, at)| {
                    let away = at.xz().distance(pad);
                    let at_hand = !GIANT_FOR_WHOM_IT_CAN_REACH || nav.connected(here, at.xz());
                    at_hand && away < numbers.coming && (away < numbers.pad_near + 2.0 || self.coming_at(other, at.xz(), pad))
                });
                if by_it && coming {
                    return Some((6.0 * (0.4 + 0.6 * daring(temper.bold)) * (0.6 + 0.4 * temper.wits), Why::Hold));
                }
            }
        }
        if GIANT_BEFORE_A_RAID
            && let Goal::Raid(victim) = bot.goal
            && bot.raiding_since.is_none()
        {
            let victim = usize::from(victim) % ARENA_TEAMS;
            let shore = here.distance(layout.islands[victim]) - layout.island_radius;
            // (Drinking, it goes at half its pace for the drink's 1.6 s,
            // and as a giant at four fifths of it.)
            let drinking = DRINK_SECS * RUN_SPEED * DRINK_SLOW;
            let ashore_in = if shore <= drinking { shore / (RUN_SPEED * DRINK_SLOW) } else { DRINK_SECS + (shore - drinking) / (RUN_SPEED * crate::bridge_wars::black::giant::GIANT_PACE) };
            if shore > 1.0 && ashore_in < numbers.lead {
                return Some((3.0 * (0.4 + 0.6 * daring(temper.bold)), Why::Before));
            }
        }
        None
    }

    /// What this part would have `bot` do, offered to its slow layer with
    /// everything else it might ([`Squad::think`]):
    ///
    /// * having turned on whoever was after it, or put one of two to sleep,
    ///   **the fight it is in** ([`Squad::fight_stays`]): after them, over
    ///   whatever else it was about;
    /// * **a giant goes at whoever of another team is near**
    ///   ([`GIANT_GOES_AT_THEM`]), as near as its own reach ([`GIANT_REACH`])
    ///   and while it is as whole as it wants to be
    ///   ([`GIANT_HALE`]), each thrown a life, its ten seconds being for
    ///   that, unless it is on a raid (where it goes at what it came for) or
    ///   getting away: at home too, after whoever has come onto its island
    ///   rather than waiting at its anchor for them.
    ///
    /// And one of two that it left asleep it leaves be no longer once the
    /// other is dealt with (dead, down or gone): "the sleeper left be until
    /// the other is dealt with or the sleep is nearly out" (the brief).
    /// Nothing is thrown for any of it but a giant's own numbers, the first
    /// time it is one in a life.
    pub(in crate::bots) fn fight_offers(&mut self, bot: &mut Bot, view: &View, offers: &mut Vec<(f32, Goal)>) {
        let now = view.elapsed;
        let here = bot.body.at.xz();
        if let Some((sleeper, other, until)) = bot.black.fight.pair
            && now < until
        {
            let seen = view.seats[other];
            if !seen.alive || seen.flat || seen.at.xz().distance(here) > 14.0 {
                bot.black.sleepers.retain(|&(seat, ..)| seat != sleeper);
                bot.black.fight.pair = None;
            }
        }
        if self.fight_stays(bot, view) {
            offers.push((0.96, Goal::Hunt));
            return;
        }
        if !GIANT_GOES_AT_THEM || !view.outfits.kit(bot.seat).giant(now) || matches!(bot.goal, Goal::Raid(_) | Goal::Retreat) {
            return;
        }
        let nav = view.nav;
        let me = view.seats[bot.seat];
        // (How far it goes, and how whole it must be, its own: thrown a
        // life, since the check of 2026-12-14.)
        let numbers = self.fight_numbers(bot);
        let someone = view.seats.iter().enumerate().take(ARENA_SEATS).any(|(other, seen)| {
            other != bot.seat
                && seen.alive
                && seen.in_play
                && !seen.unseen
                && arena_team(other) != arena_team(bot.seat)
                && seen.at.xz().distance(here) < numbers.giant_reach
                && (seen.at.y - bot.body.at.y).abs() < 3.0
                && nav.connected(here, seen.at.xz())
        });
        if someone && me.health > numbers.giant_hale {
            offers.push((0.97, Goal::Hunt));
        }
    }
}
