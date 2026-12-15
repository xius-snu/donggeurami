//! A Giant Potion as this device draws and keeps it (since 2026-12-13;
//! Hajun's sheet: "when u drink it, for 10 second, ur two times as big,
//! your punches knock 2x as far, you take half the knockback, and u have 50
//! extra hp, but ur speed is 0.8x"), in a game the server runs or this
//! device's own: every body that is a giant (`arena::Wears::giant`, from
//! the kits, the server's online), seen so by everyone in the game. A unit
//! that is a giant (`UnitSeen::giant`: a Knight whose owner is a giant) is
//! its own lane's to draw so (`arena::black::knight`'s `grow`, its parts
//! scaled and not its body), never this: grown here too it was twice a
//! giant's size, and offline its body's place was written twice a frame
//! against `arena::units`' (the whole checker's, 2026-12-14).
//!
//! [`grow`] does, for each:
//!
//! - its size: the body's own scale, to twice a person's and back over a
//!   quarter of a second (`rules::size_toward`), its sword in its hand and
//!   its shield round it with it, as they hang from the body; what it
//!   bumps into and its punch's reach stay a person's (nothing of either
//!   goes by the scale). Its name and bar stand that many times as high and
//!   the bar is bigger (`arena::Bigger`, which Last Stand's giants carry),
//!   the tag made again as it has grown and as it is a person again;
//! - the half of every knock it takes (`Shove::giant`);
//! - its bar, out of 150 while it is one (`arena::Health::make_room`): the
//!   health itself is the host's (`arena/black/giant.rs` offline, the
//!   server's online).
//!
//! Out of a game it is a person at once, whatever it was.

use bevy::prelude::*;
use roundtown_net::UnitSeen;
use roundtown_net::bridge_wars::black::giant as rules;

use crate::Shove;
use crate::arena::{Bigger, Health, TagOf, Wears};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, grow);
}

/// How big a body grown by the Giant Potion is drawn now, as a share of a
/// person's: on it from the moment it begins to grow until it is a person
/// again.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Grown(pub(crate) f32);

