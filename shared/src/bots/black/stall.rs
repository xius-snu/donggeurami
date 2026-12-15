//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is buying at the Black Market's stall: what one of the computer's players means to buy there, how much and when
//! (`docs/bridge-wars.md`, the entry of that day). Whatever this part adds
//! to the brain is here: its numbers, its helpers, and what a bot keeps in
//! mind for it ([`State`]).
//!
//! Hajun, 2026-12-14: "and also make them buy black market items (right
//! now they rarely do)"; and of Mars, "use the blackmarket shop and use
//! their amethyst/sapphire a bit more".

#[allow(unused_imports)]
use super::super::*;
#[allow(unused_imports)]
use super::*;

/// Whether more lives mean to buy something at the stall, and more of it
/// ([`Squad::wish`]): on. Off, as it was thrown on 2026-12-14's base (0.5
/// to 2.5 buttons, and a leaning of a third mostly nothing).
pub(super) const WISHES_MORE: bool = true;

/// Whether one with amethyst to spare and nothing left it means to buy at
/// the stall thinks again of what it sells ([`Squad::think_again`]): on.
pub(super) const THINKS_AGAIN: bool = true;

/// Whether what it keeps back for the Aura Sword bites the less the more
/// amethyst there is about ([`keeps_now`]): on. Off, it keeps all of what
/// it threw.
pub(super) const KEEPS_LESS_WITH_PLENTY: bool = true;

/// Whether it goes to the stall from further off than near it, whatever
/// it is about, when it can pay, the keener the longer it has held the
/// price ([`Squad::black_offers`]): on. Off, only from near it, or as one
/// out for amethyst anyway, as before.
pub(super) const FROM_FURTHER: bool = true;

/// Whether amethyst the bot holds for what it means to buy at the stall
/// (and has a way to) is kept from the red stand's things bought with it,
/// in most lives ([`Squad::stall_reserve`]): on. Off, the red stand had it
/// first whenever it was at its stand, as it was until 2026-12-14, and the
/// stall seldom saw any.
pub(super) const HOLDS_FOR_THE_STALL: bool = true;

/// How much of the Aura Sword's price a life keeps back from the stall,
/// as a share of it, thrown between these and held to nothing and all
/// ([`Squad::wish`]): about a sixth of lives the whole price, two in five
/// none, the rest some of it.
/// (-0.6 to 1.6 until 2026-12-14, Hajun: "make them buy black market items
/// (right now they rarely do)".) Mine.
pub(super) const SAVES: (f32, f32) = if WISHES_MORE { (-1.0, 1.4) } else { (-0.6, 1.6) };

/// How likely a life is to hold its amethyst for the stall so, the better
/// it plays the likelier ([`Squad::stall_reserve`]). Mine.
const HOLDS: (f32, f32) = (0.75, 0.97);

/// Whether a bot counts the stall within reach with a jump on the way,
/// as it does its own stands ([`Squad::black_stand`]): on. Off, only over
/// land and planks, as until 2026-12-14.
pub(super) const BY_A_JUMP: bool = true;

/// How long a bot with amethyst to spare and nothing it means to buy at
/// the stall goes before it thinks again of what the stall sells, in
/// seconds: thrown about these each time, shorter the more it has to spare
/// ([`Squad::think_again`]). Mine.
const AGAIN_AFTER: (f32, f32) = (10.0, 60.0);

/// How many times a life it thinks again at the most. Mine: with five
/// buttons, a few.
const AGAIN_MOST: u8 = 3;

/// Whether, as it grows rich in amethyst, a bot keeps one more of its
/// buttons free of the red stand's things for what the stall sells, to
/// think again of ([`keeps_a_button`]): on. The brief's "more buttons are
/// kept for stall things as it grows rich".
pub(super) const RICHER_KEEPS: bool = true;

/// How much amethyst over what it keeps back for the Aura Sword makes a
/// bot rich so, thrown about these once a life ([`keeps_a_button`]). Mine.
pub(super) const RICH: (f32, f32) = (4.0, 9.0);

