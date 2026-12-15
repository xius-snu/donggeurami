//! The Black Market (since 2026-12-13; Hajun: "there is also modification
//! to the 2 bridgewars map, and it has a black market stall near the center
//! of the map. they should contain these items ... black market item - 4
//! of these items should be chosen at random on each game with no separate
//! anouncement"): what its stall sells of its nine things
//! ([`Utility::BLACK`]) in a game ([`stock`]), and, a file to each, the
//! rules of the nine themselves, which both the server and a device offline
//! play by. **Eight of the nine are sold since 2026-12-14**: the Lucky Box
//! is off ([`LUCKY_SOLD`], Hajun's). **And all eight in every game since
//! 2026-12-15** ([`ALL_SOLD`], Hajun's), where four of them were thrown for
//! each game until then.
//!
//! **The stall** is [`super::Shop::BlackMarket`], at the map's
//! [`crate::Layout::black_market`]; it sells for skulls only since
//! 2026-12-15 ([`skulls`], Hajun's; for amethyst only until then;
//! [`super::price`]), and only what this game's [`Stock`] has
//! ([`super::Outfits::sold`], which the server and a device offline both
//! buy through). Whoever runs the game decides it as it makes the game:
//! everything the stall may sell ([`sold`]), or, with [`ALL_SOLD`] off,
//! four of those thrown, every four as likely as any other ([`thrown`]);
//! and it is said to each device with its seat (`Tell::Seated`,
//! `Tell::Back`): nowhere on the screen but on the stall's own cards.
//!
//! **Each thing's own file** (`slam`, `rc`, `dart`, `emp`, `graveyard`,
//! `knight`, `giant`, `lucky`, `grip`) holds its rules: its numbers first
//! (from `specs/1213/ITEMS.md`, Hajun's words and the integrator's calls),
//! and what it does, with its tests. Each but the Lucky Box is filled by a
//! lane of its own after this frame (`specs/1213/CONTRACT-core.md`).

use crate::Utility;

pub mod dart;
pub mod emp;
pub mod giant;
pub mod graveyard;
pub mod grip;
pub mod knight;
pub mod lucky;
pub mod rc;
// What the stall is paid in since 2026-12-15: skulls, earned by kills.
pub mod skulls;
pub mod slam;
// The Knight's and the Graveyard's zombies' one mind (the `minions` lane's).
pub mod walkers;

/// Whether the stall sells everything it may ([`sold`]) in every game:
/// **on since 2026-12-15** (Hajun, after games in which nobody he played
/// with bought anything there: "ok lets change it so every game all 8
/// items are sold."). Off, four of them are thrown for each
/// game ([`thrown`]), as from 2026-12-13 (Hajun: "4 of these items should
/// be chosen at random on each game with no separate anouncement"); the
/// test knob may name any of the nine either way ([`stock_named`]).
pub const ALL_SOLD: bool = true;

/// How many of those it may sell the stall sells in a game while they are
/// thrown, [`ALL_SOLD`] off (Hajun, 2026-12-13: "4 of these items").
pub const THROWN: usize = 4;

/// What the stall sells in a game: some of the nine, each once, in
/// [`Utility::BLACK`]'s order whatever order they were named or thrown in,
/// so that the stall's cards stand in one order. All of those it may sell
/// since 2026-12-15 ([`ALL_SOLD`]), four until then, when it was four
/// things in a row (`[Utility; 4]`, protocol 39 and before). Kept, and
/// said to a device, as a bit to each of the nine, the first of them the
/// lowest; whatever else a number may have in it is nothing.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Stock(u16);

/// The nine, for [`Stock::iter`] to lend out for as long as anyone likes.
static NINE: [Utility; 9] = Utility::BLACK;

/// The bit of the nine's own `utility`, in a [`Stock`]: none for another.
fn bit(utility: Utility) -> Option<u16> {
    Utility::BLACK.iter().position(|black| *black == utility).map(|place| 1 << place)
}

impl Stock {
    /// Those of `kinds` that are of the nine, each once, whatever their
    /// order (anything else in it left out).
    pub fn of(kinds: &[Utility]) -> Stock {
        Stock(kinds.iter().filter_map(|kind| bit(*kind)).fold(0, |bits, bit| bits | bit))
    }

