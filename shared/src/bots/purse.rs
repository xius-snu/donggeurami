//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is what they buy with the sapphire and the amethyst they come by, at their own stands and at the Black Market's stall
//! (`docs/bridge-wars.md`, the entry of that day). Whatever this part adds
//! to the brain is here: its numbers, its helpers, and what a bot keeps in
//! mind for it ([`State`]).
//!
//! Hajun, 2026-12-14: "use the sapphire/amethyst they get, even if its from
//! a kill, (right now they sometime dont even buy anything with the
//! amethyst or sapphire they got, and they could buy multiple if they have
//! enough and its directly useful to buy rather than saving up)".

#[allow(unused_imports)]
use super::*;
use crate::bridge_wars::{Shop, sold_at};

/// Whether a bot that holds the price of something it would buy, in
/// sapphire or amethyst, grows keener to go and buy it the longer it holds
/// it, from wherever it is with a stand to be got to ([`Squad::purse_urge`]):
/// on. Off, going to buy is scored as it was before 2026-12-14, 0.55 off its
/// island, and a bot out on its errands went on with them and died with
/// what it held (a death on the town's map held 0.63 sapphire and 0.95
/// amethyst over 100 games).
pub(super) const SPENDS_WHAT_IT_HOLDS: bool = true;

/// Whether a bot at a stand buys next what that stand sells of its list,
/// and is the keener to stay for it ([`pick`], [`STAY`]): on. Off, it goes
/// for the first thing on its list it can pay for wherever that is sold.
pub(super) const BUYS_ON_AT_THE_STAND: bool = true;

/// Whether a bot with amethyst to spare carries one more of what stacks of
/// the amethyst's things it carries, and a kind more of them it leans to
/// onto a free button ([`spare_amethyst`], `shopping`): on. Off, its
/// buttons are what it meant to carry as the life began and no more.
pub(super) const SPARE_AMETHYST_ON_BUTTONS: bool = true;

/// How near the place it stands to buy at a stand a bot counts itself at
/// that stand, for counting its visits ([`Visit`]) and for buying on there
/// ([`pick`]): a little over the 1.2 m it stops short of it to buy. Mine.
const AT_A_STAND: f32 = 1.6;

/// How long a bot goes on holding the price of something it would buy in
/// sapphire or amethyst before it is as keen to go and buy it as it gets,
/// in seconds: thrown about these each time it comes to hold one, shorter
/// the better it plays, longer the more it roams, and gone through the
/// faster the more it holds over the price ([`Squad::purse_urge`]). Mine: Hajun's "even if its from a
/// kill" is a bot out on a raid, which a player finishes before going home
/// to spend, but not for minutes.
const PATIENCE: (f32, f32) = (8.0, 50.0);

/// How much keener it is at the most, on the score of going to buy: from
/// 0.55, a stand to be got to off its island, to over a raid (0.6 to about
/// 0.85), the amethyst of a pad (about 0.6 to 0.75) and going out after
/// someone (0.8). Never over [`SPEND_MOST`]. Mine.
const URGE: f32 = 0.3;

/// How much keener a bot standing at a stand is to buy the next thing
/// there, over going on with its errands: Hajun's "they could buy multiple
/// if they have enough". Mine.
const STAY: f32 = 0.12;

/// The most going to buy is ever scored with the urge and the stay: under
/// seeing someone off its island (0.88), being called home to its anchor
/// (0.9) and getting away hurt (0.9, 0.95); and what is more pressing still
/// ([`PRESSING`]) takes the urge away altogether. Mine.
const SPEND_MOST: f32 = 0.87;

/// How near someone of another team may be for it to be in a fight, in
/// metres, where the urge to go and buy is a quarter of itself: Hajun's
/// part is "under whatever is more pressing (a fight, its island's
/// defence)". Mine.
const FIGHT_NEAR: f32 = 10.0;

/// What has a bot think of nothing else than it, and takes the urge to go
/// and buy away: someone on its island, its anchor called it home, someone
/// it keeps watch on, getting away hurt.
const PRESSING: [Goal; 3] = [Goal::Defend, Goal::Guard, Goal::Retreat];

