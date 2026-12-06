//! The house of your plot changed, and the first chosen (since 2026-12-06),
//! as its two windows ask (`super::window`).
//!
//! A change waits for the shapes of the two houses ([`Looked`]) and for
//! the size of everything that stands on the plot, then works out what goes
//! back into the bag and what is kept somewhere else ([`super::plan`]);
//! with anything going back it waits again for its owner's yes, in a box
//! that says how many things will; and then it is done, by the bag's rules,
//! here and, online, by the server, which is told what was worked out here
//! (`crate::bag::Bag::choose_house`). The new house stands where the old one
//! did, under its number, and `super::super::stand` raises it and what
//! stays.
//!
//! A change that would be refused is tried first on copies of the bag, as
//! it would be done, and why it would not be is said at once, before
//! anything asks ([`Said`]).
//!
//! The first house, chosen out of its window, stands in the middle of the
//! plot (`roundtown_net::bag::MIDDLE`), and is picked up in edit mode as soon as it is
//! there ([`Lifting`]; Hajun, 2026-12-05: "the house should spawn in a
//! movable mode, in house edit mode"): let go of where it cannot stand, it
//! goes back there.

use bevy::prelude::*;
use roundtown_net::Ask;
use roundtown_net::bag::{No, Shape, choose};

use super::super::stand::{Home, Mine, Stood};
use super::super::{Bounds, Ghost, Mount, PIECES, Piece, Rooms, Span, Stock};
use super::look::Looked;
use super::{Plan, Thing, plan};
use crate::Player;
use crate::bag::Bag;
use crate::customize::Customize;
use crate::editor::{Edit, EditMenu};
use crate::lobby::Balance;
use crate::net::Online;
use crate::ui::ui;

/// How long a change waits, at the most, for everything that stands on the
/// plot to have its size known, before it is worked out with what is: what
/// goes in a wall and is not there to look at goes back into the bag, and
/// anything else not there stays as it is.
const WAITS_AT_MOST: f32 = 2.0;

/// How long the first house, just chosen, is waited for to stand, to be
/// picked up ([`Lifting`]).
pub(super) const LIFTS_WITHIN: f32 = 5.0;

/// How long what was refused is said across the screen, when no window of
/// the house is up to say it in ([`Said`]).
pub(super) const SAID_SECS: f32 = 2.5;

/// A change of the house of your plot on its way, if one is.
#[derive(Resource, Default)]
pub(crate) struct Changing(pub(crate) Option<Change>);

/// A change of the house of your plot: to one of `shape` with `floors`
/// floors.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Change {
    pub(crate) shape: Shape,
    pub(crate) floors: u8,
    /// What it does to what stands on the plot, once worked out.
    plan: Option<Plan>,
    /// Whether it is to be done: at once with nothing going back, and
    /// otherwise once its owner has said yes to it ([`Change::sure`]).
    sure: bool,
    /// How long it has waited for the sizes of things.
    waited: f32,
}

impl Change {
    pub(crate) fn to(shape: Shape, floors: u8) -> Self {
        Self {
            shape,
            floors,
            plan: None,
            sure: false,
            waited: 0.0,
        }
    }

    /// What it puts back into the bag, while it waits for its owner's yes
    /// to that: for the box that asks.
    pub(crate) fn asks(&self) -> Option<&[u32]> {
        self.plan
            .as_ref()
            .filter(|plan| !self.sure && !plan.back.is_empty())
            .map(|plan| plan.back.as_slice())
    }

    /// Its owner has said yes to it.
    pub(crate) fn sure(&mut self) {
        self.sure = true;
    }
}

/// Why what was pressed was not done, to be said (since 2026-12-06, the
/// coordinator's fix: across the screen it was under the window): in a box
/// in whichever window of the house is up, or across the screen with none
/// up (`super::window`).
#[derive(Resource, Default)]
pub(crate) struct Said(pub(crate) Option<String>);

/// The first house has been chosen, and is to be picked up in edit mode as
/// soon as it stands: for so many seconds more.
#[derive(Resource, Default)]
pub(crate) struct Lifting(pub(crate) Option<f32>);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Changing>()
        .init_resource::<Lifting>()
        .init_resource::<Said>()
        .add_systems(Update, (work_out, apply, lift).chain().before(crate::editor::EditSystems));
}

