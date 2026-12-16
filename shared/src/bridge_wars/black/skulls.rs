//! Skulls (since 2026-12-15, Hajun's): what the Black Market's stall is
//! paid in, where it was paid in amethyst. Hajun, having weighed kills
//! against amethyst for the stall: "ok go with the middle skull option, and
//! adjust the black market prices accordingly as well as bot's brains so
//! they know how to buy it with skull and adjust the strategies
//! accordingly." Why: amethyst went to the Aura Sword and the Aura Shield,
//! and the stall saw none of it; a skull is earned by what everyone does
//! anyway, fighting.
//!
//! **Earned** ([`Skulls`]): a skull for a kill, as the chat and the
//! scoreboard put it down to someone ([`crate::bridge_wars::count_kill`]);
//! half a skull for an assist, to everyone else of another team who hurt
//! the one who died, or held them, within [`WITHIN`] of the death (Hajun:
//! "i think assist is a bit too op so maybe assist should give 0.5"; and of
//! holding, "ur trap that u place should count as an assist if the person
//! dies while they are trapped maybe": a trap of yours that shut on them,
//! and, mine, a Sleep Dart of yours that put them to sleep, as LoL and
//! Dota count a disable); two for breaking another team's anchor ("anchor
//! breaks should give 2"), never at 14:00 when every anchor breaks. Mine,
//! his answer still out, each behind a switch of its own: a skull for
//! killing another team's Knight ([`FOR_A_KNIGHT`]), and half to anyone
//! else not of its team who hit an anchor within [`WITHIN`] of its
//! breaking ([`ANCHOR_ASSISTS`]). One award to a person for a death: the
//! killer has the kill's, not an assist's too. What a unit of yours does,
//! a sentry, a Knight, a Graveyard's zombie, an RC car, is yours, as its
//! kills are; the team's blindness trap and its anchor's laser are
//! nobody's.
//!
//! **Kept** when you die (Hajun: "i think kept on death is good"), never
//! dropped nor taken by whoever kills you ([`kept`]); gone as the game
//! ends, with everything else of it.
//!
//! **Counted in halves** (mine): a purse's [`crate::Item::Skull`] is how
//! many halves of a skull it holds, shown "2.5", or "3" when whole
//! ([`shown`]). A price is whole skulls, and the half left over stays.
//!
//! **Spent** at the black stall alone (Hajun: "only buy at black stall"),
//! at his prices ([`cost`]).

use crate::bridge_wars::takes_spoils;
use crate::bridge_wars::units::UnitKind;
use crate::{ARENA_SEATS, ARENA_TEAMS, Item, Purse, Utility, arena_team};

/// Whether the Black Market's stall is paid in skulls, and skulls are
/// earned and shown: **on** since 2026-12-15 (Hajun's). Off, the stall is
/// paid in amethyst at its prices of 2026-12-13
/// ([`crate::bridge_wars::price`]), and nobody earns a skull.
pub const SKULLS: bool = true;

/// Whether an assist pays half a skull (Hajun's, on).
pub const FOR_ASSISTS: bool = true;

/// Whether holding someone counts as hurting them for an assist: a trap of
/// yours that shut on them (Hajun's: "ur trap that u place should count as
/// an assist if the person dies while they are trapped maybe"), and a
/// Sleep Dart of yours that put them to sleep (mine, as LoL and Dota count
/// a disable). On.
pub const HELD_COUNTS: bool = true;

/// Whether breaking another team's anchor pays (Hajun's: "anchor breaks
/// should give 2"). On.
pub const FOR_ANCHORS: bool = true;

/// Whether killing another team's Knight pays a skull: **mine**, asked of
/// him and not answered yet. On. A Graveyard's zombie and an RC car pay
/// nothing.
pub const FOR_A_KNIGHT: bool = true;

/// Whether, as an anchor breaks, anyone else not of its team who hit it
/// within [`WITHIN`] has half a skull: **mine**, asked of him and not
/// answered yet. On.
pub const ANCHOR_ASSISTS: bool = true;

/// How many halves make a skull: what a purse counts them in.
pub const HALVES: u16 = 2;

/// What a kill pays, in halves: a skull.
pub const KILL: u16 = HALVES;

