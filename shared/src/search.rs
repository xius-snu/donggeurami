//! Searching for a game while you stand in the town (since 2026-11-30;
//! Hajun: "right now, when u click a game, u go into a new map right away
//! and waits. but i want to change it so when u click a game, u stay in the
//! lobby, but it shows "Searching (1/4)" and a cancel button on the right
//! ... and after 10 second elapsed time with no new player joining, it will
//! fill the rest with bot and say Game Found! ... and then u go into the
//! waiting room for bridge wars with the 5 sec countown, or the location
//! choosing phase in knock off, skipping the bot joining stage altogether,
//! so players cannot rly easily tell they are bot just by how they joined
//! the game cuz everyone joins same time").
//!
//! A game chosen seats you in it as it always has, fee and all, but leaves
//! your body where it stands in the town while the game waits for people
//! ([`Search::Looking`]). Once nobody has come for the game's wait (10
//! seconds), or every seat is a person's, the computer takes every seat
//! left in the one moment ([`Search::Found`]), and after [`FOUND_SECS`]
//! everyone of the people goes in together, into the game's waiting room
//! and its countdown: the computer's players are there as they arrive,
//! none seen coming in after them. Given up ([`crate::Ask::Leave`]) or let
//! go, it is over ([`Search::Over`]), the fee given back.
//!
//! What a device is told of it ([`crate::Tell::Search`]) goes only to an
//! app that asked ([`crate::Ask::Searching`]): an app from before is seated
//! the same, its black screen lifting on the town meanwhile, and is moved
//! into the game with everyone else.

use serde::{Deserialize, Serialize};

use crate::Minigame;

/// How long "Game Found!" is up before everyone goes in, in seconds: from
/// the last seat taken to the people moved into the game (mine).
pub const FOUND_SECS: f32 = 1.5;

/// Where your search for a game stands.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Search {
    /// Seated in `game`, standing in the town: `people` of its `seats`
    /// found so far, you among them. Told again as either changes.
    Looking { game: Minigame, people: u8, seats: u8 },
    /// Every seat taken, `seats` of them: you go in a moment from now
    /// ([`FOUND_SECS`]).
    Found { game: Minigame, seats: u8 },
    /// Searching no longer, and not going in: given up, turned away, or
    /// the game gone. Going in says itself, by the game's own word as
    /// ever (`Tell::Seated`, `Tell::Entered`, `Tell::Joined`).
    Over,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_a_search_stands_goes_over_the_wire_in_a_few_bytes() {
        for search in [
            Search::Looking {
                game: Minigame::BridgeWars,
                people: 3,
                seats: 8,
            },
            Search::Found {
                game: Minigame::KnockOff,
                seats: 4,
            },
            Search::Over,
        ] {
            let bytes = postcard::to_allocvec(&search).unwrap();
            assert!(bytes.len() <= 4, "{search:?}: {bytes:?}");
            assert_eq!(postcard::from_bytes::<Search>(&bytes).unwrap(), search);
        }
        // "Game Found!" is up a moment, not a wait of its own.
        assert!(FOUND_SECS > 0.5 && FOUND_SECS < 3.0);
    }
}
