//! A Sleep Dart as this device draws and hears it (since 2026-12-13;
//! Hajun's sheet: "A long narrow band similar to fireball, but narrower,
//! the first enemy hit falls asleep for 5 second (lay flat on the ground
//! but upwards rather than facing downwards, with a small "zZZ" animated
//! white sleep text effect as well as the timer ... need to make the
//! sleepdart model by urself."), in a game the server runs or this
//! device's own. What it does is the rules'
//! (`roundtown_net::bridge_wars::black::dart`): online the server's
//! (`server/src/arena/black/dart.rs`), which tells everyone in the game
//! each dart as it sets out and where it stopped (`Tell::DartThrown`,
//! `Tell::DartStopped`, [`hear`]); offline this device's own
//! (`arena/black/dart.rs`). Its picture on its button is `hud/black.rs`'s,
//! its words and colours `ui.ron`'s `black.dart`.
//!
//! * **The dart** ([`throw`], [`fly`]): a model made here, as Hajun asked,
//!   a dark shaft, a point in the dart's own green and three fins in its
//!   thrower's team's colour, a metre and a third long, with a faint streak behind
//!   it, flying straight and level at its own speed from where it set out
//!   and gone where it stopped. Everyone in the game sees it, its thrower
//!   too, from the server's word (as a fireball is: nothing flies on your
//!   own device before the server has thrown it). Unlit, as the fireball
//!   is, to be seen by day and by night. All of its look is mine.
//! * **Over whoever sleeps** ([`dream`]): the letters of "zZZ", white and
//!   stroked in black, rising from their head one after another up the
//!   screen and fading, again and again, and the seconds left under them,
//!   for everyone who sees the sleeper, units too. **Words in the world
//!   are a thing in the world**: each is a picture drawn once with the
//!   game's fonts ([`picture`]) on a card turned to the camera, as the
//!   speech bubble's are (`speech`), never text on the screen. Hung on the
//!   sleeper's own body, they are seen as it is (not while it is unseen,
//!   nor on another island) and go with it. How big, where and how fast
//!   are mine.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use roundtown_net::bridge_wars::Down;
use roundtown_net::bridge_wars::black::dart::{DART_RANGE, DART_SPEED, Dart};
use roundtown_net::{Tell, arena_team};
use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::{Format, Vector};

use crate::arena::{Fighting, InArena};
use crate::island::Venue;
use crate::ui::{UiChanged, fill, ui};
use crate::{Player, Squashed, ThirdPersonCamera};

/// The dart's model, in metres: how long its shaft is and how thick, how
/// long its point is and how thick at its root, how long each fin is
/// along the shaft and how far out it stands, and how long and wide the
/// streak behind it is. A metre and a third long in all, and thick: a
/// real dart's size would be a speck from over the fight (a metre is
/// about eighteen pixels of a phone's screen there; at a metre long and
/// a tenth wide, seen in a run, it was a hair).
const SHAFT: (f32, f32) = (0.95, 0.075);
const POINT: (f32, f32) = (0.35, 0.13);
const FIN: (f32, f32) = (0.42, 0.3);
const STREAK: (f32, f32) = (2.0, 0.2);
/// How many times as bright as its colour something unlit is drawn, to
/// come out of the tonemapping as that colour (`range::GAIN`).
const GAIN: f32 = 2.5;
/// How long a dart the server threw is kept flying with no word of where
/// it stopped, in seconds past its whole range's time: a word lost, it is
/// not kept for ever.
const UNTOLD: f32 = 1.5;

