//! What a Lucky Box you open says (since 2026-12-13; `bmcore`'s, whole):
//! Hajun's sheet, "with small white text middle top notification of "You
//! got Giant Potion x1 from the Lucky Box!" sth like that" (gone after
//! three seconds, mine). To whoever opened it alone: online as the
//! server tells this device (`Tell::Lucky`, said to the opener's device
//! alone), offline as this device's own game does (`arena/black/lucky.rs`),
//! either as a [`Got`]. One line up at a time, the newest. Its words and colour are
//! `ui.ron`'s `black.lucky_got` and `black.lucky_colour`; the gift's name
//! its own block's (`market::black_name`).

use bevy::prelude::*;
use roundtown_net::{Tell, Utility};

use crate::builder::DIALOG_LAYER;
use crate::hud;
use crate::market;
use crate::ui::{fill, ui};

/// How big the line's words are, in hundredths of the screen's short
/// side: small, as Hajun asks, a little smaller than a line across the
/// screen about your group (`friends`' 4). Mine.
const SIZE: f32 = 3.2;
/// How far down the screen it stands, in hundredths of its height: in the
/// top bar's row, between your name and the minimap, and over the words
/// hung over a pad near you (at 13, one stood over a pad's on Mars).
/// Mine.
const DOWN: f32 = 8.0;
/// How long it is up, in seconds: "a few", mine.
const SECS: f32 = 3.0;
/// How long it takes to fade out at the end of that, in seconds. Mine.
const FADE: f32 = 0.5;

/// A Lucky Box of yours has given you this.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Got(pub(crate) Utility);

/// The line up, and how long it has been.
#[derive(Component)]
struct Said(f32);

pub(crate) fn plugin(app: &mut App) {
    app.add_message::<Got>().add_systems(Update, (hear, say, fade).chain());
}

/// What the server tells this device of its own Lucky Boxes.
fn hear(mut tells: MessageReader<Tell>, mut got: MessageWriter<Got>) {
    for tell in tells.read() {
        if let Tell::Lucky { got: gift } = tell {
            got.write(Got(*gift));
        }
    }
}

/// Puts the line up for each [`Got`], taking down the one before.
fn say(mut got: MessageReader<Got>, up: Query<Entity, With<Said>>, mut commands: Commands) {
    let Some(Got(gift)) = got.read().last().copied() else {
        return;
    };
    for line in &up {
        commands.entity(line).despawn();
    }
    let file = ui();
    let line = fill(&file.black.lucky_got, &[("name", &market::black_name(gift))]);
    commands.spawn((
        Said(0.0),
        Node {
            position_type: PositionType::Absolute,
            left: Val::ZERO,
            right: Val::ZERO,
            top: Val::Vh(DOWN),
            justify_content: JustifyContent::Center,
            ..default()
        },
        GlobalZIndex(DIALOG_LAYER + 6),
        Pickable::IGNORE,
        children![hud::words(line, SIZE, file.black.lucky_colour)],
    ));
}

/// Fades the line out at the end of its while, and takes it down then.
fn fade(
    time: Res<Time>,
    mut up: Query<(Entity, &mut Said, &Children)>,
    mut inks: Query<(&mut TextColor, &mut TextShadow)>,
    mut commands: Commands,
) {
    for (line, mut said, children) in &mut up {
        said.0 += time.delta_secs();
        if said.0 > SECS {
            commands.entity(line).despawn();
            continue;
        }
        let left = ((SECS - said.0) / FADE).min(1.0);
        if left >= 1.0 {
            continue;
        }
        let (colour, shadow) = (ui().black.lucky_colour, ui().colours.text_shadow);
        for child in children {
            if let Ok((mut ink, mut shade)) = inks.get_mut(*child) {
                ink.0 = colour.with_alpha(colour.alpha() * left);
                shade.color = shadow.with_alpha(shadow.alpha() * left);
            }
        }
    }
}
