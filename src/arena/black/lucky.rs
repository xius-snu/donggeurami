//! The Lucky Box in a game this device runs, offline (since 2026-12-13;
//! `bmcore`'s, whole). Hajun's sheet: "each fills up 1 inventory slot
//! rather than stacking", and "on tap, the box disappears from ur items
//! slot and u get one random black market item from the total list of
//! black market items" (never a Lucky Box, mine, `ITEMS.md`); and the
//! words it says, "You got Giant Potion x1 from the Lucky Box!", small,
//! white, top middle, to whoever opened it alone.
//!
//! The rule is `roundtown_net::bridge_wars::black::lucky`'s
//! (`Outfits::open_lucky_box`), the server's the same
//! (`server/src/arena/black/lucky.rs`); what is said is `black/lucky.rs`'s,
//! told it here as [`Got`] for yours, online by the server
//! (`Tell::Lucky`).

use bevy::prelude::*;
use roundtown_net::Use;

use super::super::Game;
use super::BlackUsed;
use crate::black::lucky::Got;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, used);
}

/// Opens each Lucky Box used, on the button `slot` it is on, by whoever is
/// in `seat`: gone off it, and one of the other eight in its place or onto
/// that kind's button (`Outfits::open_lucky_box`, the dice this device's);
/// yours said across the top of your screen.
fn used(mut used: MessageReader<BlackUsed>, game: Option<ResMut<Game>>, mut got: MessageWriter<Got>) {
    let Some(mut game) = game else {
        used.clear();
        return;
    };
    for BlackUsed { seat, used, .. } in used.read().copied() {
        let Use::LuckyBox { slot } = used else {
            continue;
        };
        let Some(gift) = game.outfits.open_lucky_box(seat, usize::from(slot), &mut || fastrand::f32()) else {
            continue;
        };
        debug!("seat {seat} opened a Lucky Box: {gift:?}");
        if seat == game.me {
            got.write(Got(gift));
        }
    }
}
