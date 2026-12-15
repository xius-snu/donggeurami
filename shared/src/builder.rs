//! House Builder's own rules since 2026-11-29 (Hajun: "i want the
//! housebuilder minigame to use all the assets same as when ur editing a
//! house in the lobby, as well as the painting feature/house edit feature -
//! all same, and maybe each round start with random coin amount between
//! $100k~$150k. so players need to buy with that minigame selected amount of
//! coin, and can paint too ... and make the ai bots also make some kinds of
//! various houses"). The game's own `builder` plays them on a device, and
//! the server's `builder` online.
//!
//! - **The purse** ([`budget`]): what every builder in a game has to build
//!   with, from [`LEAST`] to [`MOST`] coins, the same for all of them and
//!   drawn afresh for each game. It is the game's lot ([`crate::Round`]'s
//!   `theme`, drawn at random as the game opens), whose low half says the
//!   theme and whose high half the purse: every device in a game works it
//!   out as the server does, without being told it, so that nothing new is
//!   sent and an app from before plays on (protocol 27 still).
//! - **The shop is the bag's**: every building there is
//!   ([`crate::bag::THINGS`], the cars left out), each for what it is worth
//!   in coins ([`price`]: its price, or, for one the town sells for gems,
//!   its rarity's price in coins). Bought out of the purse into a bag of
//!   the game's own and sold back into it for all it cost ([`buy`],
//!   [`sell`]): nothing of it is yours once the game is over, and nothing of
//!   yours comes into it. Refunded in full, where the town gives half back:
//!   mine, a mistake in five minutes of building is not to cost anything.
//! - **The plot is a town's plot**: a square [`YARD_HALF`] each way from
//!   the middle of a builder's island, its front toward -z, whatever is put
//!   down kept inside it as on a plot of the town; its own space is the
//!   island's, so that where a piece is said to be in it is where it is.
//!   Whoever comes to it stands in a row in front of it, facing it
//!   ([`arrival`]).
//! - **What is painted** goes to the server as it is ([`Ask::Paint`]), and
//!   to everyone in the game whose app asked ([`Ask::Watch`],
//!   [`Tell::Painted`]): new at the end of what is said, so that an app from
//!   before plays on, seeing what is put down unpainted.
//! - **The computer's players build too** ([`designs`]): each one of the
//!   houses laid out by the game's own rules ahead of time, for the game's
//!   theme, with what it costs no more than the purse ([`pick`]); and
//!   **each rates what it sees** ([`quality`], [`stars`]), where it rated
//!   at random until then.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::bag::{self, No};
use crate::{At, GAME_SEATS};

mod designs;

/// Whether the computer takes the seats nobody has, builds and rates (off
/// since 2026-12-06; Hajun: "remove the ai bots in homebuilder minigame, and
/// make it so the game can only start when there is atleast 2 players"):
/// off, a game is its people alone, two to eight of them
/// ([`crate::rules::people_wait`]), and with nobody to play with offline it
/// is online only. Its building and rating are kept ([`designs`],
/// [`quality`], [`stars`]), and the server's tests turn it on for a game.
pub const COMPUTER: bool = false;

/// How far each side of a builder's plot is from its middle, in metres: a
/// plot of the town's (24 m square), in the middle of an island 40 m across.
pub const YARD_HALF: f32 = 12.0;

/// How many themes the game has (its `builder::THEMES`): a game's theme is
/// its lot's low half, round and round past the last.
pub const THEMES: u8 = 16;

/// The least and the most a purse is, in coins (Hajun's numbers).
pub const LEAST: u32 = 100_000;
pub const MOST: u32 = 150_000;

/// The purse of a game whose lot is `lot`: one of sixteen, from [`LEAST`]
/// to [`MOST`] by even steps, each to the nearest thousand (mine: a number
/// that reads at a glance), by the lot's high half. Its low half is the
/// theme's (the game's `builder::THEMES`, sixteen of them), so that which
/// theme a game has says nothing of its purse.
pub fn budget(lot: u8) -> u32 {
    let step = u32::from(lot >> 4);
    let exact = LEAST + (MOST - LEAST) * step / 15;
    (exact + 500) / 1_000 * 1_000
}