/// Over a sleeper: how tall each letter is, the first and how much each
/// after it more, in metres; how long each takes to rise and fade, in
/// seconds; how far it goes up the screen, to the right and up as it
/// does, in metres; how much bigger it grows; and where it begins, over
/// the head and how far over the ground.
const LETTER_TALL: (f32, f32) = (0.55, 0.15);
const LETTER_SECS: f32 = 2.1;
const LETTER_RISE: (f32, f32, f32) = (1.1, 0.7, 1.2);
const LETTER_GROWS: f32 = 0.4;
const LETTER_FROM: f32 = 0.7;
/// The seconds left: how tall, in metres, and how far down the screen of
/// the sleeper's middle, and over the ground.
const CLOCK_TALL: f32 = 0.75;
const CLOCK_DOWN: f32 = 1.15;
const CLOCK_OVER: f32 = 0.4;
/// How far from the sleeper's feet their head is as they lie on their
/// back, in metres, behind the way they faced (`arena::squash`'s
/// `SLEEP_BACK`: a sleeper's model is laid with its middle where they
/// stood).
const HEAD_BEHIND: f32 = 0.8;
/// How high over the sleeper's feet every card of theirs is drawn, along
/// the camera's line to where it would be, in metres: over an anchor
/// (2.5 m) and everyone standing, so that nothing hides the letters and
/// the seconds (mine: seen in a run, a Knight asleep by its anchor had
/// both under the crystal).
const OVER_ALL: f32 = 3.2;
/// The most seconds there is a picture for.
const MOST_SECONDS: u32 = 9;
/// The pictures of words: an em in pixels, and how wide the stroke round
/// the letters is, as a share of an em.
const EM_PIXELS: f32 = 72.0;
const STROKE: f32 = 0.09;

/// A Sleep Dart in the air, as drawn: where it set out, which way and how
/// far it has flown ([`Dart`]); who threw it, by seat; online, the
/// server's number for it; how far out it stopped, once that is known;
/// whether this device flies it by the rules itself (offline,
/// `arena/black/dart.rs`) or only draws what the server said; and how
/// long it has been in the air.
#[derive(Component)]
pub(crate) struct Flying {
    pub(crate) dart: Dart,
    pub(crate) seat: usize,
    pub(crate) id: Option<u32>,
    pub(crate) end: Option<f32>,
    pub(crate) hosted: bool,
    age: f32,
}

/// The dart's shapes and colours, made as the app opens; and the pictures
/// of the words over a sleeper.
#[derive(Resource)]
pub(crate) struct Look {
    shaft: Handle<Mesh>,
    point: Handle<Mesh>,
    fin: Handle<Mesh>,
    streak: Handle<Mesh>,
    card: Handle<Mesh>,
    shaft_paint: Handle<StandardMaterial>,
    point_paint: Handle<StandardMaterial>,
    streak_paint: Handle<StandardMaterial>,
    /// Each team's fins.
    fins: [Handle<StandardMaterial>; 4],
    /// Each letter of `sleep_letters`, as a picture, and how wide it is
    /// for how tall.
    letters: Vec<(Handle<Image>, f32)>,
    /// The seconds left, 1 to [`MOST_SECONDS`], each as a picture on its
    /// own card's paint, and how wide it is for how tall.
    seconds: Vec<(Handle<StandardMaterial>, f32)>,
}

/// Over a sleeper, hung on their body: how long it has been up; its
/// letters, each with its own paint to fade; and the seconds left, with
/// the number it shows.
#[derive(Component)]
struct Dreams {
    age: f32,
    letters: Vec<(Entity, Handle<StandardMaterial>, f32)>,
    clock: Entity,
    shows: u32,
}

/// A body something is hung over as it sleeps: what ([`Dreams`]).
#[derive(Component)]
struct Dreaming(Entity);

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, load)
        .add_systems(Update, (hear, fly).chain())
        .add_systems(Update, recolour)
        // Once everyone and the camera are where they are this frame.
        .add_systems(Update, dream.after(crate::follow_camera));
}