/// What a bot keeps in mind for this part.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    /// The stay at a stand it is on, as it last thought ([`Visit`]).
    visit: Option<Visit>,
    /// Since when it has held the price of something it would buy that is
    /// paid for in sapphire or amethyst, as it last thought: for counting
    /// how long a bot goes on holding what it could spend.
    holding: Option<f32>,
    /// What it has counted of itself ([`Squad::purse_tally`]).
    told: Counts,
    /// Since when it has meant to go and buy something paid for in
    /// sapphire or amethyst, and how long it holds off this time
    /// ([`PATIENCE`]), thrown as it comes to.
    spell: Option<(f32, f32)>,
}

/// One stay of a bot at a stand, from the first time it thinks there to
/// the first time it thinks anywhere else: which stand, how many things it
/// would buy there its purse paid for as it came (the most it was seen to,
/// [`could_buy`]), and how many it bought.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Visit {
    shop: Shop,
    could: u8,
    bought: u8,
}

impl State {
    /// As the bot dies, `now` seconds into the fight: what of this is
    /// forgotten with that life ([`Squad::died`]).
    pub(super) fn died(&mut self, now: f32) {
        self.leave(now);
        self.lapse(now, Lapse::Died);
        self.spell = None;
    }

    /// Its stay at a stand is over, if it was on one: counted.
    fn leave(&mut self, _now: f32) {
        let Some(visit) = self.visit.take() else {
            return;
        };
        let told = &mut self.told;
        told.visits[shop_place(visit.shop)] += 1;
        told.things += u32::from(visit.bought);
        if visit.bought > 0 {
            told.visits_bought += 1;
        }
        if visit.could >= 2 {
            told.rich_visits += 1;
            if visit.bought >= 2 {
                told.rich_bought_two += 1;
            }
        }
    }

    /// Its spell of holding the price of something it would buy is over,
    /// if it was in one, the way `how`: counted.
    fn lapse(&mut self, now: f32, how: Lapse) {
        let Some(since) = self.holding.take() else {
            return;
        };
        let told = &mut self.told;
        told.spells += 1;
        told.spell_tenths += ((now - since).max(0.0) * 10.0) as u32;
        match how {
            Lapse::Bought => told.spells_bought += 1,
            Lapse::Died => told.spells_died += 1,
            Lapse::Gone => {}
        }
    }
}

/// How a spell of holding the price of something ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lapse {
    /// It bought something with sapphire or amethyst.
    Bought,
    /// It died holding it.
    Died,
    /// What it could pay for it would no longer buy (its teammate had the
    /// upgrade, a button filled, the list changed).
    Gone,
}

/// Where a stand's visits are counted in [`Counts::visits`]: the red, the
/// blue, the black.
fn shop_place(shop: Shop) -> usize {
    match shop {
        Shop::Items => 0,
        Shop::Upgrades => 1,
        Shop::BlackMarket => 2,
    }
}

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// ([`Squad::purse_tally`]): counts the brain alone can make (why it did a
/// thing), the game's own tally having the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// Stays at a stand, the red, the blue and the black ([`Visit`]); how
    /// many bought anything, and how many things were bought at them all.
    pub visits: [u32; 3],
    pub visits_bought: u32,
    pub things: u32,
    /// Of the stays, how many came with a purse for two or more things it
    /// would buy there, and of those how many bought two or more (the
    /// brief's bar: half).
    pub rich_visits: u32,
    pub rich_bought_two: u32,
    /// Spells of holding the price of something it would buy in sapphire
    /// or amethyst: how many ended, how long they were in all in tenths of
    /// a second, and how many ended in a purchase and how many in death.
    pub spells: u32,
    pub spell_tenths: u32,
    pub spells_bought: u32,
    pub spells_died: u32,
}

impl std::ops::AddAssign for Counts {
    fn add_assign(&mut self, other: Self) {
        for (mine, theirs) in self.visits.iter_mut().zip(other.visits) {
            *mine += theirs;
        }
        self.visits_bought += other.visits_bought;
        self.things += other.things;
        self.rich_visits += other.rich_visits;
        self.rich_bought_two += other.rich_bought_two;
        self.spells += other.spells;
        self.spell_tenths += other.spell_tenths;
        self.spells_bought += other.spells_bought;
        self.spells_died += other.spells_died;
    }
}

