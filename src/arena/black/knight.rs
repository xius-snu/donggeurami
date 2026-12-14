//! A Knight in a game this device runs, offline (since 2026-12-13; the
//! `minions` lane's): what the server does online
//! (`server/src/arena/black/knight.rs`), by the same rules
//! (`roundtown_net::bridge_wars::black::knight`). And, online and off, how
//! every Knight is drawn: "{name}'s Knight" over it ([`name`]), the Silver
//! Sword in its hand and its owner's potions on it ([`dress`]), twice as
//! big while it is a giant ([`grow`]).
//!
//! Yours (`arena::use_things`) and the computer's players'
//! (`arena::drive_bots`, `Order::black`) come here as a `black::BlackUsed`
//! with `Use::Knight`, once `black::may_use` has allowed it: [`used`] reads
//! them, and refuses as the server does. The Knight is kept in [`Offline`];
//! how it walks and fights is `walkers.rs`'s.

use bevy::prelude::*;
use roundtown_net::bridge_wars::black::giant::GIANT_SCALE;
use roundtown_net::bridge_wars::black::knight::{KNIGHT_HEALTH, KNIGHT_SECS, KNIGHT_SWORD, Tally, knight_spot, knight_until};
use roundtown_net::bridge_wars::units::UnitKind;
use roundtown_net::{UnitSeen, Use, Utility};

use super::super::{Bigger, Dead, Game, Wears, place_tags};
use super::BlackUsed;
use super::walkers::{Knight, Offline};
use crate::Squashed;
use crate::ui::{fill, ui};

/// How long a Knight takes to grow to a giant's size, or back, in seconds
/// (the integrator's: "Growing and shrinking over a quarter of a second,
/// not at once").
const GROWS_IN: f32 = 0.25;

/// The names of what `gear` hangs on a body that a giant Knight's growing
/// leaves at its own size ([`grow`]): its sword, and the trail of a cut.
const GEAR_OWN: [&str; 2] = ["Sword", "Cut"];

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (used, (name, dress).before(place_tags), grow));
}

/// Each Knight used, by whoever is in `seat` with their feet at `at`, in
/// this device's own game: a copy of them beside them, its seconds on their
/// button, and one spent off it. Refused, and nothing spent, as the server
/// refuses one (`Game::use_black`, `use_knight`): the fight not on, the one
/// in `seat` dead or lying down, one of theirs still about, or no ground
/// under them.
fn used(
    mut used: MessageReader<BlackUsed>,
    game: Option<ResMut<Game>>,
    mut offline: ResMut<Offline>,
    bodies: Query<(&Transform, Has<Dead>, Has<Squashed>)>,
) {
    let Some(mut game) = game.filter(|game| !game.online) else {
        used.clear();
        return;
    };
    let game = &mut *game;
    for BlackUsed { seat, at, used } in used.read().copied() {
        let Use::Knight = used else {
            continue;
        };
        let Some((place, dead, lying)) = game.bodies.get(seat).copied().flatten().and_then(|body| bodies.get(body).ok()) else {
            continue;
        };
        if !game.playing() || dead || lying || !game.units.owned(seat, UnitKind::Knight).is_empty() {
            continue;
        }
        let Some(nav) = game.brains.as_deref().map(|brains| &brains.nav) else {
            continue;
        };
        if nav.ground(at.xz()).is_none() {
            continue;
        }
        let (yaw, ..) = place.rotation.to_euler(EulerRot::YXZ);
        let spot = knight_spot(nav, at, yaw);
        if !game.outfits.spend(seat, Utility::Knight) {
            continue;
        }
        let id = game.units.make(UnitKind::Knight, seat, spot, yaw, KNIGHT_HEALTH);
        let until = knight_until(game.elapsed);
        game.outfits.kits[seat].knight_until = until;
        offline.knights.push(Knight {
            id,
            seat,
            ends: (game.elapsed + KNIGHT_SECS, until),
            tally: Tally::new(&game.outfits.kit(seat), KNIGHT_HEALTH),
            attacked: false,
        });
        info!("seat {seat}'s Knight {id} comes at {spot:.1}");
    }
}

/// Online and off, "{name}'s Knight" over every Knight (`black.knight.
/// named`, its owner's name in it), before its tag is made: online the
/// server names it by its owner alone, which every device words as it
/// words it; offline it is made so ([`super::super::units::member_of`]).
/// Written only where it differs.
fn name(game: Option<Res<Game>>, mut knights: Query<(&UnitSeen, &mut Name)>) {
    let Some(game) = game else {
        return;
    };
    for (seen, mut called) in &mut knights {
        if seen.kind != UnitKind::Knight {
            continue;
        }
        let Some(owner) = game.seats.get(usize::from(seen.owner)) else {
            continue;
        };
        let wanted = fill(&ui().black.knight.named, &[("name", owner.name.as_str())]);
        if called.as_str() != wanted {
            called.set(wanted);
        }
    }
}