/// How much amethyst about (its own, half its teammate's, and what lies on
/// the five pads) takes all the bite out of what it keeps back for the Aura
/// Sword, over the sword's four: thrown about these once a life
/// ([`keeps_now`]). Mine.
pub(super) const PLENTY: (f32, f32) = (4.0, 10.0);

/// How long a bot that can pay for something it means to buy at the stall
/// holds off before it is as keen to go there from far off as it gets, in
/// seconds, thrown about these each time it comes to; and how much keener
/// that is at the most. Mine.
const STALL_PATIENCE: (f32, f32) = (10.0, 60.0);
const STALL_URGE: f32 = 0.22;

/// What the stall is paid in: skulls since 2026-12-15 (Hajun's:
/// `bridge_wars::black::skulls`), amethyst with that off. What follows
/// goes by it: what the bot holds to spend there, and whether it keeps
/// anything of it back for the Aura Sword (amethyst alone; skulls buy
/// nothing at the red stand).
pub(super) fn paid_in() -> Item {
    if crate::bridge_wars::black::skulls::SKULLS { Item::Skull } else { Item::Amethyst }
}

/// How much of what the stall is paid in ([`paid_in`]) the bot holds over
/// what it keeps back for the Aura Sword ([`keeps_now`]): in halves of a
/// skull, or in amethyst.
pub(super) fn spare(bot: &Bot, view: &View) -> u16 {
    let held = view.purses.get(bot.seat).map_or(0, |purse| purse[paid_in().index()]);
    held.saturating_sub(keeps_now(bot, view))
}

/// How much of what the stall is paid in makes the bot rich, out of what
/// it threw in amethyst ([`RICH`]): as much in amethyst, and in skulls half
/// as many whole ones (mine: a game pays a person some five skulls,
/// where the pads give a team dozens of amethyst), counted in halves.
fn rich_in_its_coin(rich: f32) -> f32 {
    if paid_in() == Item::Skull { rich * 0.5 * f32::from(crate::bridge_wars::black::skulls::HALVES) } else { rich }
}

/// What a bot keeps in mind for this part.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    /// When it thinks again of what the stall sells, once it has amethyst
    /// to spare and nothing it means to buy there; and how many times it
    /// has this life.
    again_at: Option<f32>,
    again: u8,
    /// How much amethyst about takes the bite out of what it keeps back
    /// for the sword ([`PLENTY`]), thrown with its wish.
    pub(super) plenty: Option<f32>,
    /// Since when it has been able to pay for something it means to buy at
    /// the stall, and how long it holds off ([`STALL_PATIENCE`]).
    since: Option<(f32, f32)>,
    /// Whether this life holds amethyst for the stall from the red stand
    /// ([`HOLDS`]), thrown with its wish.
    pub(super) holds: bool,
    /// How much amethyst to spare makes it rich ([`RICH`]), thrown with its
    /// wish.
    pub(super) rich: Option<f32>,
}

/// How many buttons a bot that plays as well as `competence` means to keep
/// for the stall this life, out of `thrown` from 0 to 1, and how likely it
/// is to mean to buy one of what it sells it leans to by `leaning`
/// ([`Squad::wish`]). Since 2026-12-14 (Hajun: "and also make them buy
/// black market items (right now they rarely do)"): one to three buttons,
/// none in one life in ten of a middling player's and one in five of the
/// worst's, where it was 0.5 to 2.5 thrown, a quarter and two in five of
/// their lives none; and a leaning of a third taken five times in six,
/// where it was a half. Mine.
pub(super) fn wished_buttons(thrown: f32, competence: f32) -> usize {
    if WISHES_MORE {
        ((0.75 + 2.5 * thrown) * (0.8 + 0.4 * competence)) as usize
    } else {
        ((0.5 + 2.0 * thrown) * (0.75 + 0.5 * competence)) as usize
    }
}