/// What a building costs in a game, in coins: what it is worth
/// ([`bag::Thing::worth`]). Nothing for anything else, a car. **A house is
/// worth what its floors cost to unlock** since 2026-12-06
/// ([`bag::floors_worth`]: one of one floor nothing, one of three 4,000),
/// which is what whoever builds one has paid out of the purse for it
/// ([`bag::Bag::unlock`]), and what the server counts for the one that
/// stands.
pub fn price(kind: &str) -> Option<u32> {
    bag::thing(kind).filter(|thing| thing.stands()).map(bag::Thing::worth)
}

/// A game's bag as it begins: nothing in it, no gems, nothing standing, and
/// one floor of each house to choose ([`bag::choose`]: since 2026-12-06 the
/// house of a game's plot is chosen as the house of a town's plot is, its
/// further floors unlocked out of the purse).
pub fn empty() -> bag::Bag {
    bag::Bag {
        gems: 0,
        owned: Vec::new(),
        stands: Vec::new(),
        floors: bag::Floors::default(),
    }
}

/// Buys one of `kind` into a game's `bag` out of `purse`: what is left of
/// it. Never a house, which is chosen and not bought (Hajun, 2026-12-05:
/// "remove it from the inventory and shop"; and of this game, that it
/// "gets the same flow").
pub fn buy(bag: &mut bag::Bag, kind: &str, purse: u32) -> Result<u32, No> {
    if bag::is_house(kind) {
        return Err(No::House);
    }
    let price = price(kind).ok_or(No::Unknown)?;
    let left = purse.checked_sub(price).ok_or(No::Coins)?;
    bag.take_in(kind, 1)?;
    Ok(left)
}

/// Sells one of `kind` out of a game's `bag`, one that is in it and not
/// standing, back into `purse`, for what it cost: what there is of it
/// after. Never a house, as none is bought.
pub fn sell(bag: &mut bag::Bag, kind: &str, purse: u32) -> Result<u32, No> {
    if bag::is_house(kind) {
        return Err(No::House);
    }
    let price = price(kind).ok_or(No::Unknown)?;
    bag.give_up(kind, 1)?;
    Ok(purse.saturating_add(price))
}

/// What all of `kinds` cost in a game, together.
pub fn cost<'a>(kinds: impl IntoIterator<Item = &'a str>) -> u32 {
    kinds.into_iter().filter_map(price).fold(0, u32::saturating_add)
}

/// Where whoever comes to a builder's plot stands, in `seat`: in a row in
/// front of it, 2.5 m out from its front edge, a body and a little apart,
/// facing it (mine: until 2026-11-29 everyone stood in a ring 6 m round the
/// middle of the island, where the house now stands).
pub fn arrival(seat: usize) -> (Vec3, Quat) {
    let across = (seat % GAME_SEATS) as f32 - (GAME_SEATS - 1) as f32 * 0.5;
    // A turn of half round faces +z, at the plot.
    (Vec3::new(across * ARRIVAL_APART, 0.0, -(YARD_HALF + ARRIVAL_OUT)), Quat::from_rotation_y(PI))
}

/// How far apart those in the row in front of a plot stand, and how far out
/// from its front, in metres.
const ARRIVAL_APART: f32 = 1.6;
const ARRIVAL_OUT: f32 = 2.5;

// ------------------------------------------------------------------ colours

/// The most parts of one piece that are said to be painted, and so the most
/// any one [`Ask::Paint`] says: more than a house of ten floors has, three
/// materials to a floor.
pub const MOST_PARTS: usize = 64;

/// What of a piece is painted: each part by the name its material has, and
/// its colour, as a screen has it (`bag::Paint`).
pub type Coats = Vec<(String, [u8; 3])>;

/// Whether `coats` could be what is painted of a piece: few enough parts,
/// each named as a part may be, and none twice.
pub fn sound(coats: &Coats) -> bool {
    coats.len() <= MOST_PARTS
        && coats.iter().all(|(part, _)| bag::part_named(part))
        && coats.iter().enumerate().all(|(at, (part, _))| coats[..at].iter().all(|(other, _)| other != part))
}