/// `kit` and `team` as they would be once `ware` is had: for counting how
/// many things a purse buys one after another.
fn having(ware: Ware, kit: &mut Kit, team: &mut Upgrades) {
    match ware {
        Ware::Sword(tier) => kit.sword = kit.sword.max(tier),
        Ware::Shield(tier) => kit.shield = kit.shield.max(tier),
        Ware::Utility(kind) => *kit = kit.holding(kind, kit.held(kind).saturating_add(1)),
        Ware::Compass => kit.compass = true,
        Ware::Forge => team.forge += 1,
        Ware::StrongerSwords => team.swords = true,
        Ware::BetterShields => team.shields += 1,
        Ware::HealPool => team.heal_pool = true,
        Ware::Trap => team.traps += 1,
        Ware::BuildSpeed => team.build_speed += 1,
        Ware::AnchorLaser => team.laser += 1,
        Ware::FortifyAnchor => team.fortify += 1,
        Ware::Bridge => {}
    }
}

/// How many of the things on `list` sold at `shop` a purse of `purse` buys
/// one after another, each paid for out of what the last left (metres of
/// bridge not counted): what a bot would buy at that stand this visit.
pub(super) fn could_buy(list: &[Ware], shop: Shop, purse: &Purse, kit: &Kit, team: &Upgrades) -> u8 {
    let (mut purse, mut kit, mut team) = (*purse, *kit, *team);
    let mut count = 0u8;
    let mut seen: Vec<Ware> = Vec::new();
    for &ware in list {
        if ware == Ware::Bridge || sold_at(ware) != shop || seen.contains(&ware) {
            continue;
        }
        seen.push(ware);
        let Some((item, cost)) = price(ware, &kit, &team) else {
            continue;
        };
        if purse[item.index()] < cost {
            continue;
        }
        purse[item.index()] -= cost;
        having(ware, &mut kit, &mut team);
        count += 1;
    }
    count
}

/// Whether `ware` is paid for in sapphire or amethyst.
fn dear(ware: Ware, kit: &Kit, team: &Upgrades) -> bool {
    price(ware, kit, team).is_some_and(|(item, _)| matches!(item, Item::Sapphire | Item::Amethyst))
}

/// Which stand of its own island a bot standing `here` is at, if any.
fn stand_at(here: Vec2, spots: &Spots) -> Option<Shop> {
    if here.distance(spots.items) < AT_A_STAND {
        Some(Shop::Items)
    } else if here.distance(spots.upgrades) < AT_A_STAND {
        Some(Shop::Upgrades)
    } else {
        None
    }
}

/// What the bot goes to buy next of its `list`, and whether it is at the
/// stand that sells it: the first thing it can pay for, but **at a stand,
/// the first that stand sells** ([`BUYS_ON_AT_THE_STAND`]; Hajun: "they
/// could buy multiple if they have enough and its directly useful to buy
/// rather than saving up"). Never anything off its list: what it would buy
/// at all is `shopping`'s to say.
pub(super) fn pick(list: &[Ware], payable: &dyn Fn(Ware) -> bool, here: Vec2, spots: &Spots) -> (Option<Ware>, bool) {
    if BUYS_ON_AT_THE_STAND
        && let Some(shop) = stand_at(here, spots)
        && let Some(&ware) = list.iter().find(|&&ware| sold_at(ware) == shop && payable(ware))
    {
        return (Some(ware), true);
    }
    (list.iter().find(|&&ware| payable(ware)).copied(), false)
}