    /// Whether it has `utility`.
    pub fn contains(&self, utility: &Utility) -> bool {
        bit(*utility).is_some_and(|bit| self.0 & bit != 0)
    }

    /// What it has, in the nine's order, lent as an array's `iter` lends
    /// what is in it.
    pub fn iter(&self) -> impl Iterator<Item = &'static Utility> + use<> {
        let bits = self.0;
        NINE.iter().enumerate().filter(move |(place, _)| bits & (1 << place) != 0).map(|(_, kind)| kind)
    }

    /// How many of the nine it has.
    pub fn len(&self) -> usize {
        self.iter().count()
    }

    /// Whether it has none.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl std::fmt::Debug for Stock {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

/// Whether the stall may sell the Lucky Box: **off since 2026-12-14**
/// (Hajun, having played the Black Market that morning: "remove lucky box
/// item from black market - i think that doesnt add much content"). Off, no
/// game's stall sells it ([`stock`]), so nobody comes by one: the box
/// itself, what opens it and what it gives are all kept, here, on the
/// server, on a device and in the computer's players, and the test knob may
/// still name it ([`stock_named`]). On, it is one of the nine again, sold
/// as any other is. (Until then: "The Lucky Box may be one of the four",
/// the integrator's.)
pub const LUCKY_SOLD: bool = false;

/// The things the stall may sell in a game, in [`Utility::BLACK`]'s order:
/// the nine, but the Lucky Box while it is off ([`LUCKY_SOLD`]).
pub fn sold() -> Vec<Utility> {
    Utility::BLACK.into_iter().filter(|utility| LUCKY_SOLD || *utility != Utility::LuckyBox).collect()
}

/// What the stall sells in a game: everything it may ([`every`]), or, with
/// [`ALL_SOLD`] off, four of those thrown by `dice` ([`thrown`]). With
/// everything sold no die is thrown.
pub fn stock(dice: &mut dyn FnMut() -> f32) -> Stock {
    if ALL_SOLD { every() } else { thrown(dice) }
}

/// Everything the stall may sell ([`sold`]) as a game's stock: the eight
/// but the Lucky Box while it is off.
pub fn every() -> Stock {
    Stock::of(&sold())
}

/// Four of those the stall may sell ([`sold`]), thrown by `dice` (each
/// roll from 0 up to 1), every four as likely as any other: every game's
/// until 2026-12-15, and since then a game's with [`ALL_SOLD`] off.
pub fn thrown(dice: &mut dyn FnMut() -> f32) -> Stock {
    let mut pool = sold();
    // The first four of a shuffle (Fisher and Yates'), each place taking
    // one of those not yet taken, as likely as another.
    for place in 0..THROWN {
        let left = pool.len() - place;
        let pick = place + ((dice().clamp(0.0, 1.0) * left as f32) as usize).min(left - 1);
        pool.swap(place, pick);
    }
    Stock::of(&pool[..THROWN])
}

/// What a device is told the stall sells where there is no stock to tell:
/// never, in a game of Bridge Wars, which has its own from when it is
/// made. Everything ([`every`]), or, with [`ALL_SOLD`] off, the first four
/// of the nine ([`Utility::BLACK_FIRST`]).
pub fn unsaid() -> Stock {
    if ALL_SOLD { every() } else { Stock::of(&Utility::BLACK_FIRST) }
}

/// Where `utility` stands in [`Utility::BLACK`]: past the nine for any
/// other.
pub fn place_of(utility: Utility) -> usize {
    Utility::BLACK.iter().position(|black| *black == utility).unwrap_or(Utility::BLACK.len())
}

/// What each of the nine is called by the test knob `RT_ARENA_STOCK`
/// ([`stock_named`]), in [`Utility::BLACK`]'s order.
pub const NAMES: [&str; 9] = ["slam", "rc", "dart", "emp", "graveyard", "knight", "giant", "lucky", "grip"];

/// The one of the nine called `name` by the test knob ([`NAMES`]), its
/// capitals and the spaces round it as they may be.
pub fn named(name: &str) -> Option<Utility> {
    let name = name.trim().to_ascii_lowercase();
    NAMES.iter().position(|known| *known == name).map(|place| Utility::BLACK[place])
}