/// Something unlit, brighter than `colour` by [`GAIN`], keeping its alpha;
/// see-through if it is.
fn unlit(colour: Color) -> StandardMaterial {
    let linear = colour.to_linear();
    let see_through = linear.alpha < 1.0;
    StandardMaterial {
        base_color: LinearRgba::new(linear.red * GAIN, linear.green * GAIN, linear.blue * GAIN, linear.alpha).into(),
        unlit: true,
        alpha_mode: if see_through { AlphaMode::Blend } else { AlphaMode::Opaque },
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// A card's paint: `picture`, unlit, white so that the picture is drawn as
/// it is, `fade` of it.
fn card_paint(picture: Handle<Image>, fade: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: LinearRgba::new(GAIN, GAIN, GAIN, fade).into(),
        base_color_texture: Some(picture),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    }
}

fn load(mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    let file = ui();
    let dart = &file.black.dart;
    let teams = &file.colours.arena;
    let letters = dart
        .sleep_letters
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .map(|letter| {
            let (image, wide) = picture(&letter.to_string(), dart.sleep_colour, dart.sleep_stroke);
            (images.add(image), wide)
        })
        .collect();
    let seconds = (1..=MOST_SECONDS)
        .map(|second| {
            let (image, wide) = picture(&fill(&dart.sleep_seconds, &[("seconds", &second.to_string())]), dart.sleep_colour, dart.sleep_stroke);
            (materials.add(card_paint(images.add(image), 1.0)), wide)
        })
        .collect();
    commands.insert_resource(Look {
        shaft: meshes.add(Cylinder::new(SHAFT.1, SHAFT.0)),
        point: meshes.add(Cone {
            radius: POINT.1,
            height: POINT.0,
        }),
        fin: meshes.add(fin()),
        streak: meshes.add(Rectangle::new(STREAK.1, STREAK.0)),
        card: meshes.add(Rectangle::new(1.0, 1.0)),
        shaft_paint: materials.add(unlit(dart.shaft)),
        point_paint: materials.add(unlit(dart.point)),
        streak_paint: materials.add(unlit(dart.streak)),
        fins: [0, 1, 2, 3].map(|team| materials.add(unlit(teams.team(team)))),
        letters,
        seconds,
    });
}

/// One fin: a flat triangle out from the shaft along +X, its root along
/// the shaft from its back (+Z, the dart flying toward -Z) forward, and
/// its tip out level with the back.
fn fin() -> Mesh {
    let (long, out) = FIN;
    let back = SHAFT.0 * 0.5;
    let corners = vec![[0.0, 0.0, back], [0.0, 0.0, back - long], [out, 0.0, back + 0.04]];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]])
        .with_inserted_indices(Indices::U16(vec![0, 1, 2]))
}

/// A Sleep Dart setting out as `dart`, thrown by whoever is in `seat`, on
/// `venue`, the fight's: online with the server's number for it (`id`),
/// offline flown here by the rules (`hosted`); `end`, where it stops if
/// that is known already. Made of [`Look`]'s parts, put where it is and
/// turned the way it flies by [`fly`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn throw(commands: &mut Commands, look: &Look, dart: Dart, seat: usize, id: Option<u32>, end: Option<f32>, hosted: bool, venue: Venue) -> Entity {
    let along = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let ahead = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let fins = look.fins[usize::from(arena_team(seat)) % 4].clone();
    let entity = commands
        .spawn((
            Flying {
                dart,
                seat,
                id,
                end,
                hosted,
                age: 0.0,
            },
            InArena,
            venue,
            Name::new("Sleep Dart"),
            Transform::from_translation(dart.at()).with_rotation(Quat::from_rotation_y(dart.heading)),
            // Shown with the island it is on (`island::show_where_i_am`).
            Visibility::Hidden,
        ))
        .id();
    commands.entity(entity).with_children(|parts| {
        parts.spawn((Mesh3d(look.shaft.clone()), MeshMaterial3d(look.shaft_paint.clone()), Transform::from_rotation(along), NotShadowCaster));
        parts.spawn((
            Mesh3d(look.point.clone()),
            MeshMaterial3d(look.point_paint.clone()),
            Transform::from_translation(Vec3::Z * -(SHAFT.0 + POINT.0) * 0.5).with_rotation(ahead),
            NotShadowCaster,
        ));
        // Three fins a third of a turn apart, two of them a little over
        // level, seen from over the fight, and one straight down.
        for turn in [30.0f32, 150.0, 270.0] {
            parts.spawn((
                Mesh3d(look.fin.clone()),
                MeshMaterial3d(fins.clone()),
                Transform::from_rotation(Quat::from_rotation_z(turn.to_radians())),
                NotShadowCaster,
            ));
        }
        // The streak, flat, behind it.
        parts.spawn((
            Mesh3d(look.streak.clone()),
            MeshMaterial3d(look.streak_paint.clone()),
            Transform::from_translation(Vec3::Z * (SHAFT.0 * 0.5 + STREAK.0 * 0.5)).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            NotShadowCaster,
        ));
    });
    entity
}

