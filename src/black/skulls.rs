//! Skulls as this device shows them (since 2026-12-15, Hajun's: what the
//! Black Market is paid in, earned by kills, "a fifth row under
//! amethyst"): the row is the HUD's (`hud::spawn_arena_bar`, its picture
//! `hud/black.rs`'s `skull`), its count `arena::Resources::count`'s, in
//! halves shown "2.5", or "3" when whole; here, the "+1" that comes up
//! beside it as more come in, and the line said across the screen the
//! first time in a game you have a whole one to spend.
//!
//! Both go by what you hold alone, offline your own purse and online the
//! server's word of it: nothing new is sent for them. The rules are
//! `roundtown_net::bridge_wars::black::skulls`.

use bevy::prelude::*;
use roundtown_net::Item;

use crate::arena::{Alert, Line, Resources, alert};
use crate::hud;
use crate::ui::{fill, ui};

/// Whether "+1", "+0.5" or "+2" comes up beside your skulls as more come
/// in (mine, offered with the row in the mock-up he chose).
pub(crate) const POPS: bool = true;
/// Whether "Spend skulls at the Black Market" is said across your screen
/// the first time in a game you have a whole skull, enough for the
/// cheapest of its things (mine).
pub(crate) const HINT: bool = true;

/// How big a "+1" is written, in vmin: a little smaller than the counts.
const POP_TEXT: f32 = 2.9;
/// How long it is up, in seconds, from when it fades, and how far it
/// rises meanwhile, in vmin.
const POP_SECS: f32 = 1.4;
const POP_FADES: f32 = 0.7;
const POP_RISE: f32 = 2.6;
/// How far right of the row's end it stands, in vmin.
const POP_OUT: f32 = 0.4;

/// The fifth row top left in Bridge Wars, your skulls'
/// (`hud::spawn_arena_bar`).
#[derive(Component)]
pub(crate) struct SkullRow;

/// A "+1" beside your skulls, and how long it has been up.
#[derive(Component)]
struct Pop {
    age: f32,
}

/// The words of a [`Pop`], to fade.
#[derive(Component)]
struct PopWords;

/// The line said once a game, "Spend skulls at the Black Market", taken
/// down as a shop's window opens (`market::ShopWindow`), whose title it
/// would lie over: whoever is at a stand has no more need of it.
#[derive(Component)]
struct Hint;

/// What you held of skulls the frame before, in halves, and whether this
/// game's line has been said.
#[derive(Default)]
struct Seen {
    held: u16,
    hinted: bool,
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, (watch, rise, hint_away).chain());
}

/// Watches what you hold of skulls while the row is up: as it grows, a
/// "+1" for what came, in place of one still up; and the first time in a
/// game you have a whole one, the line. A row put up afresh is a game
/// begun: what you hold then is where it starts from.
#[allow(clippy::too_many_arguments)]
fn watch(
    stock: Option<Res<Resources>>,
    rows: Query<Entity, With<SkullRow>>,
    new_rows: Query<(), Added<SkullRow>>,
    pops: Query<Entity, With<Pop>>,
    alerts: Query<Entity, With<Alert>>,
    mut images: ResMut<Assets<Image>>,
    mut seen: Local<Seen>,
    mut commands: Commands,
) {
    let (Some(stock), Ok(row)) = (stock, rows.single()) else {
        return;
    };
    let held = stock.held[Item::Skull.index()];
    if !new_rows.is_empty() {
        *seen = Seen { held, hinted: false };
        return;
    }
    if held == seen.held {
        return;
    }
    let came = held.saturating_sub(seen.held);
    seen.held = held;
    if came == 0 {
        return;
    }
    if POPS {
        for old in &pops {
            commands.entity(old).try_despawn();
        }
        pop(&mut commands, row, came);
    }
    if HINT && !seen.hinted && held >= roundtown_net::bridge_wars::black::skulls::HALVES {
        seen.hinted = true;
        for old in &alerts {
            commands.entity(old).try_despawn();
        }
        let hint = alert(&mut commands, &mut images, &Line::plain(&ui().words.arena.skulls_hint));
        commands.entity(hint).insert(Hint);
    }
}

/// Takes the line down while a shop's window is up.
fn hint_away(windows: Query<(), With<crate::market::ShopWindow>>, hints: Query<Entity, With<Hint>>, mut commands: Commands) {
    if windows.is_empty() {
        return;
    }
    for hint in &hints {
        commands.entity(hint).try_despawn();
    }
}

/// Puts "+1" up just right of the skulls' row, for `halves` that came.
fn pop(commands: &mut Commands, row: Entity, halves: u16) {
    let file = ui();
    let said = fill(&file.words.arena.skulls_won, &[("skulls", &Item::Skull.shown(halves))]);
    let up = commands
        .spawn((
            ChildOf(row),
            Pop { age: 0.0 },
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(100.0),
                top: Val::ZERO,
                bottom: Val::ZERO,
                margin: UiRect::left(Val::VMin(POP_OUT)),
                align_items: AlignItems::Center,
                ..default()
            },
            UiTransform::default(),
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((ChildOf(up), PopWords, hud::words(said, POP_TEXT, file.colours.text)));
}

/// Rises each "+1", fades it after a while, and takes it away. Written
/// only as it changes.
fn rise(
    time: Res<Time>,
    mut pops: Query<(Entity, &mut Pop, &mut UiTransform, &Children)>,
    mut words: Query<(&mut TextColor, &mut TextShadow), With<PopWords>>,
    mut commands: Commands,
) {
    if pops.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let file = ui();
    let (ink, shadow) = (file.colours.text, file.colours.text_shadow);
    for (entity, mut pop, mut transform, children) in &mut pops {
        pop.age += dt;
        let share = pop.age / POP_SECS;
        if share >= 1.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        // Up quickly and then slowly, as the coins' "+400" rises.
        let up = POP_RISE * (1.0 - (1.0 - share) * (1.0 - share));
        let wanted = UiTransform::from_translation(Val2::new(Val::ZERO, Val::VMin(-up)));
        if *transform != wanted {
            *transform = wanted;
        }
        let left = 1.0 - ((pop.age - POP_FADES) / (POP_SECS - POP_FADES)).clamp(0.0, 1.0);
        for child in children.iter() {
            let Ok((mut colour, mut shade)) = words.get_mut(child) else {
                continue;
            };
            let wanted = ink.with_alpha(ink.alpha() * left);
            if colour.0 != wanted {
                colour.0 = wanted;
            }
            let wanted = shadow.with_alpha(shadow.alpha() * left);
            if shade.color != wanted {
                shade.color = wanted;
            }
        }
    }
}
