//! The Black Market's nine as this device draws and hears them (since
//! 2026-12-13; Hajun: "it has a black market stall near the center of the
//! map"): a file to each, each its lane's, its `plugin` already called
//! from here, whether the game is the server's or this device's own.
//!
//! What each does is elsewhere: offline `arena/black/`, online the
//! server's `arena/black/`; the rules both go by
//! `roundtown_net::bridge_wars::black`. Their pictures are
//! `hud/black.rs`'s, their words and colours `ui.ron`'s `black` block;
//! their stall is `market`'s and their buttons `utility`'s.

use bevy::prelude::*;

// Each of the nine, a file to each, each its lane's.
// Ground Slam.
pub(crate) mod slam;
// RC Bomb.
pub(crate) mod rc;
// Sleep Dart.
pub(crate) mod dart;
// EMP.
pub(crate) mod emp;
// Graveyard.
pub(crate) mod graveyard;
// Knight.
pub(crate) mod knight;
// Giant Potion.
pub(crate) mod giant;
// Lucky Box.
pub(crate) mod lucky;
// Lifeline (the Life Grip until 2026-12-15).
pub(crate) mod grip;
// What the stall is paid in since 2026-12-15: skulls, their "+1" and the
// line said the first time in a game you have one to spend.
pub(crate) mod skulls;

pub(crate) fn plugin(app: &mut App) {
    // Each of the nine's own, each on a line of its own.
    slam::plugin(app);
    rc::plugin(app);
    dart::plugin(app);
    emp::plugin(app);
    graveyard::plugin(app);
    knight::plugin(app);
    giant::plugin(app);
    lucky::plugin(app);
    grip::plugin(app);
    skulls::plugin(app);
}