/// Online, each dart the server says has set out is thrown here as it
/// comes, on the fight's venue, and each it says has stopped is flown on
/// to where it stopped and goes there ([`fly`]); one thrown and stopped
/// in the same word is thrown knowing where it stops. Your own heard as it
/// leaves your hand, a swing's sound (yours alone, as every sound effect).
fn hear(
    mut tells: MessageReader<Tell>,
    look: Option<Res<Look>>,
    fighting: Res<Fighting>,
    me: Query<&Venue, With<Player>>,
    mut darts: Query<&mut Flying>,
    mut commands: Commands,
) {
    let mut thrown = Vec::new();
    let mut stopped: HashMap<u32, f32> = HashMap::new();
    for tell in tells.read() {
        match *tell {
            Tell::DartThrown { dart, seat, x, y, z, heading } => thrown.push((dart, usize::from(seat), Vec3::new(x, y, z), heading)),
            Tell::DartStopped { dart, flown } => {
                stopped.insert(dart, flown);
            }
            _ => {}
        }
    }
    let Some(look) = look else {
        return;
    };
    let venue = fighting.served_on(me.single().ok().copied());
    for (id, seat, from, heading) in thrown {
        let dart = Dart { from, heading, flown: 0.0 };
        let entity = throw(&mut commands, &look, dart, seat, Some(id), stopped.remove(&id), false, venue);
        fighting.settle_later(&mut commands, entity);
        if fighting.seat == Some(seat as u8) && !fighting.watched {
            crate::sound::effects::play(&crate::sound::effects::SWORD);
        }
    }
    if stopped.is_empty() {
        return;
    }
    for mut flying in &mut darts {
        if let Some(id) = flying.id
            && let Some(&end) = stopped.get(&id)
        {
            flying.end = Some(end);
        }
    }
}

/// Flies every dart on and puts it where it is: online at its speed, to
/// no further than the server said it stopped, and gone once it gets
/// there (or, with no word, a while past its range's time); offline as
/// the rules flew it this frame (`arena/black/dart.rs`), and gone once
/// they have stopped it.
pub(crate) fn fly(time: Res<Time>, mut darts: Query<(Entity, &mut Flying, &mut Transform)>, mut commands: Commands) {
    let dt = time.delta_secs();
    for (entity, mut flying, mut place) in &mut darts {
        flying.age += dt;
        if !flying.hosted {
            let most = flying.end.unwrap_or(DART_RANGE);
            flying.dart.flown = (flying.dart.flown + DART_SPEED * dt).min(most);
        }
        let done = flying.end.is_some_and(|end| flying.dart.flown >= end - 1e-3);
        let lost = !flying.hosted && flying.age > DART_RANGE / DART_SPEED + UNTOLD;
        if done || lost {
            commands.entity(entity).despawn();
            continue;
        }
        let at = flying.dart.at();
        if place.translation != at {
            place.translation = at;
        }
    }
}