/// What a device asks of its game of House Builder that an app from before
/// 2026-11-29 never says ([`crate::Ask::HouseBuilder`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Ask {
    /// Tell me what is painted in my games from here on ([`Tell::Painted`]):
    /// said once, on coming online.
    Watch,
    /// What is painted of my piece numbered `id`, as [`crate::Ask::Put`]
    /// numbered it: every part that is, and nothing of the rest. Said after
    /// each `Put` of a painted piece, and as its paint changes.
    Paint { id: u32, coats: Coats },
}

/// What the server tells a device that asked ([`Ask::Watch`]) of what is
/// painted in its game ([`crate::Tell::HouseBuilder`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Tell {
    /// The piece of `kind` on `plot` that stands at `at`, as its
    /// [`crate::Built`] has it, is painted so: every part that is. The piece
    /// is known by where it stands, its `Built` saying nothing of the number
    /// it goes by; said again as it is put down anywhere else, and as its
    /// paint changes.
    Painted { plot: u8, kind: String, at: At, coats: Coats },
}

// ---------------------------------------------- the computer's own houses

/// A house the computer's players build: laid out ahead of time by the
/// game's own rules (`build::designs`, `RT_BAKE_DESIGNS=1 cargo test --lib
/// designs_bake`, which writes [`designs`] and holds every one to those
/// rules), each for a theme.
#[derive(Debug)]
pub struct Design {
    /// The theme it was made for, by its place in the game's
    /// `builder::THEMES`.
    pub theme: u8,
    /// What stands, in the plot's own space: the house first.
    pub things: &'static [(&'static str, At)],
    /// What of it is painted: the thing, by its place in `things`, the
    /// part, and the colour.
    pub coats: &'static [(u16, &'static str, [u8; 3])],
}

impl Design {
    /// What it costs to build in a game.
    pub fn cost(&self) -> u32 {
        cost(self.things.iter().map(|(kind, _)| *kind))
    }

    /// What of the thing at `place` in [`Design::things`] is painted.
    pub fn coats_of(&self, place: usize) -> Coats {
        self.coats
            .iter()
            .filter(|(thing, ..)| usize::from(*thing) == place)
            .map(|(_, part, colour)| (part.to_string(), *colour))
            .collect()
    }
}

/// Every house the computer's players build.
pub fn designs() -> &'static [Design] {
    designs::DESIGNS
}

/// Which of [`designs`] someone of the computer's builds in a game of
/// `theme` with `purse` to spend, thrown with `roll`: one made for that
/// theme, and if none is, any, that costs no more than the purse and that
/// nobody else in the game is building (`taken`), if one is left; and if
/// none is, one that someone is. None, with no design at all.
pub fn pick(theme: u8, purse: u32, roll: u64, taken: &[usize]) -> Option<usize> {
    let all = designs();
    let affordable = |at: &usize| all[*at].cost() <= purse;
    let of_theme: Vec<usize> = (0..all.len()).filter(|&at| all[at].theme == theme).filter(affordable).collect();
    let any: Vec<usize> = (0..all.len()).filter(affordable).collect();
    let free = |from: &[usize]| -> Vec<usize> { from.iter().copied().filter(|at| !taken.contains(at)).collect() };
    let choice = [free(&of_theme), free(&any), of_theme, any].into_iter().find(|from| !from.is_empty())?;
    Some(choice[(roll % choice.len() as u64) as usize])
}

/// Which of [`designs`] someone of the computer's at `competence` (0 Bronze
/// to 1 Grandmaster, `rank::Tier::competence`) builds, as [`pick`] does,
/// but by how good each one free to it looks ([`Design::quality`]): the
/// better the level, the better the house, a step either way thrown with
/// `roll` (since 2026-11-30, the computer's levels; Hajun's "creativity"
/// among what a level is).
pub fn pick_at(theme: u8, purse: u32, roll: u64, taken: &[usize], competence: f32) -> Option<usize> {
    let all = designs();
    let affordable = |at: &usize| all[*at].cost() <= purse;
    let of_theme: Vec<usize> = (0..all.len()).filter(|&at| all[at].theme == theme).filter(affordable).collect();
    let any: Vec<usize> = (0..all.len()).filter(affordable).collect();
    let free = |from: &[usize]| -> Vec<usize> { from.iter().copied().filter(|at| !taken.contains(at)).collect() };
    let mut choice = [free(&of_theme), free(&any), of_theme, any].into_iter().find(|from| !from.is_empty())?;
    choice.sort_by(|a, b| all[*a].quality(1.0).total_cmp(&all[*b].quality(1.0)).then(a.cmp(b)));
    let last = choice.len() - 1;
    let aim = competence.clamp(0.0, 1.0) * last as f32;
    let step = (roll % 3) as f32 - 1.0;
    let at = (aim + step).round().clamp(0.0, last as f32) as usize;
    Some(choice[at])
}

