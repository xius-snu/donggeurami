//! The Giant Potion in a game this device runs, offline (since
//! 2026-12-13; Hajun's sheet: "when u drink it, for 10 second, ur two
//! times as big, your punches knock 2x as far, you take half the
//! knockback, and u have 50 extra hp, but ur speed is 0.8x"). Its rules
//! are `roundtown_net::bridge_wars::black::giant`'s, the server's the same
//! (`server/src/arena/black/giant.rs`).
//!
//! It is drunk, as a potion is: your button writes
//! `arena::Used::Potion(Utility::Giant)`, which `arena::use_things` drinks
//! (`Outfits::drink`, which sets `Kit::giant_until`), and the computer's
//! players' `Order::drink` the same (`arena::drive_bots`): one function
//! for both. Whoever has drunk it wears `arena::Wears::giant` while it
//! lasts (`arena::dress`).
//!
//! Here: its health ([`health`]), 50 more as it is drunk and what is over
//! 100 gone as it ends, as the server does its own. The rest is where it
//! belongs for both hosts: the knock in `Shove::knock_by` (taken) and
//! where a blow is thrown (given: `start_punch`, `drive_bots`), the pace in
//! `read_player_input` and the computer's brain, and what is drawn,
//! online and offline, `black/giant.rs`'s.

use bevy::prelude::*;
use roundtown_net::bridge_wars::black::giant as rules;

use super::super::{Game, Health, spawn_healed};
use crate::Dead;
use crate::lobby::Seat;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, health);
}

/// Gives whoever has drunk a Giant Potion since the last frame 50 more
/// health, to 150, with the number floating off them as a heal's does;
/// and cuts what is over 100 off whoever has stopped being one, its while
/// up. Goes by the kits (until when each is a giant), as the server's
/// `Game::giant_step` does, kept for this game alone (`Game::id`).
fn health(
    game: Option<Res<Game>>,
    mut was: Local<(u32, Vec<u16>)>,
    mut bodies: Query<(&Seat, &Transform, &mut Health), Without<Dead>>,
    mut commands: Commands,
) {
    let Some(game) = game.filter(|game| !game.online && game.playing()) else {
        was.1.clear();
        return;
    };
    if was.0 != game.id {
        *was = (game.id, Vec::new());
    }
    let kits = &game.outfits.kits;
    was.1.resize(kits.len(), 0);
    for (seat, kit) in kits.iter().enumerate() {
        let until = if kit.giant(game.elapsed) { kit.giant_until } else { 0 };
        let before = was.1[seat];
        if until == before {
            continue;
        }
        was.1[seat] = until;
        let Some((_, at, mut health)) = bodies.iter_mut().find(|(of, ..)| of.0 == seat) else {
            continue;
        };
        if until > before {
            let had = health.left();
            health.make_room(rules::GIANT_MOST);
            health.top_up(rules::GIANT_HEALTH);
            let given = health.left() - had;
            debug!("seat {seat} is a giant until {until} s, {had:.0} health and {given:.0} more");
            if given > 0.0 {
                spawn_healed(&mut commands, at.translation, given);
            }
        } else if until == 0 {
            let kept = rules::shrunk(health.left());
            health.cut_to(kept);
            health.make_room(rules::most(false));
            debug!("seat {seat} is no longer a giant, {:.0} health", health.left());
        }
    }
}
