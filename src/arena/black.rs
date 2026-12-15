//! The Black Market's nine in a game of Bridge Wars this device runs
//! itself, offline (since 2026-12-13; Hajun: "it has a black market stall
//! near the center of the map ... 4 of these items should be chosen at
//! random on each game with no separate anouncement"; and on 2026-12-15,
//! "ok lets change it so every game all 8 items are sold.").
//!
//! What its stall sells is decided as the game is made ([`thrown_stock`],
//! as the server decides its own: all eight since 2026-12-15, four thrown
//! until then) and kept in its `Outfits` (`Outfits::stock`, which refuses
//! the rest), and the stall's window reads it from [`BlackStock`], online
//! what the server said (`Tell::Seated`, `Tell::Back`).
//!
//! **How a use reaches its function** (`CONTRACT-core.md`): your button
//! (`utility`) writes `arena::Used::Black`, or the Giant Potion's
//! `Used::Potion`; `arena::use_things` hands the first, if
//! [`may_use`] allows it, on as a [`BlackUsed`] with the seat and where
//! its body stands; the computer's players' do the same out of
//! `arena::drive_bots` (`bots::Order::black`, none yet). Each thing's file
//! under `arena/black/` reads [`BlackUsed`] for its own kind and does
//! what it does, spending it (`Outfits::spend`) once it has been done;
//! nothing yet but the Lucky Box, the rest being each its lane's.

use bevy::prelude::*;
use roundtown_net::Use;
use roundtown_net::bridge_wars::Outfits;
use roundtown_net::bridge_wars::black as rules;

pub(crate) use rules::Stock;

use super::Game;

// Each of the nine, a file to each, each its lane's.
// Ground Slam.
mod slam;
// RC Bomb (its `Steer` written by `arena::drive_bots`).
pub(super) mod rc;
// Sleep Dart.
mod dart;
// EMP.
mod emp;
// Graveyard.
mod graveyard;
// Knight.
mod knight;
// Giant Potion.
mod giant;
// Lucky Box.
mod lucky;
// Lifeline (the Life Grip until 2026-12-15).
mod grip;
// The Knight's and the Graveyard's zombies, offline (the `minions` lane's).
mod walkers;

// The EMPs' rings of the game this device runs, for its computer's players
// to see (`arena::drive_bots`, the `bots` lane's, 2026-12-14).
pub(super) use emp::Offline as EmpsOffline;

/// What of the nine this game's Black Market sells, for its window
/// (`market`): offline the device's own game's, online what the server
/// said; none out of a game of Bridge Wars. Written only as it changes.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) struct BlackStock(pub(crate) Option<Stock>);

/// One of the nine used in a game this device runs (offline): by whom
/// (`seat`, yours or one of the computer's players'), with their body's
/// feet at `at`, and what was asked (`Use`, its heading and how far for
/// one that is aimed, which button for a Lucky Box). Read by the thing's
/// own file under `arena/black/`; it has not been spent yet.
#[derive(Message, Clone, Copy, Debug)]
pub(super) struct BlackUsed {
    pub(super) seat: usize,
    pub(super) at: Vec3,
    pub(super) used: Use,
}

/// What this device's own game's stall sells (`rules::stock`): all eight
/// since 2026-12-15, and with `rules::ALL_SOLD` off four thrown, every
/// four as likely as any other; or, for trying some of them out on
/// desktop, what `RT_ARENA_STOCK` names (`RT_ARENA_STOCK=slam,dart,emp,
/// knight`, as many as it names; the server has the same knob for its own
/// games, never on the VM).
pub(super) fn thrown_stock() -> Stock {
    rules::stock_knob().unwrap_or_else(|| rules::stock(&mut || fastrand::f32()))
}

/// Whether `seat` may use `used` at all, with `outfits` as they are
/// `elapsed` seconds into a fight that is on (its callers' to know), as
/// the server's `use_black` asks first: one of the nine with numbers that
/// make sense, with one of it held, and a Knight not while theirs lives
/// (Hajun's sheet: it "stays alive for 60s ... or until it dies"; one at
/// a time, its button doing nothing meanwhile, mine, `ITEMS.md`). What
/// else each asks is its own file's.
pub(super) fn may_use(outfits: &Outfits, elapsed: f32, seat: usize, used: Use) -> bool {
    let utility = used.utility();
    if !used.black() || !used.sane() || seat >= outfits.kits.len() {
        return false;
    }
    let kit = outfits.kit(seat);
    kit.held(utility) > 0 && !(utility == roundtown_net::Utility::Knight && kit.knighted(elapsed))
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<BlackStock>()
        .add_message::<BlackUsed>()
        .add_systems(Update, keep_stock);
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
    walkers::plugin(app);
}

/// Says what the game here sells ([`BlackStock`]), as it changes:
/// its own offline, the server's online, none with no game.
fn keep_stock(game: Option<Res<Game>>, mut stock: ResMut<BlackStock>) {
    stock.set_if_neq(BlackStock(game.and_then(|game| game.outfits.stock)));
}