/// What an assist pays, in halves: half a skull (Hajun's).
pub const ASSIST: u16 = 1;

/// What breaking an anchor pays, in halves: two skulls (Hajun's).
pub const ANCHOR: u16 = 2 * HALVES;

/// What killing another team's Knight pays, in halves: a skull (mine).
pub const KNIGHT: u16 = HALVES;

/// What hitting an anchor within [`WITHIN`] of someone else's breaking it
/// pays, in halves: half a skull (mine).
pub const ANCHOR_ASSIST: u16 = 1;

/// How long before a death, or an anchor's breaking, a hand in it counts,
/// in seconds (the brief's 10 s: LoL's and Overwatch's windows are about
/// that).
pub const WITHIN: f32 = 10.0;

/// What one of the Black Market's things costs, in halves of a skull, at
/// Hajun's prices of 2026-12-15 ("i would make sleep dart to be 2, giant
/// potion to be 3, rc bomb to be 2, knight to be 2", and then "knight
/// should be increased the 3 skulls"; the rest as I had offered them),
/// and the Sleep Dart's of 2026-12-16 ("also make sleepdart cost 1 skull
/// not 2 skull"): the Lifeline and the Sleep Dart 1; the Ground Slam, the
/// EMP and the RC Bomb 2; the Giant Potion, the Graveyard and the Knight
/// 3. The Lucky Box, not sold since 2026-12-14, 2 (mine, as it was in
/// amethyst). Nothing of what is not the stall's.
pub const fn cost(utility: Utility) -> Option<u16> {
    let whole = match utility {
        Utility::Grip | Utility::Dart => 1,
        Utility::Slam | Utility::Emp | Utility::RcBomb => 2,
        Utility::Giant | Utility::Graveyard | Utility::Knight => 3,
        Utility::LuckyBox => 2,
        _ => return None,
    };
    Some(whole * HALVES)
}

/// How `halves` of a skull are written: "2.5", or "3" when whole.
pub fn shown(halves: u16) -> String {
    let whole = halves / HALVES;
    if halves % HALVES == 0 { whole.to_string() } else { format!("{whole}.5") }
}

/// What a purse keeps of itself as whoever holds it dies: its skulls, and
/// nothing else (Hajun: "i think kept on death is good").
pub fn kept(purse: &Purse) -> Purse {
    let mut left = Purse::default();
    left[Item::Skull.index()] = purse[Item::Skull.index()];
    left
}

/// Puts `paid`, halves of a skull by seat, into `purses`, by seat: each as
/// high as it goes, and no higher.
pub fn pay(purses: &mut [Purse], paid: &[(usize, u16)]) {
    for &(seat, halves) in paid {
        if let Some(purse) = purses.get_mut(seat) {
            let held = &mut purse[Item::Skull.index()];
            *held = held.saturating_add(halves);
        }
    }
}

/// How skulls were earned, for counting them ([`Skulls::earned`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Earned {
    Kill,
    Assist,
    Anchor,
    AnchorAssist,
    Knight,
}

/// How many ways there are of earning skulls ([`Earned::ALL`]).
pub const WAYS: usize = 5;

impl Earned {
    /// Every way, in the order they are counted in.
    pub const ALL: [Earned; WAYS] = [Earned::Kill, Earned::Assist, Earned::Anchor, Earned::AnchorAssist, Earned::Knight];

    /// What it pays, in halves.
    pub const fn pays(self) -> u16 {
        match self {
            Earned::Kill => KILL,
            Earned::Assist => ASSIST,
            Earned::Anchor => ANCHOR,
            Earned::AnchorAssist => ANCHOR_ASSIST,
            Earned::Knight => KNIGHT,
        }
    }
}

/// Who has had a hand in what lately in a game of Bridge Wars, for what
/// skulls a death or an anchor's breaking pays, and what everyone has
/// earned and spent so far: one to a game, the server's online and a
/// device's offline, each telling it what happens as it happens.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Skulls {
    /// When each seat last hurt or held each other, by who was hurt and
    /// then by who did it, in seconds into the fight.
    hands: [[Option<f32>; ARENA_SEATS]; ARENA_SEATS],
    /// When each seat last hit each team's anchor, by team and then by
    /// seat.
    anchors: [[Option<f32>; ARENA_SEATS]; ARENA_TEAMS],
    /// What each seat has earned so far, in halves, by how ([`Earned`]'s
    /// order): for the server's journal and for measuring by whole games.
    pub earned: [[u16; WAYS]; ARENA_SEATS],
    /// What each seat has spent at the stall so far, in halves.
    pub spent: [u16; ARENA_SEATS],
}