/// Takes each team's colour and the dart's again as the file changes on
/// desktop.
fn recolour(changed: Res<UiChanged>, look: Option<Res<Look>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let Some(look) = look else {
        return;
    };
    if !changed.is_changed() || changed.is_added() {
        return;
    }
    let file = ui();
    let dart = &file.black.dart;
    let mut paints = vec![(&look.shaft_paint, dart.shaft), (&look.point_paint, dart.point), (&look.streak_paint, dart.streak)];
    for (team, fins) in look.fins.iter().enumerate() {
        paints.push((fins, file.colours.arena.team(team as u8)));
    }
    for (paint, colour) in paints {
        let wanted = unlit(colour);
        if materials.get(paint).is_some_and(|material| material.base_color != wanted.base_color)
            && let Some(mut material) = materials.get_mut(paint)
        {
            material.base_color = wanted.base_color;
            material.alpha_mode = wanted.alpha_mode;
        }
    }
}

/// Over everyone asleep, online and offline, units too: the letters and
/// the seconds hung on their body as they fall asleep, and taken away as
/// they wake, die or are gone; each frame the letters risen on and faded,
/// every card turned to the camera, and the seconds' picture changed as a
/// whole second goes.
#[allow(clippy::type_complexity)]
fn dream(
    time: Res<Time>,
    look: Option<Res<Look>>,
    cameras: Query<&Transform, (With<ThirdPersonCamera>, Without<Squashed>, Without<Dreams>)>,
    sleepers: Query<(Entity, &Transform, &Squashed, Option<&Dreaming>), Without<Dreams>>,
    woken: Query<(Entity, &Dreaming), Without<Squashed>>,
    mut dreams: Query<&mut Dreams>,
    mut cards: Query<(&mut Transform, Option<&mut MeshMaterial3d<StandardMaterial>>), (Without<Squashed>, Without<ThirdPersonCamera>, Without<Dreams>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let Some(look) = look else {
        return;
    };
    for (body, dreaming) in &woken {
        commands.entity(dreaming.0).despawn();
        commands.entity(body).remove::<Dreaming>();
    }
    let camera = cameras.single().ok().map(|eye| (eye.translation, eye.rotation));
    let dt = time.delta_secs();
    for (body, place, squashed, dreaming) in &sleepers {
        let asleep = squashed.kind == Down::Asleep && squashed.left > 0.0;
        match (asleep, dreaming) {
            (false, Some(dreaming)) => {
                commands.entity(dreaming.0).despawn();
                commands.entity(body).remove::<Dreaming>();
                continue;
            }
            (false, None) => continue,
            (true, None) => {
                let dreams = hang(&mut commands, &look, &mut materials, body);
                commands.entity(body).insert(Dreaming(dreams));
                continue;
            }
            (true, Some(_)) => {}
        }
        let (Some(dreaming), Some((from, eye))) = (dreaming, camera) else {
            continue;
        };
        let Ok(mut dreams) = dreams.get_mut(dreaming.0) else {
            continue;
        };
        dreams.age += dt;
        let age = dreams.age;
        // Which ways are up and right on the screen, across the ground.
        let up = (eye * Vec3::Y).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let right = (eye * Vec3::X).with_y(0.0).normalize_or(Vec3::X);
        let to_body = place.compute_affine().inverse();
        // A card where it would be, `tall` metres high, brought along the
        // camera's line to it until it stands over the tallest thing about
        // ([`OVER_ALL`]): seen just where and as big as it would be, and in
        // front of an anchor or a sentry the sleeper lies by.
        let ground = place.translation.y;
        let card = |at: Vec3, wide: f32, tall: f32| {
            let short = (from.y - at.y).max(1e-3);
            let near = ((from.y - ground - OVER_ALL) / short).clamp(0.05, 1.0);
            let world = Transform::from_translation(from + (at - from) * near)
                .with_rotation(eye)
                .with_scale(Vec3::new(tall * wide * near, tall * near, 1.0));
            Transform::from_matrix(Mat4::from(to_body * world.compute_affine()))
        };
        let head = place.translation + place.rotation * Vec3::Z * HEAD_BEHIND + Vec3::Y * LETTER_FROM;
        let count = dreams.letters.len().max(1) as f32;
        for (index, (letter, paint, wide)) in dreams.letters.iter().enumerate() {
            let (rise, fade) = letter_at(age, index, count);
            let tall = (LETTER_TALL.0 + LETTER_TALL.1 * index as f32) * (1.0 + LETTER_GROWS * rise);
            let at = head + up * (LETTER_RISE.0 * rise) + right * (LETTER_RISE.1 * rise) + Vec3::Y * (LETTER_RISE.2 * rise);
            if let Ok((mut transform, _)) = cards.get_mut(*letter) {
                transform.set_if_neq(card(at, *wide, tall));
            }
            if let Some(mut material) = materials.get_mut(paint) {
                let mut colour = material.base_color.to_linear();
                if (colour.alpha - fade).abs() > 1e-3 {
                    colour.alpha = fade;
                    material.base_color = colour.into();
                }
            }
        }
        // The seconds left, under them on the screen.
        let shows = (squashed.left.ceil() as u32).clamp(1, MOST_SECONDS);
        let clock = dreams.clock;
        if let Ok((mut transform, paint)) = cards.get_mut(clock) {
            let (seconds, wide) = &look.seconds[shows as usize - 1];
            if dreams.shows != shows
                && let Some(mut paint) = paint
            {
                paint.0 = seconds.clone();
            }
            let at = place.translation - up * CLOCK_DOWN + Vec3::Y * CLOCK_OVER;
            transform.set_if_neq(card(at, *wide, CLOCK_TALL));
        }
        dreams.shows = shows;
    }
}

/// How far through its rise the letter numbered `index` of `count` is,
/// `age` seconds after they began, 0 to 1; and how much of it is seen:
/// fading in quickly and out over the second half, each a share of
/// [`LETTER_SECS`] after the one before.
fn letter_at(age: f32, index: usize, count: f32) -> (f32, f32) {
    let rise = (age / LETTER_SECS - index as f32 / count).rem_euclid(1.0);
    // None of them before its first turn comes.
    if age < LETTER_SECS * index as f32 / count {
        return (0.0, 0.0);
    }
    let smooth = |from: f32, to: f32, at: f32| {
        let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    (rise, smooth(0.0, 0.12, rise) * (1.0 - smooth(0.5, 1.0, rise)))
}

/// Hangs the letters and the seconds on `body`, hidden until they are put
/// where they go: what holds them.
fn hang(commands: &mut Commands, look: &Look, materials: &mut Assets<StandardMaterial>, body: Entity) -> Entity {
    let hidden = Transform::from_scale(Vec3::splat(1e-4));
    let mut letters = Vec::new();
    let holder = commands.spawn((Name::new("Asleep"), Transform::default(), Visibility::Inherited)).id();
    for (picture, wide) in &look.letters {
        let paint = materials.add(card_paint(picture.clone(), 0.0));
        let card = commands
            .spawn((Mesh3d(look.card.clone()), MeshMaterial3d(paint.clone()), hidden, NotShadowCaster, ChildOf(holder)))
            .id();
        letters.push((card, paint, *wide));
    }
    let clock = commands
        .spawn((
            Mesh3d(look.card.clone()),
            MeshMaterial3d(look.seconds[MOST_SECONDS as usize - 1].0.clone()),
            hidden,
            NotShadowCaster,
            ChildOf(holder),
        ))
        .id();
    commands.entity(holder).insert((
        Dreams {
            age: 0.0,
            letters,
            clock,
            shows: MOST_SECONDS,
        },
        ChildOf(body),
    ));
    holder
}

/// `text` in the game's fonts as a picture, in `colour` with a stroke of
/// `stroke` round it, every smaller copy of itself down to a pixel with
/// it; and how wide it is for how tall. Nothing to draw, a clear pixel.
fn picture(text: &str, colour: Color, stroke: Color) -> (Image, f32) {
    let fonts: Vec<swash::FontRef> = crate::font::files().iter().filter_map(|file| swash::FontRef::from_index(file, 0)).collect();
    let glyphs: Vec<(&swash::FontRef, swash::GlyphId, f32)> = text
        .chars()
        .filter_map(|letter| {
            fonts.iter().find_map(|font| {
                let glyph = font.charmap().map(letter);
                (glyph != 0).then(|| (font, glyph, font.glyph_metrics(&[]).scale(1.0).advance_width(glyph)))
            })
        })
        .collect();
    let long: f32 = glyphs.iter().map(|(.., carries)| carries).sum();
    let (Some(first), true) = (fonts.first(), long > 0.0) else {
        return (pixels(&[[0.0; 4]], 1, 1), 1.0);
    };
    let metrics = first.metrics(&[]).scale(1.0);
    let edge = (STROKE * EM_PIXELS).ceil();
    let pad = edge + 2.0;
    let wide = (long * EM_PIXELS + 2.0 * pad).ceil() as usize;
    let high = ((metrics.ascent + metrics.descent) * EM_PIXELS + 2.0 * pad).ceil() as usize;
    let baseline = pad + metrics.ascent * EM_PIXELS;
    let mut ink = vec![0.0f32; wide * high];
    let mut context = ScaleContext::new();
    let mut pen = pad;
    for &(font, glyph, carries) in &glyphs {
        let mut scaler = context.builder(*font).size(EM_PIXELS).hint(false).build();
        let drawn = Render::new(&[Source::Outline])
            .format(Format::Alpha)
            .offset(Vector::new(pen.fract(), baseline.fract()))
            .render(&mut scaler, glyph);
        if let Some(drawn) = drawn {
            let (left, up) = (pen.floor() as i32 + drawn.placement.left, baseline.floor() as i32 - drawn.placement.top);
            let across = (drawn.placement.width as usize).max(1);
            for (at, &alpha) in drawn.data.iter().enumerate() {
                let (x, y) = (left + (at % across) as i32, up + (at / across) as i32);
                if x >= 0 && y >= 0 && (x as usize) < wide && (y as usize) < high {
                    let pixel = &mut ink[y as usize * wide + x as usize];
                    *pixel = pixel.max(f32::from(alpha) / 255.0);
                }
            }
        }
        pen += carries * EM_PIXELS;
    }
    // The stroke: as far round the letters as [`STROKE`] reaches, its
    // edge soft.
    let reach = edge as i32;
    let mut round = vec![0.0f32; wide * high];
    for y in 0..high as i32 {
        for x in 0..wide as i32 {
            let mut most = 0.0f32;
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let (sx, sy) = (x + dx, y + dy);
                    if sx < 0 || sy < 0 || sx >= wide as i32 || sy >= high as i32 {
                        continue;
                    }
                    let near = (edge + 0.5 - ((dx * dx + dy * dy) as f32).sqrt()).clamp(0.0, 1.0);
                    most = most.max(ink[sy as usize * wide + sx as usize] * near);
                }
            }
            round[y as usize * wide + x as usize] = most;
        }
    }
    let (fill, line) = (colour.to_srgba(), stroke.to_srgba());
    let level: Vec<[f32; 4]> = ink
        .iter()
        .zip(&round)
        .map(|(&ink, &round)| {
            let (front, back) = (ink * fill.alpha, round * line.alpha);
            let alpha = front + back * (1.0 - front);
            if alpha <= 0.0 {
                return [0.0; 4];
            }
            let mix = |a: f32, b: f32| (b * front + a * back * (1.0 - front)) / alpha;
            [mix(line.red, fill.red), mix(line.green, fill.green), mix(line.blue, fill.blue), alpha]
        })
        .collect();
    (pixels(&level, wide, high), wide as f32 / high as f32)
}