/// What `names` names, by commas between (`"slam,dart,emp,knight"`, in
/// any order): one or more different ones of [`NAMES`], or nothing. (Four
/// different ones, and only four, until 2026-12-15, when the stall began
/// to sell all it may in every game: [`ALL_SOLD`].)
pub fn stock_named(names: &str) -> Option<Stock> {
    let named: Vec<Utility> = names.split(',').map(named).collect::<Option<_>>()?;
    let stock = Stock::of(&named);
    (!named.is_empty() && stock.len() == named.len()).then_some(stock)
}

/// The test knob that has every game's stall sell what it names
/// (`RT_ARENA_STOCK=slam,dart,emp,knight`, or any other of the nine, as
/// many as it names: the Lucky Box too), so that a lane can look at its
/// own thing: read by the server as it makes a game and by a device as it
/// makes one offline, whether [`ALL_SOLD`] is on or off. **Never on the
/// VM.** Nothing, as on the VM, when it is not set or does not name one or
/// more different ones of the nine.
pub const STOCK_KNOB: &str = "RT_ARENA_STOCK";

/// What [`STOCK_KNOB`] names, if it is set and names any.
pub fn stock_knob() -> Option<Stock> {
    std::env::var(STOCK_KNOB).ok().and_then(|names| stock_named(&names))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_game_s_stall_sells_all_it_may_and_with_the_switch_off_four_thrown() {
        // All eight, the Lucky Box off (all nine with it sold), in every
        // game, whatever the dice, and none of them thrown.
        let every = every();
        assert_eq!(every.len(), if LUCKY_SOLD { 9 } else { 8 });
        assert_eq!(every.contains(&Utility::LuckyBox), LUCKY_SOLD);
        assert!(Utility::BLACK.iter().filter(|utility| **utility != Utility::LuckyBox).all(|utility| every.contains(utility)));
        assert_eq!(every.iter().copied().collect::<Vec<_>>(), sold());
        let mut thrown_dice = 0;
        let mut dice = crate::bots::Dice::new(15);
        for _ in 0..50 {
            let game = stock(&mut || {
                thrown_dice += 1;
                dice.roll()
            });
            if ALL_SOLD {
                assert_eq!(game, every);
            } else {
                assert_eq!(game.len(), THROWN);
                assert!(game.iter().all(|utility| every.contains(utility)), "{game:?}");
            }
        }
        assert_eq!(thrown_dice == 0, ALL_SOLD, "{thrown_dice} dice thrown");
        // Told where there is nothing to tell, what a game sells with no
        // dice.
        assert_eq!(unsaid(), if ALL_SOLD { every } else { Stock::of(&Utility::BLACK_FIRST) });
    }

    #[test]
    fn every_four_of_those_sold_is_as_likely_as_any_other_and_the_lucky_box_is_in_none() {
        // (Every game's four until 2026-12-15, and a game's since then with
        // `ALL_SOLD` off.) 70 fours there are of eight (126 of nine, with
        // the Lucky Box sold); thrown 400 times over for each, each comes
        // about 400 times (its spread about 20).
        let sold = sold();
        assert_eq!(sold.len(), if LUCKY_SOLD { 9 } else { 8 });
        assert_eq!(sold.contains(&Utility::LuckyBox), LUCKY_SOLD);
        let fours = (0..4).fold(1, |fours, taken| fours * (sold.len() - taken) / (taken + 1));
        assert_eq!(fours, if LUCKY_SOLD { 126 } else { 70 });
        let mut dice = crate::bots::Dice::new(13);
        let mut seen = std::collections::HashMap::new();
        let throws = fours * 400;
        for _ in 0..throws {
            let four = thrown(&mut || dice.roll());
            // Four different ones of the nine.
            assert!(four.iter().all(|utility| utility.black()));
            assert_eq!(four.len(), THROWN, "{four:?}");
            *seen.entry(four).or_insert(0u32) += 1;
        }
        assert_eq!(seen.len(), fours);
        for (four, count) in &seen {
            assert!((310..=490).contains(count), "{four:?} came {count} times of {throws}");
        }
        // Each of those sold in as many games as any other (half of them,
        // of eight); the Lucky Box, off, in none.
        for utility in Utility::BLACK {
            let games: u32 = seen.iter().filter(|(four, _)| four.contains(&utility)).map(|(_, count)| count).sum();
            let share = games as f32 / throws as f32;
            let due = if sold.contains(&utility) { 4.0 / sold.len() as f32 } else { 0.0 };
            assert!((share - due).abs() < 0.01, "{utility:?} in {share} of games");
        }
        // Dice at their ends throw four all the same.
        assert_eq!(thrown(&mut || 0.0), Stock::of(&[Utility::Slam, Utility::RcBomb, Utility::Dart, Utility::Emp]));
        assert_eq!(thrown(&mut || 1.0).len(), THROWN);
    }

    #[test]
    fn a_stock_is_some_of_the_nine_each_once_in_their_order_and_goes_over_the_wire_so() {
        let stock = Stock::of(&[Utility::Grip, Utility::Slam, Utility::Fireball, Utility::Slam, Utility::Knight]);
        // The nine's own, each once, in the nine's order; anything else
        // left out.
        assert_eq!(stock.iter().copied().collect::<Vec<_>>(), [Utility::Slam, Utility::Knight, Utility::Grip]);
        assert_eq!((stock.len(), stock.is_empty()), (3, false));
        assert!(stock.contains(&Utility::Knight) && !stock.contains(&Utility::Dart) && !stock.contains(&Utility::Fireball));
        assert_eq!(stock, Stock::of(&[Utility::Knight, Utility::Grip, Utility::Slam]));
        assert_eq!(format!("{stock:?}"), "[Slam, Knight, Grip]");
        assert!(Stock::of(&[]).is_empty() && Stock::of(&[Utility::Speed]).is_empty());
        assert_eq!(Stock::of(&Utility::BLACK).len(), 9);
        // Two bytes at the most, and back as it went; a number with more in
        // it than the nine is the nine's part of it.
        for stock in [every(), stock, Stock::of(&Utility::BLACK), Stock::default()] {
            let bytes = postcard::to_allocvec(&stock).unwrap();
            assert!(bytes.len() <= 2, "{stock:?}: {bytes:?}");
            assert_eq!(postcard::from_bytes::<Stock>(&bytes).unwrap(), stock);
        }
        let more: Stock = postcard::from_bytes(&postcard::to_allocvec(&0xffffu16).unwrap()).unwrap();
        assert_eq!((more.len(), more.iter().count()), (9, 9));
    }

    #[test]
    fn the_test_knob_names_one_or_more_different_ones_of_the_nine_in_any_order() {
        assert_eq!(
            stock_named("slam,dart,emp,knight"),
            Some(Stock::of(&[Utility::Slam, Utility::Dart, Utility::Emp, Utility::Knight]))
        );
        assert_eq!(
            stock_named(" Grip, lucky,GIANT ,rc"),
            Some(Stock::of(&[Utility::RcBomb, Utility::Giant, Utility::LuckyBox, Utility::Grip]))
        );
        // One, three, five, all nine (since 2026-12-15: four alone until
        // then).
        assert_eq!(stock_named("lucky"), Some(Stock::of(&[Utility::LuckyBox])));
        assert_eq!(stock_named("slam,dart,emp").map(|stock| stock.len()), Some(3));
        assert_eq!(stock_named("slam,dart,emp,knight,grip").map(|stock| stock.len()), Some(5));
        assert_eq!(stock_named(&NAMES.join(",")), Some(Stock::of(&Utility::BLACK)));
        // Not one twice, nor anything else, nor nothing.
        assert_eq!(stock_named("slam,dart,emp,slam"), None);
        assert_eq!(stock_named("slam,dart,emp,fireball"), None);
        assert_eq!(stock_named("slam,,dart"), None);
        assert_eq!(stock_named(""), None);
        // A name to each of the nine, and back.
        for (name, utility) in NAMES.iter().zip(Utility::BLACK) {
            assert_eq!(named(name), Some(utility));
        }
    }
}