/// Of the red stand's things bought with amethyst, the kind a bot of
/// `persona` holding `purse` and `kit` carries over what it meant to with
/// amethyst to spare, if any ([`SPARE_AMETHYST_ON_BUTTONS`]): with three
/// over the price of the Aura Sword it has not got, or three with the
/// sword, the one of a dynamite, a leap, a speed and an invisibility potion
/// and a trap it leans to most, from a leaning of a sixth (that of a kind
/// that lays traps; none at all for one that never would), that is in none
/// of `kinds` (those it carries) and not on its buttons; for one more
/// button. Mine.
pub(super) fn spare_amethyst(persona: &Persona, purse: &Purse, kit: &Kit, kinds: &[Utility]) -> Option<Utility> {
    if !SPARE_AMETHYST_ON_BUTTONS {
        return None;
    }
    let amethyst = purse[Item::Amethyst.index()];
    let spare = if kit.sword < 3 { amethyst >= 7 } else { amethyst >= 3 };
    if !spare {
        return None;
    }
    let leaning = |kind: Utility| KINDS.iter().position(|other| *other == kind).map_or(0.0, |place| persona.carries[place]);
    [Utility::Dynamite, Utility::Leap, Utility::Speed, Utility::Invisibility, Utility::Snare]
        .into_iter()
        .filter(|kind| !kinds.contains(kind) && kit.slot_of(*kind).is_none() && leaning(*kind) >= 1.0 / 6.0)
        .max_by(|a, b| leaning(*a).total_cmp(&leaning(*b)))
}

/// How many of a kind of the amethyst's things it carries a bot keeps with
/// amethyst to spare, for `keeps` as it meant to: one more, with two over
/// the price of another (and three over the sword's, without one). Mine.
pub(super) fn keeps_with_spare(kind: Utility, keeps: u8, purse: &Purse, kit: &Kit) -> u8 {
    if !SPARE_AMETHYST_ON_BUTTONS || !matches!(kind, Utility::Dynamite | Utility::Snare | Utility::Leap | Utility::Speed | Utility::Invisibility) {
        return keeps;
    }
    let amethyst = purse[Item::Amethyst.index()];
    let spare = if kit.sword < 3 { amethyst >= 7 } else { amethyst >= 3 };
    if spare && kit.held(kind) >= 1 { keeps.saturating_add(1) } else { keeps }
}

impl Squad {
    /// What they have done in this part so far ([`Counts`]).
    pub fn purse_tally(&self) -> Counts {
        let mut told = self.purse_told;
        for bot in self.bots.iter().flatten() {
            told += bot.purse.told;
        }
        told
    }

    /// What the bot notes of itself as it thinks, for measuring whole
    /// games and nothing else (no throw of any dice): whether it stands at
    /// a stand, and how many of the things on its `list` (and of what it
    /// means to buy at the stall) its purse would buy there; and whether it
    /// holds the price of something on it paid for in sapphire or
    /// amethyst.
    pub(super) fn purse_note(&mut self, bot: &mut Bot, view: &View, list: &[Ware], spots: &Spots) {
        let now = view.elapsed;
        let here = bot.body.at.xz();
        let purse = view.purses.get(bot.seat).copied().unwrap_or_default();
        let kit = view.outfits.kit(bot.seat);
        let team = view.outfits.team(bot.seat);
        let stall = view.stock.and_then(|_| self.black_stand(view.nav, here));
        let at = if here.distance(spots.items) < AT_A_STAND {
            Some(Shop::Items)
        } else if here.distance(spots.upgrades) < AT_A_STAND {
            Some(Shop::Upgrades)
        } else if stall.is_some_and(|stall| here.distance(stall) < AT_A_STAND) {
            Some(Shop::BlackMarket)
        } else {
            None
        };
        if bot.purse.visit.is_some_and(|visit| Some(visit.shop) != at) {
            bot.purse.leave(now);
        }
        if let Some(shop) = at {
            let could = match shop {
                Shop::BlackMarket => Self::stall_could(bot, view),
                _ => could_buy(list, shop, &purse, &kit, &team),
            };
            let visit = bot.purse.visit.get_or_insert(Visit { shop, could, bought: 0 });
            visit.could = visit.could.max(could);
        }
        let payable = |ware: Ware| price(ware, &kit, &team).is_some_and(|(item, cost)| purse[item.index()] >= cost);
        let holds = list.iter().any(|&ware| payable(ware) && dear(ware, &kit, &team)) || Self::stall_could(bot, view) > 0;
        match (holds, bot.purse.holding) {
            (true, None) => bot.purse.holding = Some(now),
            (false, Some(_)) => bot.purse.lapse(now, Lapse::Gone),
            _ => {}
        }
    }