/// How likely a bot leaning so to one of what the stall sells means to buy
/// it, once it has come up ([`wished_buttons`]).
pub(super) fn takes_up(leaning: f32) -> f32 {
    if WISHES_MORE { (0.3 + leaning * 1.6).min(0.97) } else { (leaning * 1.6).min(0.95) }
}

/// How much amethyst the bot keeps back from the stall for the Aura Sword
/// this moment: none with the sword; what it threw ([`Squad::wish`]) the
/// less, the more amethyst there is about it over the sword's four (its
/// own, half its teammate's, and what lies on the five pads; Hajun's brief:
/// "holding back for the Aura Sword bites less the more amethyst there is
/// about"), none with [`PLENTY`] over.
pub(super) fn keeps_now(bot: &Bot, view: &View) -> u16 {
    let kit = view.outfits.kit(bot.seat);
    // (Nothing with the stall paid in skulls, since 2026-12-15: the
    // sword and the stall no longer share a purse.)
    if kit.sword >= 3 || paid_in() != Item::Amethyst {
        return 0;
    }
    let keeps = bot.black.keeps;
    if !KEEPS_LESS_WITH_PLENTY || keeps == 0 {
        return keeps;
    }
    let held = |seat: usize| f32::from(view.purses.get(seat).map_or(0, |purse| purse[Item::Amethyst.index()]));
    let lying: usize = (0..=MIDDLE_PAD).map(|pad| view.mint.held(FIRST_AMETHYST + pad)).sum();
    let about = held(bot.seat) + 0.5 * held(mate_of(bot.seat)) + lying as f32;
    let plenty = bot.black.stall.plenty.unwrap_or((PLENTY.0 + PLENTY.1) / 2.0);
    let bite = 1.0 - ((about - 4.0).max(0.0) / plenty).min(1.0);
    (f32::from(keeps) * bite).round() as u16
}

/// Whether the bot keeps one more button free for what the stall sells
/// than what it means to buy there: while it is rich in amethyst over what
/// it keeps back for the Aura Sword ([`RICH`]), has thought again fewer
/// times than it may ([`AGAIN_MOST`]), and the stall sells something it
/// leans to that is on none of its buttons. Never with no stall this game.
pub(super) fn keeps_a_button(bot: &Bot, view: &View) -> bool {
    let Some(stock) = view.stock else {
        return false;
    };
    let Some(rich) = bot.black.stall.rich else {
        return false;
    };
    if !RICHER_KEEPS || !THINKS_AGAIN || bot.black.stall.again >= AGAIN_MOST {
        return false;
    }
    let kit = view.outfits.kit(bot.seat);
    let spare = f32::from(spare(bot, view));
    let leanings = &bot.persona.carries[9..];
    spare >= rich_in_its_coin(rich)
        && stock
            .iter()
            .any(|kind| joined(*kind) && *kind != Utility::LuckyBox && leanings[place(*kind)] > 0.0 && kit.slot_of(*kind).is_none())
}

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// ([`Squad::stall_tally`]): counts the brain alone can make (why it did a
/// thing), the game's own tally having the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// Times a bot thought with something it means to buy at the stall
    /// and the amethyst for it: with no way to the stall; and with one,
    /// near it, out for amethyst anyway, and from further off.
    pub cut_off: u32,
    pub near: u32,
    pub out: u32,
    pub further: u32,
    /// Times a bot thought keeping amethyst from the red stand for the
    /// stall ([`Squad::stall_reserve`]).
    pub reserved: u32,
    /// Times a bot thought again of what the stall sells
    /// ([`Squad::think_again`]).
    pub again: u32,
}

impl Squad {
    /// What they have done in this part so far ([`Counts`]).
    pub fn stall_tally(&self) -> Counts {
        self.black_tally.stall
    }