impl Skulls {
    /// Whoever is in `by` has hurt whoever is in `victim`, `now` seconds
    /// into the fight: with a hand, a sword, a fireball, a stick of
    /// dynamite, a Ground Slam, or a sentry or a unit of theirs. Nothing of
    /// a zombie's, nor of anyone on the victim's own team.
    pub fn hurt(&mut self, victim: usize, by: usize, now: f32) {
        if victim < ARENA_SEATS && by < ARENA_SEATS && arena_team(victim) != arena_team(by) {
            self.hands[victim][by] = Some(now);
        }
    }

    /// Whoever is in `by` holds whoever is in `victim` from `now`: a trap
    /// of theirs has shut on them, or a Sleep Dart of theirs put them to
    /// sleep ([`HELD_COUNTS`]). As a hurt, from the moment it begins: a
    /// trap's hold is [`WITHIN`] long, so a death while it holds counts.
    pub fn held(&mut self, victim: usize, by: usize, now: f32) {
        if HELD_COUNTS {
            self.hurt(victim, by, now);
        }
    }

    /// Whoever is in `victim` has died, `now` seconds into the fight, the
    /// death put down to whoever is in `killer` (as the chat and the
    /// scoreboard put it, [`crate::bridge_wars::count_kill`]'s rule), or to
    /// nobody: what that pays, halves by seat, a skull to the killer and
    /// half to everyone else of another team who had a hand in it within
    /// [`WITHIN`]. Who had a hand in the victim's harm is forgotten. Nothing
    /// for a zombie, nor from anyone's death with [`SKULLS`] off.
    pub fn death(&mut self, victim: usize, killer: Option<usize>, now: f32) -> Vec<(usize, u16)> {
        if victim >= ARENA_SEATS {
            return Vec::new();
        }
        let hands = std::mem::take(&mut self.hands[victim]);
        if !SKULLS {
            return Vec::new();
        }
        let killer = killer.filter(|&killer| takes_spoils(killer, victim));
        let mut paid = Vec::new();
        if let Some(killer) = killer {
            self.earn(&mut paid, killer, Earned::Kill);
        }
        if FOR_ASSISTS {
            for (seat, when) in hands.iter().enumerate() {
                let lately = when.is_some_and(|when| now - when <= WITHIN);
                if lately && Some(seat) != killer && arena_team(seat) != arena_team(victim) {
                    self.earn(&mut paid, seat, Earned::Assist);
                }
            }
        }
        paid
    }

    /// Whoever is in `by` has hit the anchor of `team`, `now` seconds into
    /// the fight: with a hand, a sword, or a car of theirs.
    pub fn struck_anchor(&mut self, team: usize, by: usize, now: f32) {
        if team < ARENA_TEAMS && by < ARENA_SEATS && usize::from(arena_team(by)) != team {
            self.anchors[team][by] = Some(now);
        }
    }

    /// Whoever is in `breaker` has broken the anchor of `team`, `now`
    /// seconds into the fight: what that pays, halves by seat, two skulls
    /// to the breaker, and half to anyone else not of `team` who hit it
    /// within [`WITHIN`] ([`ANCHOR_ASSISTS`]). Who hit it is forgotten.
    /// Never what the timetable breaks at 14:00, which comes by nobody's
    /// hand and is not told here.
    pub fn anchor(&mut self, team: usize, breaker: usize, now: f32) -> Vec<(usize, u16)> {
        if team >= ARENA_TEAMS {
            return Vec::new();
        }
        let hits = std::mem::take(&mut self.anchors[team]);
        let mut paid = Vec::new();
        if !SKULLS || !FOR_ANCHORS || breaker >= ARENA_SEATS || usize::from(arena_team(breaker)) == team {
            return paid;
        }
        self.earn(&mut paid, breaker, Earned::Anchor);
        if ANCHOR_ASSISTS {
            for (seat, when) in hits.iter().enumerate() {
                let lately = when.is_some_and(|when| now - when <= WITHIN);
                if lately && seat != breaker && usize::from(arena_team(seat)) != team {
                    self.earn(&mut paid, seat, Earned::AnchorAssist);
                }
            }
        }
        paid
    }