/// Grows and shrinks every giant, keeps what it takes of a knock and what
/// its bar is out of: each written only as it changes.
#[allow(clippy::type_complexity)]
fn grow(
    time: Res<Time>,
    mut bodies: Query<
        (
            Entity,
            &mut Transform,
            Option<&Wears>,
            Option<&mut Grown>,
            Option<&Bigger>,
            Option<&mut Shove>,
            Option<&mut Health>,
        ),
        (Or<(With<Wears>, With<Grown>)>, Without<UnitSeen>),
    >,
    tags: Query<(Entity, &TagOf)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (body, mut place, wears, grown, bigger, shove, health) in &mut bodies {
        let giant = wears.is_some_and(|wears| wears.giant);
        // A body's own: half of every knock, and its bar out of 150.
        if let Some(mut shove) = shove
            && shove.giant != giant
        {
            shove.giant = giant;
        }
        if let Some(mut health) = health
            && health.room() != rules::most(giant)
        {
            health.make_room(rules::most(giant));
        }
        let now = grown.as_deref().map_or(1.0, |grown| grown.0);
        if !giant && grown.is_none() {
            continue;
        }
        // Out of a game (no `Wears`, the game gone): a person at once,
        // wherever it has been put.
        let next = if wears.is_none() { 1.0 } else { rules::size_toward(now, giant, dt) };
        let scale = Vec3::splat(next);
        if place.scale != scale {
            place.scale = scale;
        }
        let remake = |commands: &mut Commands| {
            for (tag, of) in &tags {
                if of.0 == body {
                    commands.entity(tag).despawn();
                }
            }
        };
        if next == 1.0 && !giant {
            commands.entity(body).remove::<Grown>();
            if bigger.is_some() {
                commands.entity(body).remove::<Bigger>();
                remake(&mut commands);
            }
            continue;
        }
        match grown {
            Some(mut grown) if grown.0 != next => grown.0 = next,
            Some(_) => {}
            None => {
                commands.entity(body).insert(Grown(next));
            }
        }
        if bigger.is_none_or(|bigger| bigger.0 != next) {
            commands.entity(body).insert(Bigger(next));
        }
        // Its tag made again, bigger, as it has grown (`arena::place_tags`
        // makes it as big as `Bigger` says, once).
        if next == rules::GIANT_SCALE && now != rules::GIANT_SCALE {
            remake(&mut commands);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::PlayerJump;

    #[test]
    fn a_giant_takes_half_of_a_knock_along_the_ground_and_all_of_the_throw_up() {
        let knocked = |giant: bool, back: f32| {
            let mut shove = Shove { giant, ..default() };
            let mut jump = PlayerJump::default();
            assert!(shove.knock_by(&mut jump, Vec2::ZERO, Vec2::X, false, back, 1.0));
            (shove.across.length(), jump.velocity_y)
        };
        let (person, up) = knocked(false, 1.0);
        let (giant, giant_up) = knocked(true, 1.0);
        assert!((giant - person * 0.5).abs() < 1e-4, "{giant} of {person}");
        assert_eq!(giant_up, up);
        // A giant's punch on a giant: as a person's on a person.
        let (both, _) = knocked(true, rules::knock_given(true, roundtown_net::chat::Weapon::Fists));
        assert!((both - person).abs() < 1e-4);
    }

    /// A body in a game, a giant or not, its health 100.
    fn body(app: &mut App, giant: bool) -> Entity {
        let wears = Wears { giant, ..default() };
        app.world_mut().spawn((Transform::default(), wears, Shove::default(), Health::of(100.0))).id()
    }

    /// A Knight whose owner is a giant, as `arena::black::knight` puts it
    /// in a game: its `UnitSeen` a giant's, its `Wears` never.
    fn giant_knight(app: &mut App) -> Entity {
        let seen = UnitSeen {
            id: 1,
            kind: roundtown_net::bridge_wars::units::UnitKind::Knight,
            owner: 0,
            health: 130.0,
            full: 130.0,
            down: None,
            unseen: false,
            giant: true,
            ends: None,
        };
        let body = (Transform::default(), seen, Wears::default(), Shove::default(), Health::of(130.0));
        app.world_mut().spawn(body).id()
    }

    fn frames(app: &mut App, count: usize) {
        for _ in 0..count {
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(1.0 / 60.0));
            app.update();
        }
    }

    #[test]
    fn it_grows_over_a_quarter_second_with_its_tag_its_knock_and_its_bar_and_is_a_person_again_after() {
        let mut app = App::new();
        app.init_resource::<Time>();
        plugin(&mut app);
        let giant = body(&mut app, true);
        let person = body(&mut app, false);
        let scale = |app: &App, body: Entity| app.world().get::<Transform>(body).expect("a body").scale.x;
        frames(&mut app, 8);
        let half_way = scale(&app, giant);
        assert!(half_way > 1.2 && half_way < 1.8, "{half_way} after 8 frames");
        assert_eq!(app.world().get::<Bigger>(giant), Some(&Bigger(half_way)));
        frames(&mut app, 10);
        assert_eq!(scale(&app, giant), rules::GIANT_SCALE);
        assert_eq!(app.world().get::<Bigger>(giant), Some(&Bigger(rules::GIANT_SCALE)));
        assert!(app.world().get::<Shove>(giant).expect("a shove").giant);
        assert_eq!(app.world().get::<Health>(giant).expect("health").room(), rules::GIANT_MOST);
        // A person alongside is untouched.
        assert_eq!(scale(&app, person), 1.0);
        assert!(app.world().get::<Bigger>(person).is_none() && app.world().get::<Grown>(person).is_none());
        assert!(!app.world().get::<Shove>(person).expect("a shove").giant);
        assert_eq!(app.world().get::<Health>(person).expect("health").room(), 100.0);
        // Its while up: back to a person over a quarter second, and nothing
        // of it left on the body.
        app.world_mut().get_mut::<Wears>(giant).expect("wears").giant = false;
        frames(&mut app, 4);
        assert!(scale(&app, giant) < rules::GIANT_SCALE && scale(&app, giant) > 1.0);
        assert_eq!(app.world().get::<Health>(giant).expect("health").room(), 100.0);
        frames(&mut app, 20);
        assert_eq!(scale(&app, giant), 1.0);
        assert!(app.world().get::<Bigger>(giant).is_none() && app.world().get::<Grown>(giant).is_none());
        assert!(!app.world().get::<Shove>(giant).expect("a shove").giant);
        // A giant when its game goes: a person at once.
        app.world_mut().get_mut::<Wears>(giant).expect("wears").giant = true;
        frames(&mut app, 20);
        app.world_mut().entity_mut(giant).remove::<Wears>();
        frames(&mut app, 1);
        assert_eq!(scale(&app, giant), 1.0);
        assert!(app.world().get::<Grown>(giant).is_none());
    }

    #[test]
    fn a_giant_knight_is_left_to_its_own_lane_to_grow_and_not_grown_here_too() {
        // (The whole checker's, 2026-12-14: grown here and by
        // `arena::black::knight`'s `grow`, its parts at twice the size
        // under a body at twice the size, four times a person's.)
        let mut app = App::new();
        app.init_resource::<Time>();
        plugin(&mut app);
        let knight = giant_knight(&mut app);
        frames(&mut app, 30);
        let world = app.world();
        assert_eq!(world.get::<Transform>(knight).expect("a knight").scale, Vec3::ONE);
        assert!(world.get::<Grown>(knight).is_none() && world.get::<Bigger>(knight).is_none());
        assert!(!world.get::<Shove>(knight).expect("a shove").giant);
    }
}