/// Online and off, what every Knight has on it while the fight is on, as
/// a body has (`arena::Wears`): the Silver Sword; unseen as the server or
/// this device's game says it is (drawn for its own team see-through and
/// for nobody else, its name with it); fast and leaping while its owner
/// is. Never `giant` (its size is [`grow`]'s, so that nothing that grows a
/// giant person grows it twice). Put on only as it changes.
#[allow(clippy::type_complexity)]
fn dress(game: Option<Res<Game>>, knights: Query<(Entity, &UnitSeen, Option<&Wears>)>, mut commands: Commands) {
    let Some(game) = game.filter(|game| game.playing()) else {
        return;
    };
    let elapsed = game.elapsed;
    for (knight, seen, had) in &knights {
        if seen.kind != UnitKind::Knight {
            continue;
        }
        let kit = game.outfits.kit(usize::from(seen.owner));
        let wears = Wears {
            sword: KNIGHT_SWORD,
            shield: 0,
            unseen: seen.unseen,
            fast: kit.fast(elapsed),
            leaping: kit.leaping(elapsed),
            giant: false,
        };
        if had != Some(&wears) {
            commands.entity(knight).insert(wears);
        }
    }
}

/// Online and off, every Knight twice as big while it is a giant
/// ([`GIANT_SCALE`]), growing and shrinking over [`GROWS_IN`]: its model's
/// own parts scaled about its feet (its body's place being written by
/// whatever moves it), and its name and bar higher and bigger
/// (`arena::Bigger`). Written only as it changes. Its sword and the trail
/// of a cut, which `gear` hangs on it, are left at their own sizes
/// ([`GEAR_OWN`]): `gear::hold_swords` writes the sword's whole place and
/// size every frame, and a cut's trail is laid where the grown hand goes,
/// so that scaled again it would be twice as far out (the checker's,
/// 2026-12-13: the two systems wrote the sword's size against each other
/// every frame). A giant Knight holds a person's sword, in its grown hand.
#[allow(clippy::type_complexity)]
fn grow(
    time: Res<Time>,
    knights: Query<(Entity, &UnitSeen, Option<&Children>, Option<&Bigger>)>,
    mut parts: Query<(&mut Transform, Option<&Name>), (Without<UnitSeen>, Without<Node>)>,
    mut sizes: Local<std::collections::HashMap<Entity, f32>>,
    mut commands: Commands,
) {
    let step = time.delta_secs() * (GIANT_SCALE - 1.0) / GROWS_IN;
    let mut here = std::collections::HashMap::with_capacity(sizes.len());
    for (knight, seen, children, bigger) in &knights {
        if seen.kind != UnitKind::Knight {
            continue;
        }
        let was = sizes.get(&knight).copied().unwrap_or(1.0);
        let wanted = if seen.giant { GIANT_SCALE } else { 1.0 };
        let size = if was < wanted { (was + step).min(wanted) } else { (was - step).max(wanted) };
        here.insert(knight, size);
        // Its parts' sizes are left as they are made but while it is, or
        // has just been, other than its own.
        if (size != 1.0 || was != 1.0)
            && let Some(children) = children
        {
            for &part in children {
                if let Ok((mut place, name)) = parts.get_mut(part)
                    && !name.is_some_and(|name| GEAR_OWN.contains(&name.as_str()))
                    && place.scale != Vec3::splat(size)
                {
                    place.scale = Vec3::splat(size);
                }
            }
        }
        let big = (size > 1.0).then_some(Bigger(size));
        if bigger.copied() != big {
            match big {
                Some(big) => commands.entity(knight).insert(big),
                None => commands.entity(knight).remove::<Bigger>(),
            };
        }
    }
    *sizes = here;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn a_giant_knight_grows_but_its_sword_and_a_cuts_trail_are_left_to_gear() {
        // (The checker's, 2026-12-13: `grow` and `gear::hold_swords` wrote
        // the sword's size against each other every frame.)
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(GROWS_IN + 0.05));
        world.insert_resource(time);
        let seen = UnitSeen {
            id: 1,
            kind: UnitKind::Knight,
            owner: 0,
            health: KNIGHT_HEALTH,
            full: KNIGHT_HEALTH,
            down: None,
            unseen: false,
            giant: true,
        };
        let knight = world.spawn((seen, Transform::default())).id();
        let model = world.spawn((Name::new("playercharacter"), Transform::default(), ChildOf(knight))).id();
        let sword = world.spawn((Name::new("Sword"), Transform::from_scale(crate::gear::SWORD_SCALE), ChildOf(knight))).id();
        let cut = world.spawn((Name::new("Cut"), Transform::default(), ChildOf(knight))).id();
        world.run_system_once(grow).expect("it runs");
        assert_eq!(world.get::<Transform>(model).unwrap().scale, Vec3::splat(GIANT_SCALE));
        assert_eq!(world.get::<Transform>(sword).unwrap().scale, crate::gear::SWORD_SCALE);
        assert_eq!(world.get::<Transform>(cut).unwrap().scale, Vec3::ONE);
        assert_eq!(world.get::<Bigger>(knight).copied(), Some(Bigger(GIANT_SCALE)));
    }
}