    /// A unit of `kind`, of whoever is in `owner`, has been killed by
    /// whoever is in `by`: a skull for a Knight of another team
    /// ([`FOR_A_KNIGHT`]); nothing for a Graveyard's zombie nor an RC car.
    pub fn unit(&mut self, kind: UnitKind, owner: usize, by: Option<usize>) -> Vec<(usize, u16)> {
        let mut paid = Vec::new();
        let Some(by) = by else {
            return paid;
        };
        if SKULLS && FOR_A_KNIGHT && kind == UnitKind::Knight && takes_spoils(by, owner) {
            self.earn(&mut paid, by, Earned::Knight);
        }
        paid
    }

    /// Whoever is in `seat` has paid `halves` at the stall.
    pub fn spend(&mut self, seat: usize, halves: u16) {
        if let Some(spent) = self.spent.get_mut(seat) {
            *spent = spent.saturating_add(halves);
        }
    }

    /// Whoever is in `seat` has gone and the seat is empty again: nobody
    /// had a hand in anything of theirs, nor they in anyone's.
    pub fn vacate(&mut self, seat: usize) {
        if seat >= ARENA_SEATS {
            return;
        }
        self.hands[seat] = Default::default();
        for hands in &mut self.hands {
            hands[seat] = None;
        }
        for hits in &mut self.anchors {
            hits[seat] = None;
        }
    }

    /// What `seat` has earned so far, in halves, all ways together.
    pub fn earned_by(&self, seat: usize) -> u16 {
        self.earned.get(seat).map_or(0, |earned| earned.iter().sum())
    }