/// How much of a design someone of the computer's at `competence` puts
/// down besides the house and what is in its walls: half its furniture at
/// Bronze, all of it from about Platinum (since 2026-11-30).
pub fn furnishes(competence: f32) -> f32 {
    (0.5 + competence.clamp(0.0, 1.0) * 1.1).min(1.0)
}

impl Design {
    /// How good it looks to the computer's players ([`quality`]) with
    /// `share` of its furniture down, painted as it is.
    pub fn quality(&self, share: f32) -> f32 {
        let kinds: Vec<&str> = self.kept(share).map(|(_, (kind, _))| *kind).collect();
        let painted = self.coats.len().min(6);
        quality(&kinds, painted)
    }

    /// What of it stands with `share` of its furniture down: the house and
    /// what is in its walls all of it, and of the rest the first, every
    /// thing with its place in [`Design::things`].
    pub fn kept(&self, share: f32) -> impl Iterator<Item = (usize, &(&'static str, At))> + '_ {
        let furniture = self.things.iter().filter(|(kind, _)| !is_house(kind) && !in_a_wall(kind)).count();
        let keep = (furniture as f32 * share.clamp(0.0, 1.0)).round() as usize;
        let mut seen = 0usize;
        self.things.iter().enumerate().filter(move |(_, (kind, _))| {
            if is_house(kind) || in_a_wall(kind) {
                return true;
            }
            seen += 1;
            seen <= keep
        })
    }
}

// ------------------------------------------------ the computer's ratings

/// Whether `kind` is a house: what a plot has one of ([`bag::is_house`],
/// whose list it is since 2026-12-06).
pub fn is_house(kind: &str) -> bool {
    bag::is_house(kind)
}

/// Whether `kind` goes in a wall of a house: a door or a window.
pub fn in_a_wall(kind: &str) -> bool {
    kind.ends_with("_door") || kind.ends_with("_window") || kind == "classic_door_with_window"
}

/// Whether `kind` is a door.
fn is_door(kind: &str) -> bool {
    kind.ends_with("_door") || kind == "classic_door_with_window"
}

/// How good a builder's plot looks to someone of the computer's, from 1 to
/// 5, by what stands on it (`kinds`) and how many of its parts are painted:
/// a house, and a door in it; how much is in it, up to sixteen things; how
/// many kinds of thing, up to ten; and paint, up to six parts. Without a
/// house it is next to nothing. The numbers are mine.
pub fn quality(kinds: &[&str], painted: usize) -> f32 {
    let share = |count: usize, of: f32| (count as f32 / of).min(1.0);
    let furniture: Vec<&str> = kinds.iter().copied().filter(|kind| !is_house(kind) && !in_a_wall(kind)).collect();
    let mut distinct: Vec<&str> = furniture.clone();
    distinct.sort_unstable();
    distinct.dedup();
    if !kinds.iter().any(|kind| is_house(kind)) {
        return 1.0 + 0.5 * share(furniture.len(), 10.0);
    }
    let door = if kinds.iter().any(|kind| is_door(kind)) { 0.25 } else { 0.0 };
    (2.0 + 1.5 * share(furniture.len(), 16.0) + 0.75 * share(distinct.len(), 10.0) + 0.5 * share(painted, 6.0) + door).min(5.0)
}

/// The stars someone of the computer's gives a house of `quality`, with
/// `roll` thrown from 0 up to 1 for each house it rates: a spread of a
/// star and a fifth either way round the quality, never a threshold
/// (Hajun's rule for the computer's players: "nothing is a definite
/// if-then").
pub fn stars(quality: f32, roll: f32) -> u8 {
    let spread = (roll.clamp(0.0, 1.0) - 0.5) * 2.4;
    (quality + spread).round().clamp(1.0, f32::from(crate::rules::MOST_STARS)) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_purse_is_one_of_sixteen_from_a_hundred_thousand_to_a_hundred_and_fifty_whatever_the_theme() {
        let purses: Vec<u32> = (0..=255u8).map(budget).collect();
        assert_eq!(purses.iter().min(), Some(&LEAST));
        assert_eq!(purses.iter().max(), Some(&MOST));
        assert!(purses.iter().all(|purse| purse % 1_000 == 0));
        let mut each: Vec<u32> = purses.clone();
        each.sort_unstable();
        each.dedup();
        assert_eq!(each.len(), 16);
        // Every theme (the lot's low half) comes with every purse.
        for theme in 0..16u8 {
            let with: Vec<u32> = (0..16u8).map(|high| budget(high << 4 | theme)).collect();
            assert_eq!(with, each);
        }
    }

    #[test]
    fn everything_that_stands_is_sold_for_what_it_is_worth_and_bought_back_for_all_of_it() {
        // Every one of them, the bench and the planter too since 2026-12-12
        // (95 until then): a game's shop is the town's.
        let things = bag::THINGS.iter().filter(|thing| thing.stands());
        assert_eq!(things.clone().count(), 97);
        for thing in things {
            assert_eq!(price(thing.kind), Some(thing.worth()));
        }
        assert_eq!(price(bag::CAR), None);
        // A house costs what its floors cost to unlock, whatever the town
        // sold it for (one of five floors was 50 gems, and an Epic's price
        // in coins here, until 2026-12-06).
        assert_eq!(price("square_house"), Some(0));
        assert_eq!(price("square_house_five_floor"), Some(1_000 + 3_000 + 5_000 + 10_000));
        assert_eq!(price("square_house_roofless_ten_floor"), Some(294_000));
        let mut bag = empty();
        assert_eq!(bag.floors, bag::Floors { square: 1, flat: 1 });
        let left = buy(&mut bag, "softcouch", 5_000).unwrap();
        assert_eq!(left, 5_000 - bag::Rarity::Rare.price());
        assert_eq!(bag.free("softcouch"), 1);
        assert_eq!(buy(&mut bag, bag::CAR, left), Err(No::Unknown));
        assert_eq!(sell(&mut bag, "softcouch", left), Ok(5_000));
        assert_eq!(sell(&mut bag, "softcouch", 5_000), Err(No::None));
        assert_eq!(bag.gems, 0);
    }

    #[test]
    fn a_game_s_house_is_chosen_not_bought_and_its_floors_come_out_of_the_purse() {
        let mut bag = empty();
        let (mut works, banked) = (bag::Workings::default(), bag::Banked::default());
        // No house is bought or sold, whatever is in the purse.
        for thing in bag::THINGS.iter().filter(|thing| is_house(thing.kind)) {
            assert_eq!(buy(&mut bag, thing.kind, MOST), Err(No::House), "{}", thing.kind);
            assert_eq!(sell(&mut bag, thing.kind, 0), Err(No::House), "{}", thing.kind);
        }
        assert_eq!(bag, empty());
        // One of one floor is chosen for nothing; the second floor is 1,000
        // out of the purse and the third 3,000, as in the town.
        let purse = budget(0);
        assert_eq!(bag::choose(&mut bag, &mut works, &banked, bag::Shape::Flat, 1, &[], &[]), Ok(Some(0)));
        assert_eq!(bag::choose(&mut bag, &mut works, &banked, bag::Shape::Flat, 2, &[], &[]), Err(No::Floor));
        let purse = bag.unlock(bag::Shape::Flat, 2, purse).unwrap();
        let purse = bag.unlock(bag::Shape::Flat, 3, purse).unwrap();
        assert_eq!(purse, LEAST - 4_000);
        assert_eq!(bag::choose(&mut bag, &mut works, &banked, bag::Shape::Flat, 3, &[], &[]), Ok(Some(0)));
        // What stands is what the server counts against the purse: the
        // same 4,000.
        let standing = bag.stands.iter().map(|stood| stood.kind.as_str());
        assert_eq!(cost(standing), 4_000);
        // A purse cannot unlock every floor of a house: nine of them come
        // to 194,000.
        assert!(bag::floors_worth(9) > MOST && bag::floors_worth(8) <= MOST);
    }

    #[test]
    fn whoever_comes_to_a_plot_stands_in_front_of_it_facing_it_and_nobody_where_another_does() {
        for seat in 0..GAME_SEATS {
            let (at, turn) = arrival(seat);
            assert!(at.z < -YARD_HALF, "{at}");
            assert!(at.x.abs() < YARD_HALF, "{at}");
            // On the island, 20 m round.
            assert!(at.length() < 19.0, "{at}");
            let ahead = turn * Vec3::NEG_Z;
            assert!(ahead.z > 0.999, "{ahead}");
            for other in 0..seat {
                assert!(arrival(other).0.distance(at) > 1.0);
            }
        }
    }

    #[test]
    fn what_is_painted_is_said_of_few_named_parts_each_once() {
        let coat = |part: &str| (part.to_string(), [1, 2, 3]);
        assert!(sound(&vec![coat("blanket"), coat("plain_wall@2")]));
        assert!(!sound(&vec![coat("blanket"), coat("blanket")]));
        assert!(!sound(&vec![coat("")]));
        assert!(!sound(&(0..=MOST_PARTS).map(|n| coat(&format!("part{n}"))).collect()));
    }

    #[test]
    fn the_computer_rates_a_furnished_painted_house_higher_than_a_bare_one_and_a_plot_with_no_house_lowest() {
        let bare = quality(&["square_house"], 0);
        let empty = quality(&[], 0);
        let mut furnished = vec!["square_house_two_floor", "classic_door", "square_window"];
        furnished.extend(["bed", "couch", "table", "chair", "chair", "stove", "refrigerator", "toilet", "bathtub", "desk", "lamp_with_shade", "potted_plant", "flowers", "rug", "tv", "dresser"]);
        let rich = quality(&furnished, 8);
        assert!(empty < bare && bare < rich, "{empty} {bare} {rich}");
        assert!(rich <= 5.0);
        assert_eq!(empty, 1.0);
        // A spread round it, never past the ends.
        assert_eq!(stars(rich, 0.0), 4);
        assert_eq!(stars(rich, 0.999), 5);
        assert_eq!(stars(empty, 0.0), 1);
        assert_eq!(stars(empty, 0.999), 2);
        assert_eq!(stars(3.0, 0.5), 3);
    }

    #[test]
    fn a_design_is_picked_for_the_theme_within_the_purse_and_not_twice_while_others_are_left() {
        let all = designs();
        for design in all {
            assert!(design.cost() <= MOST, "a design costs {}", design.cost());
            assert!(design.things.first().is_some_and(|(kind, _)| is_house(kind)), "{design:?}");
            assert_eq!(design.things.iter().filter(|(kind, _)| is_house(kind)).count(), 1);
            for (kind, at) in design.things {
                assert!(price(kind).is_some(), "{kind}");
                assert!(bag::sound(at), "{kind} {at:?}");
            }
            for &(thing, part, _) in design.coats {
                assert!(usize::from(thing) < design.things.len());
                assert!(bag::part_named(part));
            }
        }
        if all.is_empty() {
            assert_eq!(pick(0, MOST, 7, &[]), None);
            return;
        }
        let mut taken = Vec::new();
        for roll in 0..all.len() as u64 {
            let picked = pick(all[0].theme, MOST, roll * 7919, &taken).expect("a design");
            if taken.len() < all.len() {
                assert!(!taken.contains(&picked));
            }
            taken.push(picked);
        }
        assert!(pick(all[0].theme, 0, 1, &[]).is_none());
    }

    #[test]
    fn a_house_a_door_and_a_window_are_told_apart_by_their_kinds() {
        assert!(is_house("square_house") && is_house("wide_roof_house") && is_house("square_house_roofless_ten_floor"));
        assert!(!is_house("softcouch"));
        for kind in ["classic_door", "classic_door_with_window", "classic_double_door", "glass_door", "glass_double_door", "square_window", "wide_window"] {
            assert!(in_a_wall(kind), "{kind}");
        }
        assert!(is_door("classic_door_with_window") && !is_door("wide_window"));
        assert!(!in_a_wall("chair") && !in_a_wall("square_house"));
    }
}