    /// How many of what the bot means to buy at the stall its purse would
    /// buy there one after another, each paid for out of what the last
    /// left and what it keeps back for the Aura Sword kept: for counting
    /// its visits to the stall (`purse::Squad::purse_note`). No dice.
    pub(in crate::bots) fn stall_could(bot: &Bot, view: &View) -> u8 {
        let Some(stock) = view.stock else {
            return 0;
        };
        let seat = bot.seat;
        let mut purse = view.purses.get(seat).copied().unwrap_or_default();
        let mut kit = view.outfits.kit(seat);
        let team = view.outfits.team(seat);
        let keeps = keeps_now(bot, view);
        let mut count = 0u8;
        for &(kind, many) in &bot.black.wish {
            if !stock.contains(&kind) {
                continue;
            }
            loop {
                let had = kit.held(kind) + if kind == Utility::LuckyBox { bot.black.opened } else { 0 };
                let Some((item, cost)) = price(Ware::Utility(kind), &kit, &team) else {
                    break;
                };
                let keeps = if item == Item::Amethyst { keeps } else { 0 };
                if had >= many || purse[item.index()] < cost.saturating_add(keeps) {
                    break;
                }
                purse[item.index()] -= cost;
                kit = kit.holding(kind, kit.held(kind).saturating_add(1));
                count += 1;
            }
        }
        count
    }

    /// One with amethyst to spare over what it keeps back and nothing left
    /// it means to buy at the stall thinks again of what the stall sells,
    /// after a while thrown each time ([`AGAIN_AFTER`]), sooner the more it
    /// has to spare, a few times a life at the most ([`AGAIN_MOST`]): one
    /// more of what it sells it leans to, the likelier the more it leans, onto a
    /// button it has free, or one more of a kind it means to buy already
    /// that stacks. Never one it leans to not at all. The brief's "one with
    /// amethyst to spare and nothing it means to buy thinks again (thrown,
    /// not at once)". Its own dice, the stall's ([`Squad::black_dice`]).
    pub(in crate::bots) fn think_again(&mut self, bot: &mut Bot, view: &View) {
        let Some(stock) = view.stock else {
            return;
        };
        if !THINKS_AGAIN || !bot.black.wished || self.shuns_the_stall || !BUYS_AT_THE_STALL || bot.black.stall.again >= AGAIN_MOST {
            return;
        }
        let now = view.elapsed;
        let seat = bot.seat;
        let kit = view.outfits.kit(seat);
        let team = view.outfits.team(seat);
        let spare = spare(bot, view);
        let leanings = &bot.persona.carries[9..];
        // What of what it sells it could take up: leaned to, joined, with
        // room for one more on its buttons.
        let open: Vec<(Utility, f32)> = stock
            .iter()
            .filter(|kind| joined(**kind) && **kind != Utility::LuckyBox)
            .map(|kind| (*kind, leanings[place(*kind)]))
            .filter(|(kind, leaning)| *leaning > 0.0 && price(Ware::Utility(*kind), &kit, &team).is_some_and(|(_, cost)| cost <= spare))
            .filter(|(kind, _)| {
                let many = bot.black.wish.iter().find(|(wished, _)| wished == kind).map_or(0, |(_, many)| *many);
                many < crate::bridge_wars::most_held(*kind).max(1) && kit.held(*kind) >= many && kit.slot_for(*kind).is_some()
            })
            .collect();
        if open.is_empty() || black_wants(bot, view) {
            bot.black.stall.again_at = None;
            return;
        }
        let dice = &mut self.black_dice;
        let at = *bot
            .black
            .stall
            .again_at
            .get_or_insert_with(|| now + dice.around(AGAIN_AFTER.0, AGAIN_AFTER.1) / (1.0 + 0.25 * f32::from(spare.min(8))));
        if now < at {
            return;
        }
        bot.black.stall.again_at = None;
        bot.black.stall.again += 1;
        self.black_tally.stall.again += 1;
        // (Its leanings weighed by the game as it stands, its bars thrown
        // again, and nothing the game rules out: since later on
        // 2026-12-15, `situations`.)
        self.throw_bars(bot);
        let read = self.reading(bot, view);
        let open: Vec<(Utility, f32)> = open
            .into_iter()
            .map(|(kind, leaning)| (kind, leaning * read.weight[place(kind)]))
            .filter(|(_, odds)| *odds > 0.0)
            .collect();
        if open.is_empty() {
            return;
        }
        let dice = &mut self.black_dice;
        let mut left = dice.roll() * open.iter().map(|(_, leaning)| leaning).sum::<f32>();
        let (kind, _) = *open
            .iter()
            .find(|(_, leaning)| {
                left -= leaning;
                left < 0.0
            })
            .unwrap_or(&open[open.len() - 1]);
        match bot.black.wish.iter_mut().find(|(wished, _)| *wished == kind) {
            Some((_, many)) => *many += 1,
            None => bot.black.wish.push((kind, 1)),
        }
        self.wished(bot, kind, read.why(kind));
    }

