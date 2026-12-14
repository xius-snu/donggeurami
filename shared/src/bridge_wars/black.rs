//! The Black Market (since 2026-12-13; Hajun: "there is also modification
//! to the 2 bridgewars map, and it has a black market stall near the center
//! of the map. they should contain these items ... black market item - 4
//! of these items should be chosen at random on each game with no separate
//! anouncement"): which four of its nine things ([`Utility::BLACK`]) its
//! stall sells in a game ([`stock`]), and, a file to each, the rules of
//! the nine themselves, which both the server and a device offline play
//! by. **Eight of the nine are sold since 2026-12-14**: the Lucky Box is
//! off ([`LUCKY_SOLD`], Hajun's).
//!
//! **The stall** is [`super::Shop::BlackMarket`], at the map's
//! [`crate::Layout::black_market`]; it sells for amethyst only
//! ([`super::price`]), and only this game's four ([`super::Outfits::sold`],
//! which the server and a device offline both buy through). The four are
//! thrown by whoever runs the game as it makes it, every four of those it
//! may sell ([`sold`]) as likely as any other, and said to each device with
//! its seat
//! (`Tell::Seated`, `Tell::Back`): nowhere on the screen but on the
//! stall's own cards.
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
pub mod slam;
// The Knight's and the Graveyard's zombies' one mind (the `minions` lane's).
pub mod walkers;

/// How many of the nine the stall sells in a game (Hajun: "4 of these
/// items").
pub const STOCK: usize = 4;

/// The four the stall sells in a game, in [`Utility::BLACK`]'s order.
pub type Stock = [Utility; STOCK];

/// Whether the stall may sell the Lucky Box: **off since 2026-12-14**
/// (Hajun, having played the Black Market that morning: "remove lucky box
/// item from black market - i think that doesnt add much content"). Off, no
/// game's four has it ([`stock`]), so nobody comes by one: the box itself,
/// what opens it and what it gives are all kept, here, on the server, on a
/// device and in the computer's players, and the test knob may still name
/// it ([`stock_named`]). On, it is one of the nine again, as likely as any.
/// (Until then: "The Lucky Box may be one of the four", the integrator's.)
pub const LUCKY_SOLD: bool = false;

/// The things the stall may sell in a game, in [`Utility::BLACK`]'s order:
/// the nine, but the Lucky Box while it is off ([`LUCKY_SOLD`]).
pub fn sold() -> Vec<Utility> {
    Utility::BLACK.into_iter().filter(|utility| LUCKY_SOLD || *utility != Utility::LuckyBox).collect()
}

/// The four of a game, thrown by `dice` (each roll from 0 up to 1): every
/// four of those the stall may sell ([`sold`]) as likely as any other. In
/// the order of [`Utility::BLACK`], whatever order they were thrown in, so
/// that the stall's cards stand in one order.
pub fn stock(dice: &mut dyn FnMut() -> f32) -> Stock {
    let mut pool = sold();
    // The first four of a shuffle (Fisher and Yates'), each place taking
    // one of those not yet taken, as likely as another.
    for place in 0..STOCK {
        let left = pool.len() - place;
        let pick = place + ((dice().clamp(0.0, 1.0) * left as f32) as usize).min(left - 1);
        pool.swap(place, pick);
    }
    let mut four: Stock = [pool[0], pool[1], pool[2], pool[3]];
    four.sort_by_key(|utility| place_of(*utility));
    four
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

/// Four of the nine named in `names`, by commas between (`"slam,dart,emp,
/// knight"`, in any order): four different ones of [`NAMES`], or nothing.
pub fn stock_named(names: &str) -> Option<Stock> {
    let named: Vec<Utility> = names.split(',').map(named).collect::<Option<_>>()?;
    let mut four: Stock = named.try_into().ok()?;
    four.sort_by_key(|utility| place_of(*utility));
    four.windows(2).all(|pair| pair[0] != pair[1]).then_some(four)
}

/// The test knob that has every game's stall sell the same four
/// (`RT_ARENA_STOCK=slam,dart,emp,knight`), so that a lane can look at its
/// own thing: read by the server as it makes a game and by a device as it
/// makes one offline. **Never on the VM.** Nothing, as on the VM, when it
/// is not set or does not name four different ones of the nine.
pub const STOCK_KNOB: &str = "RT_ARENA_STOCK";

/// The four [`STOCK_KNOB`] names, if it is set and names four.
pub fn stock_knob() -> Option<Stock> {
    std::env::var(STOCK_KNOB).ok().and_then(|names| stock_named(&names))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_four_of_those_sold_is_as_likely_as_any_other_and_the_lucky_box_is_in_none() {
        // 70 fours there are of eight (126 of nine, with the Lucky Box
        // sold); thrown 400 times over for each, each comes about 400
        // times (its spread about 20).
        let sold = sold();
        assert_eq!(sold.len(), if LUCKY_SOLD { 9 } else { 8 });
        assert_eq!(sold.contains(&Utility::LuckyBox), LUCKY_SOLD);
        let fours = (0..4).fold(1, |fours, taken| fours * (sold.len() - taken) / (taken + 1));
        assert_eq!(fours, if LUCKY_SOLD { 126 } else { 70 });
        let mut dice = crate::bots::Dice::new(13);
        let mut seen = std::collections::HashMap::new();
        let throws = fours * 400;
        for _ in 0..throws {
            let four = stock(&mut || dice.roll());
            // Four different ones of the nine, in the nine's order.
            assert!(four.iter().all(|utility| utility.black()));
            assert!(four.windows(2).all(|pair| place_of(pair[0]) < place_of(pair[1])), "{four:?}");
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
        assert_eq!(stock(&mut || 0.0), [Utility::Slam, Utility::RcBomb, Utility::Dart, Utility::Emp]);
        let high = stock(&mut || 1.0);
        assert!(high.windows(2).all(|pair| pair[0] != pair[1]), "{high:?}");
    }

    #[test]
    fn the_test_knob_names_four_different_ones_of_the_nine_in_any_order() {
        assert_eq!(
            stock_named("slam,dart,emp,knight"),
            Some([Utility::Slam, Utility::Dart, Utility::Emp, Utility::Knight])
        );
        assert_eq!(
            stock_named(" Grip, lucky,GIANT ,rc"),
            Some([Utility::RcBomb, Utility::Giant, Utility::LuckyBox, Utility::Grip])
        );
        // Not three, nor five, nor one twice, nor anything else.
        assert_eq!(stock_named("slam,dart,emp"), None);
        assert_eq!(stock_named("slam,dart,emp,knight,grip"), None);
        assert_eq!(stock_named("slam,dart,emp,slam"), None);
        assert_eq!(stock_named("slam,dart,emp,fireball"), None);
        assert_eq!(stock_named(""), None);
        // A name to each of the nine, and back.
        for (name, utility) in NAMES.iter().zip(Utility::BLACK) {
            assert_eq!(named(name), Some(utility));
        }
    }
}