/// `level`, `wide` by `high` pixels, straight and in sRGB, as a picture
/// with every smaller copy of itself down to a pixel, so that from over
/// the fight it does not sparkle.
fn pixels(level: &[[f32; 4]], wide: usize, high: usize) -> Image {
    let (mut level, mut across, mut down) = (level.to_vec(), wide, high);
    let mut data = Vec::new();
    let mut levels = 0;
    loop {
        data.extend(level.iter().flat_map(|pixel| pixel.map(|n| (n.clamp(0.0, 1.0) * 255.0).round() as u8)));
        levels += 1;
        if across == 1 && down == 1 {
            break;
        }
        (level, across, down) = halved(&level, across, down);
    }
    let rest = data.split_off(wide * high * 4);
    let mut image = Image::new(
        Extent3d {
            width: wide as u32,
            height: high as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.mip_level_count = levels;
    if let Some(data) = image.data.as_mut() {
        data.extend(rest);
    }
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// `level`, `wide` by `high`, at half the size each way (never less than a
/// pixel), each pixel the mean of those it stands for, weighed by how much
/// of each is there, so that the edges do not darken (as `speech`'s).
fn halved(level: &[[f32; 4]], wide: usize, high: usize) -> (Vec<[f32; 4]>, usize, usize) {
    let (half_wide, half_high) = ((wide / 2).max(1), (high / 2).max(1));
    let mut half = Vec::with_capacity(half_wide * half_high);
    for y in 0..half_high {
        for x in 0..half_wide {
            let (mut sum, mut alpha, mut count) = ([0.0f32; 3], 0.0f32, 0.0f32);
            for (from_x, from_y) in [(2 * x, 2 * y), (2 * x + 1, 2 * y), (2 * x, 2 * y + 1), (2 * x + 1, 2 * y + 1)] {
                if from_x < wide && from_y < high {
                    let pixel = level[from_y * wide + from_x];
                    for (channel, value) in sum.iter_mut().zip(pixel) {
                        *channel += value * pixel[3];
                    }
                    alpha += pixel[3];
                    count += 1.0;
                }
            }
            let mean = |channel: f32| if alpha > 0.0 { channel / alpha } else { 0.0 };
            half.push([mean(sum[0]), mean(sum[1]), mean(sum[2]), alpha / count.max(1.0)]);
        }
    }
    (half, half_wide, half_high)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letters_rise_one_after_another_fading_in_and_out_again_and_again() {
        // Before its turn, a letter is not there; then it fades in, is
        // whole for a while, and fades away before it begins again.
        assert_eq!(letter_at(0.1, 1, 3.0), (0.0, 0.0));
        assert_eq!(letter_at(0.0, 0, 3.0).1, 0.0);
        let whole = letter_at(LETTER_SECS * 0.3, 0, 3.0);
        assert!((whole.1 - 1.0).abs() < 1e-5 && (whole.0 - 0.3).abs() < 1e-5, "{whole:?}");
        assert!(letter_at(LETTER_SECS * 0.99, 0, 3.0).1 < 0.01);
        // Again, the next time round.
        assert!((letter_at(LETTER_SECS * 1.3, 0, 3.0).1 - 1.0).abs() < 1e-5);
        // The second a third behind the first.
        let second = letter_at(LETTER_SECS * (1.0 / 3.0 + 0.3), 1, 3.0);
        assert!((second.0 - 0.3).abs() < 1e-4, "{second:?}");
    }

    #[test]
    fn the_words_over_a_sleeper_are_pictures_of_their_letters_white_in_a_dark_stroke() {
        let file = ui();
        let dart = &file.black.dart;
        let (image, wide) = picture("zZZ", dart.sleep_colour, dart.sleep_stroke);
        assert!(wide > 1.0, "three letters are wider than tall: {wide}");
        let size = image.texture_descriptor.size;
        let data = image.data.as_ref().expect("its pixels");
        let first = &data[..(size.width * size.height * 4) as usize];
        // Some of it white, some dark round it, and its corners clear.
        let pixels: Vec<&[u8]> = first.chunks(4).collect();
        assert!(pixels.iter().any(|p| p[0] > 240 && p[3] > 240), "no white");
        assert!(pixels.iter().any(|p| p[0] < 20 && p[3] > 150), "no stroke");
        assert_eq!(pixels[0][3], 0);
        assert!(image.texture_descriptor.mip_level_count > 1);
        // The seconds, filled.
        assert_eq!(fill(&dart.sleep_seconds, &[("seconds", "4")]), "4s");
    }
}