    /// How much keener the bot is to go to the stall from far off than it
    /// would be at once, having been able to pay for something it means to
    /// buy there: from nothing, to [`STALL_URGE`] after a patience thrown
    /// each time it comes to ([`STALL_PATIENCE`]), sooner the better it plays.
    /// Nothing with nothing it can pay for.
    pub(in crate::bots) fn stall_urge(&mut self, bot: &mut Bot, view: &View, can_pay: bool) -> f32 {
        if !can_pay || !FROM_FURTHER {
            bot.black.stall.since = None;
            return 0.0;
        }
        let now = view.elapsed;
        let competence = bot.competence.clamp(0.0, 1.0);
        let dice = &mut self.black_dice;
        let (since, patience) = *bot.black.stall.since.get_or_insert_with(|| (now, dice.around(STALL_PATIENCE.0, STALL_PATIENCE.1) * (1.25 - 0.5 * competence)));
        STALL_URGE * ((now - since) / patience.max(1.0)).clamp(0.0, 1.0)
    }

    /// How much of the amethyst the bot holds it keeps from the red stand's
    /// things for the stall this moment (from all of them but the Aura Sword
    /// and the Bridge Builder: `think`'s): the price of the first thing it
    /// means to buy there and does not yet hold, while it has a way to the
    /// stall, in a life that holds for it at all ([`HOLDS`], thrown with its
    /// wish); nothing otherwise. Never anything with no stall this game.
    /// Hajun, 2026-12-14: "and also make them buy black market items (right
    /// now they rarely do)": until then the red stand had all of it first
    /// whenever the bot was there.
    pub(in crate::bots) fn stall_reserve(&mut self, bot: &Bot, view: &View) -> u16 {
        let Some(stock) = view.stock else {
            return 0;
        };
        if !HOLDS_FOR_THE_STALL || !bot.black.stall.holds || self.shuns_the_stall {
            return 0;
        }
        let kit = view.outfits.kit(bot.seat);
        let team = view.outfits.team(bot.seat);
        let first = bot.black.wish.iter().find_map(|&(kind, many)| {
            let had = kit.held(kind) + if kind == Utility::LuckyBox { bot.black.opened } else { 0 };
            if !stock.contains(&kind) || had >= many {
                return None;
            }
            // (Only what the stall takes in amethyst is kept from the red
            // stand: with it paid in skulls, since 2026-12-15, nothing.)
            price(Ware::Utility(kind), &kit, &team).filter(|(item, _)| *item == Item::Amethyst).map(|(_, cost)| cost)
        });
        match first {
            Some(cost) if self.black_stand(view.nav, bot.body.at.xz()).is_some() => {
                self.black_tally.stall.reserved += 1;
                cost
            }
            _ => 0,
        }
    }

    /// Throws, with its wish, whether this life holds amethyst for the
    /// stall ([`Squad::stall_reserve`]).
    pub(in crate::bots) fn throw_holds(&mut self, bot: &mut Bot) {
        let likely = HOLDS.0 + (HOLDS.1 - HOLDS.0) * bot.competence.clamp(0.0, 1.0);
        bot.black.stall.holds = HOLDS_FOR_THE_STALL && self.black_dice.roll() < likely;
    }
}
