//! The Lucky Box on the server (since 2026-12-13; whole, `bmcore`'s): a
//! person's device asks it as `Use::LuckyBox { slot }`, and a bot's brain
//! as `Order::black`; [`Game::use_black`] hands either to
//! [`Game::use_lucky`], which opens it by the rule
//! (`roundtown_net::bridge_wars::black::lucky`, through
//! `Outfits::open_lucky_box`) with the game's dice, and tells the one who
//! opened it what it gave ([`flush`], `Tell::Lucky`): their device says so
//! across the top of their screen (`src/black/lucky.rs`). What is on their
//! buttons goes out to every device as everyone's kit does.

use super::super::*;

/// What a game keeps of its Lucky Boxes: nothing, a box being opened at
/// once.
#[derive(Default, Debug)]
pub(in crate::arena) struct State {}

/// What of a Lucky Box its room is told, out of `Game::events`.
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {
    /// The one in `seat` opened a box, which gave them one of `got`.
    Opened { seat: usize, got: Utility },
}

impl Game {
    /// The one in `seat` opens the Lucky Box on their button numbered
    /// `slot` (or, with none there, their first): it is gone, and one of
    /// the other eight is on their buttons in its place, thrown by the
    /// game's dice. Whether there was a box, and anything to give. Called
    /// only while the fight is on, for someone alive and not lying flat
    /// who holds one ([`Game::use_black`]).
    pub(in crate::arena) fn use_lucky(&mut self, seat: usize, at: Vec3, slot: usize) -> bool {
        let _ = at;
        let Some(got) = self.outfits.open_lucky_box(seat, slot, &mut || self.dice.f32()) else {
            return false;
        };
        debug!("Bridge Wars game {}: seat {seat} opened a Lucky Box, which gave {got:?}", self.id);
        self.events.push(Event::Black(black::Happened::Lucky(Happened::Opened { seat, got })));
        true
    }

    /// A frame of the fight for its Lucky Boxes: nothing to do.
    pub(in crate::arena) fn lucky_step(&mut self, dt: f32) {
        let _ = (dt, &mut self.black.lucky);
    }
}

/// Tells the one who opened a box what it gave them, their device alone,
/// as the thrower of a trap is told someone stepped on it: a person's whose
/// device is in the room, nobody's for a bot.
pub(in crate::arena) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    let _ = (commands, now);
    let room = game.room();
    match happened {
        Happened::Opened { seat, got } => {
            if !game.bot[seat]
                && !game.gone[seat]
                && let Ok((body, ..)) = bodies.get(game.seats[seat])
                && body.room == room
                && let Some(client) = body.client
            {
                tell(tells, client, Tell::Lucky { got });
            }
        }
    }
}