    /// Puts `how`'s pay to `seat` into `paid`, and counts it.
    fn earn(&mut self, paid: &mut Vec<(usize, u16)>, seat: usize, how: Earned) {
        let index = Earned::ALL.iter().position(|way| *way == how).unwrap_or(0);
        self.earned[seat][index] = self.earned[seat][index].saturating_add(how.pays());
        paid.push((seat, how.pays()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge_wars::{Outfits, buy, price};
    use crate::{Kit, Upgrades, Ware};

    /// Seats 0 and 4 are on team 0, 1 and 5 on team 1, and so on.
    fn team_of(seat: usize) -> usize {
        usize::from(arena_team(seat))
    }

    #[test]
    fn the_seats_here_are_on_the_teams_said() {
        assert_eq!((team_of(0), team_of(4), team_of(1), team_of(5), team_of(2)), (0, 0, 1, 1, 2));
    }

    #[test]
    fn a_kill_pays_its_killer_a_skull_and_whoever_helped_half() {
        let mut skulls = Skulls::default();
        // 2 and 3 hurt 1; 2 kills them.
        skulls.hurt(1, 3, 1.0);
        skulls.hurt(1, 2, 4.0);
        let paid = skulls.death(1, Some(2), 5.0);
        assert_eq!(paid, vec![(2, KILL), (3, ASSIST)]);
        assert_eq!((KILL, ASSIST), (2, 1));
        // Paid once: who had a hand in it is forgotten with the death.
        assert!(skulls.death(1, None, 6.0).is_empty());
        assert_eq!(skulls.earned_by(2), 2);
        assert_eq!(skulls.earned_by(3), 1);
    }

    #[test]
    fn an_assist_is_a_hand_within_ten_seconds_of_the_death() {
        let mut skulls = Skulls::default();
        skulls.hurt(1, 2, 0.0);
        skulls.hurt(1, 3, 10.5);
        skulls.hurt(1, 6, 20.0);
        // 2's hurt is 20.5 s old, 3's 10 s, and 6's a moment.
        let paid = skulls.death(1, None, 20.5);
        assert_eq!(paid, vec![(3, ASSIST), (6, ASSIST)]);
    }

    #[test]
    fn the_killer_has_the_kill_alone_and_nobody_is_paid_twice() {
        let mut skulls = Skulls::default();
        for at in [1.0, 2.0, 3.0] {
            skulls.hurt(1, 2, at);
            skulls.hurt(1, 7, at);
        }
        assert_eq!(skulls.death(1, Some(2), 4.0), vec![(2, KILL), (7, ASSIST)]);
    }

    #[test]
    fn nobody_is_paid_for_a_teammate_nor_by_a_zombie_nor_for_one() {
        let mut skulls = Skulls::default();
        // A teammate's hand (5 is on 1's team) counts for nothing; nor does
        // a zombie's, in a seat past the players'.
        skulls.hurt(1, 5, 1.0);
        skulls.hurt(1, ARENA_SEATS, 1.0);
        assert!(skulls.death(1, Some(5), 2.0).is_empty());
        assert!(skulls.death(1, Some(ARENA_SEATS), 2.0).is_empty());
        // A zombie's death pays nobody.
        skulls.hurt(ARENA_SEATS, 0, 1.0);
        assert!(skulls.death(ARENA_SEATS, Some(0), 2.0).is_empty());
        assert_eq!(skulls.earned, Skulls::default().earned);
    }

    #[test]
    fn a_trap_or_a_dart_that_held_them_is_a_hand_in_their_death() {
        let mut skulls = Skulls::default();
        // 3's trap held 1 9 s ago, and 6's dart put them to sleep 2 s ago;
        // 2 kills them.
        skulls.held(1, 3, 1.0);
        skulls.held(1, 6, 8.0);
        let paid = skulls.death(1, Some(2), 10.0);
        if HELD_COUNTS {
            assert_eq!(paid, vec![(2, KILL), (3, ASSIST), (6, ASSIST)]);
        } else {
            assert_eq!(paid, vec![(2, KILL)]);
        }
    }

    #[test]
    fn a_death_put_down_to_nobody_still_pays_whoever_had_a_hand_in_it() {
        // A fall long after the last blow, a bus, an anchor's laser.
        let mut skulls = Skulls::default();
        skulls.hurt(1, 2, 3.0);
        assert_eq!(skulls.death(1, None, 9.0), vec![(2, ASSIST)]);
    }

    #[test]
    fn breaking_an_anchor_pays_two_and_whoever_else_hit_it_half() {
        let mut skulls = Skulls::default();
        // Team 1's anchor: hit by 0, by 2 (another team), by 5 (its own
        // team, which counts for nothing), and by 4 long ago.
        skulls.struck_anchor(1, 4, 0.0);
        skulls.struck_anchor(1, 5, 15.0);
        skulls.struck_anchor(1, 2, 16.0);
        skulls.struck_anchor(1, 0, 18.0);
        let paid = skulls.anchor(1, 0, 18.0);
        let mut wanted = vec![(0, ANCHOR)];
        if ANCHOR_ASSISTS {
            wanted.push((2, ANCHOR_ASSIST));
        }
        assert_eq!(paid, wanted);
        assert_eq!(ANCHOR, 4);
        // Never its own team's, nor twice.
        assert!(skulls.anchor(1, 5, 19.0).is_empty());
        assert!(skulls.anchor(1, 0, 19.0).iter().all(|&(seat, _)| seat == 0));
    }

    #[test]
    fn a_knight_killed_pays_a_skull_and_nothing_else_of_a_unit_does() {
        let mut skulls = Skulls::default();
        let wanted = if FOR_A_KNIGHT { vec![(1, KNIGHT)] } else { Vec::new() };
        assert_eq!(skulls.unit(UnitKind::Knight, 0, Some(1)), wanted);
        assert!(skulls.unit(UnitKind::Knight, 0, Some(4)).is_empty());
        assert!(skulls.unit(UnitKind::Knight, 0, None).is_empty());
        assert!(skulls.unit(UnitKind::Ghoul, 0, Some(1)).is_empty());
        assert!(skulls.unit(UnitKind::Car, 0, Some(1)).is_empty());
    }

    #[test]
    fn skulls_are_counted_in_halves_and_shown_so() {
        assert_eq!((shown(0), shown(1), shown(2), shown(5), shown(6)), ("0".into(), "0.5".into(), "1".into(), "2.5".into(), "3".into()));
        let mut purses = vec![Purse::default(); ARENA_SEATS];
        pay(&mut purses, &[(2, KILL), (2, ASSIST), (9, KILL)]);
        assert_eq!(purses[2][Item::Skull.index()], 3);
        assert_eq!(Item::Skull.shown(purses[2][Item::Skull.index()]), "1.5");
        assert_eq!(Item::Amethyst.shown(3), "3");
    }

    #[test]
    fn a_death_keeps_the_skulls_alone() {
        let purse: Purse = [5, 4, 3, 2, 7];
        assert_eq!(kept(&purse), [0, 0, 0, 0, 7]);
    }

    #[test]
    fn the_black_market_is_paid_in_skulls_at_hajuns_prices() {
        let (kit, team) = (Kit::default(), Upgrades::default());
        let whole = |utility: Utility| price(Ware::Utility(utility), &kit, &team).map(|(item, cost)| (item, cost / HALVES));
        if !SKULLS {
            assert_eq!(whole(Utility::Grip).map(|(item, _)| item), Some(Item::Amethyst));
            return;
        }
        // (The Sleep Dart 1 since 2026-12-16, Hajun's; 2 until then.)
        for utility in [Utility::Grip, Utility::Dart] {
            assert_eq!(whole(utility), Some((Item::Skull, 1)), "{utility:?}");
        }
        for utility in [Utility::Slam, Utility::Emp, Utility::RcBomb] {
            assert_eq!(whole(utility), Some((Item::Skull, 2)), "{utility:?}");
        }
        for utility in [Utility::Giant, Utility::Graveyard, Utility::Knight] {
            assert_eq!(whole(utility), Some((Item::Skull, 3)), "{utility:?}");
        }
        // Every one of the nine has a whole price; nothing else is paid in
        // skulls.
        for utility in Utility::BLACK {
            assert_eq!(cost(utility).map(|halves| halves % HALVES), Some(0), "{utility:?}");
        }
        for utility in [Utility::Fireball, Utility::Dynamite, Utility::Snare, Utility::Sentry, Utility::Speed, Utility::Leap] {
            assert!(price(Ware::Utility(utility), &kit, &team).is_some_and(|(item, _)| item != Item::Skull), "{utility:?}");
            assert_eq!(cost(utility), None);
        }
    }

    #[test]
    fn a_price_takes_whole_skulls_and_the_half_left_over_stays() {
        if !SKULLS {
            return;
        }
        let mut team = Upgrades::default();
        let mut kit = Kit::default();
        // Two and a half skulls, and amethyst enough for anything: the
        // Ground Slam takes two, and the half stays. (The Sleep Dart until
        // 2026-12-16, when it came to cost one.)
        let mut purse: Purse = [0, 0, 0, 99, 5];
        assert!(buy(Ware::Utility(Utility::Slam), &mut purse, &mut kit, &mut team));
        assert_eq!(purse, [0, 0, 0, 99, 1]);
        // Half a skull buys nothing, the amethyst neither.
        assert!(!buy(Ware::Utility(Utility::Grip), &mut purse, &mut kit, &mut team));
        assert_eq!(purse, [0, 0, 0, 99, 1]);
        // And skulls buy nothing of the islands' stands.
        let mut poor: Purse = [0, 0, 0, 0, 40];
        assert!(!buy(Ware::Sword(3), &mut poor, &mut Kit::default(), &mut team));
        assert!(!buy(Ware::Utility(Utility::Speed), &mut poor, &mut Kit::default(), &mut team));
        // As a game's outfits sell it (its stock having it).
        let mut outfits = Outfits::default();
        outfits.seat(1);
        outfits.stock = Some(crate::bridge_wars::black::Stock::of(&[Utility::Knight]));
        let mut purse: Purse = [0, 0, 0, 0, 6];
        assert!(outfits.buy(0, Ware::Utility(Utility::Knight), &mut purse));
        assert_eq!(purse[Item::Skull.index()], 0);
    }

    #[test]
    fn a_vacated_seat_had_a_hand_in_nothing() {
        let mut skulls = Skulls::default();
        skulls.hurt(1, 2, 1.0);
        skulls.struck_anchor(1, 2, 1.0);
        skulls.vacate(2);
        assert!(skulls.death(1, None, 2.0).is_empty());
        assert!(skulls.anchor(1, 0, 2.0).iter().all(|&(seat, _)| seat == 0));
    }
}