    /// How much keener the bot is to go and buy `ware`, the first thing
    /// it would buy, than it would be at once: nothing for what is not paid
    /// for in sapphire or amethyst, and growing from nothing as it goes on
    /// holding the price, to [`URGE`] after a patience thrown each time it
    /// comes to hold it ([`PATIENCE`]), the sooner the more it holds over the
    /// price and the better it plays (Hajun: "use the sapphire/amethyst they
    /// get, even if its from a kill"). A quarter of that in a fight, someone
    /// of another team within [`FIGHT_NEAR`]; nothing at all with its island
    /// to see to or getting away hurt (`offers` has those already). So the
    /// same windfall is taken home by one bot at once, by another after half
    /// a minute, and by a third not before it dies, as it has more to do.
    pub(super) fn purse_urge(&mut self, bot: &mut Bot, view: &View, ware: Option<Ware>, nearest_foe: f32, offers: &[(f32, Goal)]) -> f32 {
        let now = view.elapsed;
        let purse = view.purses.get(bot.seat).copied().unwrap_or_default();
        let kit = view.outfits.kit(bot.seat);
        let team = view.outfits.team(bot.seat);
        let Some((item, cost)) = ware.filter(|_| SPENDS_WHAT_IT_HOLDS).and_then(|ware| price(ware, &kit, &team)) else {
            bot.purse.spell = None;
            return 0.0;
        };
        if !matches!(item, Item::Sapphire | Item::Amethyst) {
            bot.purse.spell = None;
            return 0.0;
        }
        // (One that roams goes on with its errands the longer; one that
        // plays well the shorter.)
        let lean = (1.25 - 0.5 * bot.competence.clamp(0.0, 1.0)) * (0.6 + 0.8 * bot.temper.roams.clamp(0.0, 1.0));
        let dice = &mut self.dice;
        let (since, patience) = *bot.purse.spell.get_or_insert_with(|| (now, dice.around(PATIENCE.0, PATIENCE.1) * lean));
        if offers.iter().any(|(_, goal)| PRESSING.contains(goal)) {
            return 0.0;
        }
        let over = f32::from(purse[item.index()].saturating_sub(cost)) / f32::from(cost.max(1));
        let ripe = ((now - since) * (1.0 + 0.5 * over.min(4.0)) / patience.max(1.0)).clamp(0.0, 1.0);
        let fighting = if nearest_foe < FIGHT_NEAR { 0.25 } else { 1.0 };
        URGE * ripe * fighting
    }

    /// What going to buy `ware` is scored, `score` as `think` had it before
    /// 2026-12-14, with the `urge` to spend ([`Squad::purse_urge`]) and, at
    /// the stand that sells it, the [`STAY`]: never over [`SPEND_MOST`], nor
    /// under what it was; nothing with no stand to be got to; and no stay
    /// with something more pressing to do.
    pub(super) fn spend_score(score: f32, urge: f32, at_the_stand: bool, offers: &[(f32, Goal)]) -> f32 {
        if score <= 0.0 {
            return score;
        }
        let pressing = offers.iter().any(|(_, goal)| PRESSING.contains(goal));
        let stay = if at_the_stand && !pressing { STAY } else { 0.0 };
        (score + urge + stay).min(SPEND_MOST).max(score)
    }

    /// The bot in `seat` has bought `ware` ([`Squad::bought`]): one more
    /// at the stand it is at, and a spell of holding sapphire or amethyst
    /// over, if that is what it was paid with.
    pub(super) fn purse_bought(&mut self, seat: usize, ware: Ware, now: f32) {
        let Some(bot) = self.bots.get_mut(seat).and_then(Option::as_mut) else {
            return;
        };
        if let Some(visit) = &mut bot.purse.visit {
            visit.bought = visit.bought.saturating_add(1);
        }
        if dear(ware, &Kit::default(), &Upgrades::default()) {
            bot.purse.lapse(now, Lapse::Bought);
            bot.purse.spell = None;
        }
    }
}