/// Works out what a change of the house does to what stands on the plot,
/// once the shapes of both houses and the sizes of those things are known,
/// and tries it on copies: refused, it is dropped and why is said.
#[allow(clippy::too_many_arguments)]
fn work_out(
    time: Res<Time>,
    mut changing: ResMut<Changing>,
    mut said: ResMut<Said>,
    bag: Res<Bag>,
    stock: Res<Stock>,
    mut looked: ResMut<Looked>,
    mine: Query<(&Piece, &Stood, Option<&Bounds>, Option<&Span>), With<Mine>>,
    mut commands: Commands,
) {
    let Some(mut change) = changing.0.take_if(|change| change.plan.is_none()) else {
        return;
    };
    // Nothing to change from (the first house is chosen, not changed), or
    // nothing to change to: nothing is done.
    let (Some(house), Some(kind)) = (bag.has.house(), change.shape.kind(change.floors)) else {
        return;
    };
    if house.kind == kind {
        return;
    }
    let old = looked.want(&mut commands, &stock, &house.kind);
    let new = looked.want(&mut commands, &stock, kind);
    change.waited += time.delta_secs();
    let mut things = Vec::new();
    // What stands and is not there to look at, or not yet as big as it is.
    let mut missing = Vec::new();
    for stood in bag.has.stands.iter().filter(|stood| stood.id != house.id) {
        let Some(def) = PIECES.iter().find(|def| def.kind == stood.kind) else {
            continue;
        };
        let seen = mine
            .iter()
            .find(|(piece, of, ..)| of.id == stood.id && piece.def.kind == stood.kind)
            .and_then(|(_, _, bounds, span)| Some((*bounds?, span.copied())));
        match seen {
            Some((bounds, span)) => things.push(Thing {
                id: stood.id,
                def,
                at: stood.at,
                bounds,
                span,
            }),
            None => missing.push((stood.id, def.on_wall())),
        }
    }
    let waits = !missing.is_empty() && change.waited < WAITS_AT_MOST;
    let (Some(old), Some(new), false) = (looked.get(&house.kind).filter(|_| old), looked.get(kind).filter(|_| new), waits) else {
        changing.0 = Some(change);
        return;
    };
    let mut worked_out = plan(old, new, house.at, &things);
    worked_out.back.extend(missing.iter().filter(|(_, on_wall)| *on_wall).map(|(id, _)| *id));
    worked_out.back.sort_unstable();
    // As it would be done, on copies: what it would be refused for is said
    // now, rather than after a yes to what goes back.
    let (mut has, mut works) = (bag.has.clone(), bag.workings.clone());
    if let Err(no) = choose(&mut has, &mut works, &bag.banked, change.shape, change.floors, &worked_out.back, &worked_out.moved) {
        said.0 = why(no);
        return;
    }
    change.sure = worked_out.back.is_empty();
    change.plan = Some(worked_out);
    changing.0 = Some(change);
}

/// Does a change of the house that has been worked out, and is to be.
fn apply(
    mut changing: ResMut<Changing>,
    online: Res<Online>,
    mut bag: ResMut<Bag>,
    mut asks: MessageWriter<Ask>,
    mut me: Query<&mut Balance, With<Player>>,
    mut said: ResMut<Said>,
) {
    let Some(change) = changing.0.take_if(|change| change.sure && change.plan.is_some()) else {
        return;
    };
    let plan = change.plan.unwrap_or_default();
    let done = bag.choose_house(online.is(), &mut asks, change.shape, change.floors, &plan.back, &plan.moved);
    paid_or_said(done, online.is() && bag.speaks(), &mut me, &mut said);
}

/// What came of choosing a house (`crate::bag::Bag::choose_house`): a Wide
/// Roof House's price paid back, here when nobody else pays it (offline:
/// online the server does, and says what your balance is), or why it was
/// not done, to be said ([`Said`]).
pub(super) fn paid_or_said(done: Result<Option<u32>, No>, server_pays: bool, me: &mut Query<&mut Balance, With<Player>>, said: &mut Said) {
    match done {
        Ok(Some(coins)) if coins > 0 && !server_pays => {
            if let Ok(mut balance) = me.single_mut() {
                balance.0 = balance.0.saturating_add(coins);
            }
        }
        Ok(_) => {}
        Err(no) => said.0 = why(no),
    }
}

/// Why a house was not chosen or changed, or its floor not unlocked, in the
/// file's words: the bin's, the storage's and the shop's. Nothing for what
/// no press of its windows comes to.
fn why(no: No) -> Option<String> {
    let words = &ui().words;
    let why = match no {
        No::Banked => &words.storage.not_empty,
        No::Full => &words.storage.no_room,
        No::Coins => &words.bag.no_coins,
        _ => {
            warn!("the house was not changed: {no:?}");
            return None;
        }
    };
    Some(why.clone())
}

/// Picks up the first house in edit mode as soon as it stands, its model
/// ready: as a tap on it would in edit mode, by its own plot.
#[allow(clippy::too_many_arguments)]
fn lift(
    time: Res<Time>,
    mut lifting: ResMut<Lifting>,
    bag: Res<Bag>,
    home: Res<Home>,
    houses: Query<(Entity, &Piece, &Stood), (With<Mine>, With<Rooms>, With<Bounds>, Without<Ghost>)>,
    (mut menu, mut customize): (ResMut<EditMenu>, ResMut<Customize>),
    mut edits: MessageWriter<Edit>,
) {
    let Some(left) = lifting.0.as_mut() else {
        return;
    };
    *left -= time.delta_secs();
    let out_of_time = *left <= 0.0;
    let house = bag.has.house().map(|house| house.id).and_then(|id| {
        houses
            .iter()
            .find(|(_, piece, stood)| stood.id == id && piece.def.mount == Mount::House)
            .map(|(house, ..)| house)
    });
    match house {
        Some(house) => {
            lifting.0 = None;
            // From further off than edit mode reaches, it stays where it
            // stands.
            if home.near {
                customize.begin();
                menu.open_on(house);
                edits.write(Edit::Opened(house));
            }
        }
        None if out_of_time => lifting.0 = None,
        None => {}
    }
}
