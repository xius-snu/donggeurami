//! The Black Market's hooks on a device (since 2026-12-13): what is
//! switched off for a while ([`keep_jams`]), and units, bodies and things
//! that are nobody's seat, drawn by one code online and off.
//!
//! **A unit on a device is an entity with `UnitSeen`**: online the server
//! sends it ([`take_in`]: a walker is dressed by `net` as anyone is, having
//! a `Member`, a car is given a place by `net::track_cars`); offline this
//! device makes it from its own game's units ([`draw_offline`]). Either
//! way [`follow`] keeps its `Health` and its lying down as its `UnitSeen`
//! says, and the one number off it for what it lost; [`hit`] lands your
//! punches on it; its bar over it is its team's colour whoever looks
//! (`TeamBar`). Offline its game is stepped here ([`step_offline`]: its
//! mind, the buses and the void, its ends written as [`Gone`]), and a
//! lane's own blast is a [`Blast`].
//!
//! **Where a lane acts**: [`step_offline`]'s `match` (a walker's mind
//! offline, as the server's `Game::unit_minds`), [`member_of`] (a walker's
//! name and look), and [`Gone`] for what an end does offline.

use std::collections::HashMap;

use roundtown_net::{Jammed, UnitSeen};
use roundtown_net::bridge_wars::jams::Jams;
use roundtown_net::bridge_wars::units::{Ended, UNIT_HIGH, UNIT_RADIUS, Unit, UnitKind, in_reach_of};

use super::*;
use crate::car::Lapping;
use crate::clock::TownClock;
use crate::{ForShow, Squashed};

/// How far over an RC car's ground its bar stands, in metres (mine).
const CAR_TAG_OVER: f32 = 0.9;

/// Each unit's entity on this device, by its number: for a lane to find
/// its own by (online and off).
#[derive(Resource, Default, PartialEq)]
pub(crate) struct Shown(pub(crate) HashMap<u32, Entity>);

/// A unit of a game played offline has ended, as its rules say, told once:
/// for its lane to act on (a car blows up, a button is free again).
#[derive(Message, Clone, Copy, Debug)]
#[allow(dead_code, reason = "the Black Market's lanes read it")]
pub(crate) struct Gone(pub(crate) Ended);

/// A lane's own blast in a game played offline, what the server's
/// `Game::blast` does online: `damage` off everything of another team
/// than `team`'s within `radius` of `at` ([`in_reach_of`]), players through
/// their shields, units and sentries, by whoever is in seat `by`, `with`
/// that, players and units knocked from `at` if it `knocks`.
#[derive(Message, Clone, Copy, Debug)]
#[allow(dead_code, reason = "the Black Market's lanes write it")]
pub(crate) struct Blast {
    pub(crate) at: Vec3,
    pub(crate) radius: f32,
    pub(crate) team: u8,
    pub(crate) by: usize,
    pub(crate) damage: f32,
    pub(crate) with: Weapon,
    pub(crate) knocks: bool,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Shown>().add_message::<Gone>().add_message::<Blast>().add_systems(
        Update,
        (
            keep_jams.before(crate::move_bodies),
            take_in,
            // (After the swing itself has been told: `net::SwingsTold`.)
            hit.after(crate::start_punch).after(crate::net::SwingsTold).before(step_offline),
            (step_offline, blasts_offline).chain().after(crate::move_bodies).before(super::reap),
            (draw_offline, follow).chain().after(super::say_notices).before(crate::follow_camera),
            hear,
        ),
    );
}

/// Who a walking unit is to everyone, as a body: the server's
/// `Game::unit_member` over again, for a game played offline. An id no
/// seat has, the computer's, and a name and look by its kind (an empty
/// name, its owner's look, until its lane says). For `arena`'s own (its
/// `Game` is), so `pub(super)` as `units` is reached from the crate.
pub(super) fn member_of(game: &Game, unit: &Unit) -> Member {
    let look = game.seats.get(usize::from(unit.owner)).map(|owner| owner.look.clone()).unwrap_or_default();
    let (name, look) = match unit.kind {
        // The `minions` lane's: "{name}'s Knight", in its owner's look.
        UnitKind::Knight => {
            let owner = game.seats.get(usize::from(unit.owner)).map_or("", |owner| owner.name.as_str());
            (crate::ui::fill(&ui().black.knight.named, &[("name", owner)]), look)
        }
        // The `minions` lane's: no name, sudden death's zombie's look.
        UnitKind::Ghoul => (String::new(), rules::ZOMBIE_LOOK.to_string()),
        UnitKind::Car => (String::new(), String::new()),
    };
    Member {
        id: u64::MAX / 8 - u64::from(game.id) * 65_536 - u64::from(unit.id % 65_536),
        name,
        look,
        ai: true,
    }
}

/// What is switched off, by the clock: online as the server last said
/// (`Jammed`), offline as the lanes switch things off. Ticked without
/// marking the game changed.
fn keep_jams(game: Option<ResMut<Game>>, town: Res<TownClock>, told: Query<&Jammed, (With<Remote>, Changed<Jammed>)>) {
    let Some(mut game) = game else {
        return;
    };
    if game.online {
        for told in &told {
            game.jams.follow(told);
        }
    }
    let jams: &mut Jams = &mut game.bypass_change_detection().jams;
    jams.tick(town.now());
}

/// Online, each unit the server has sent, as it comes: its team, its
/// health, its bar in its team's colour; a walker in nobody's way and no
/// punch landing on it but by [`hit`]; a car's bar low over it.
#[allow(clippy::type_complexity)]
fn take_in(game: Option<Res<Game>>, units: Query<(Entity, &UnitSeen), (With<Remote>, Without<Team>)>, mut commands: Commands) {
    if game.is_none_or(|game| !game.online) {
        return;
    }
    for (entity, seen) in &units {
        let mut entity = commands.entity(entity);
        entity.insert((Team(arena_team(usize::from(seen.owner))), Health::at(seen.health, seen.full), TeamBar));
        if seen.kind.walks() {
            entity.insert(ForShow);
        } else {
            entity.insert((Name::new(""), TagOver(CAR_TAG_OVER)));
        }
    }
}

/// Offline, each unit of the game drawn: a walker as a body (`lobby::
/// puppet`), a car as a place for its lane to hang its model on, both
/// with their team, health, bar and `UnitSeen`; each moved and its
/// `UnitSeen` written only where they differ, and each whose unit is gone
/// despawned.
#[allow(clippy::type_complexity)]
fn draw_offline(
    game: Option<Res<Game>>,
    assets: Res<AssetServer>,
    mut drawn: Query<(Entity, &mut Transform, &mut UnitSeen), Without<Remote>>,
    mut commands: Commands,
) {
    let Some(game) = game.filter(|game| !game.online) else {
        for (entity, ..) in &drawn {
            commands.entity(entity).try_despawn();
        }
        return;
    };
    let mut had: HashMap<u32, Entity> = drawn.iter().map(|(entity, _, seen)| (seen.id, entity)).collect();
    let venue = game.venue();
    for unit in game.units.all() {
        let seen = game.units.seen(unit);
        let place = Transform::from_translation(unit.at()).with_rotation(Quat::from_rotation_y(unit.body.yaw));
        match had.remove(&unit.id).and_then(|entity| drawn.get_mut(entity).ok()) {
            Some((_, mut transform, mut was)) => {
                // (As big as it is drawn: a unit grown by the Giant Potion
                // is `black::giant`'s to size, since 2026-12-13, as
                // `net::smooth` keeps a body's online.)
                transform.set_if_neq(Transform { scale: transform.scale, ..place });
                was.set_if_neq(seen);
            }
            None => {
                let parts = (InArena, Team(unit.team()), Health::at(seen.health, seen.full), TeamBar, seen);
                if unit.kind.walks() {
                    let body = lobby::puppet(&mut commands, &assets, &member_of(&game, unit), venue, place);
                    commands.entity(body).insert(parts);
                } else {
                    commands.spawn((parts, venue, place, Visibility::default(), Name::new(""), TagOver(CAR_TAG_OVER)));
                }
            }
        }
    }
    for (_, entity) in had {
        commands.entity(entity).try_despawn();
    }
}

/// Online and off, every unit's `Health` and lying down as its `UnitSeen`
/// says, each written only where it differs, and a number off it for what
/// it lost: the one place a unit's numbers come from. And [`Shown`].
#[allow(clippy::type_complexity)]
fn follow(
    town: Res<TownClock>,
    mut units: Query<(Entity, &UnitSeen, &Transform, Option<&mut Health>, Option<&mut Squashed>)>,
    mut last: Local<HashMap<u32, f32>>,
    mut shown: ResMut<Shown>,
    mut commands: Commands,
) {
    let now = town.now();
    let mut here = HashMap::with_capacity(last.len());
    let mut entities = HashMap::with_capacity(last.len());
    for (entity, seen, place, health, squashed) in &mut units {
        entities.insert(seen.id, entity);
        if let Some(was) = last.get(&seen.id)
            && *was > seen.health
        {
            spawn_number(&mut commands, place.translation, was - seen.health);
        }
        here.insert(seen.id, seen.health);
        if let Some(mut health) = health
            && (health.left != seen.health || health.full != seen.full)
        {
            health.left = seen.health;
            health.full = seen.full;
        }
        let lies = seen
            .down
            .map(|(kind, until)| Squashed {
                left: (until - now) as f32,
                kind,
            })
            .filter(|lies| lies.left > 0.0);
        match (lies, squashed) {
            (Some(lies), Some(mut squashed)) => {
                if squashed.kind != lies.kind || (squashed.left - lies.left).abs() > 0.25 {
                    *squashed = lies;
                }
            }
            (Some(lies), None) => {
                commands.entity(entity).insert(lies);
            }
            (None, Some(_)) => {
                commands.entity(entity).remove::<Squashed>();
            }
            (None, None) => {}
        }
    }
    *last = here;
    if shown.0 != entities {
        shown.0 = entities;
    }
}

/// Lands every punch you throw ([`Swung`]) on a unit of another team's in
/// its range, as on a sentry (`hit_sentries`), while the game is on: asked
/// of the server online (`Ask::HitUnit`), offline struck here
/// (`Units::strike`: the damage off it, a walker knocked). No oftener than
/// a body takes a punch, each unit by itself.
fn hit(
    time: Res<Time>,
    mut swings: MessageReader<Swung>,
    game: Option<ResMut<Game>>,
    units: Query<(&Transform, &UnitSeen)>,
    mut reeling: Local<HashMap<u32, f32>>,
    mut requests: MessageWriter<NetAsk>,
) {
    let Some(mut game) = game.filter(|game| game.playing()) else {
        swings.clear();
        reeling.clear();
        return;
    };
    let dt = time.delta_secs();
    reeling.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    if units.is_empty() {
        swings.clear();
        return;
    }
    let file = ui();
    let sector = Sector::of(&file.melee);
    let my_team = game.my_team();
    for swing in swings.read() {
        for (place, seen) in &units {
            let at = place.translation;
            if arena_team(usize::from(seen.owner)) == my_team
                || reeling.contains_key(&seen.id)
                || (swing.feet - at.y).abs() > UNIT_HIGH
                || !sector.holds(swing.facing, at.xz() - swing.at, UNIT_RADIUS)
            {
                continue;
            }
            reeling.insert(seen.id, file.melee.hurt_time);
            if game.online {
                requests.write(NetAsk::HitUnit {
                    id: seen.id,
                    running: swing.running,
                });
            } else {
                let me = game.me;
                game.outfits.reveal(me);
                let damage = rules::punch_damage(file.arena.damage, &game.outfits.kit(me), &game.outfits.team(me));
                // A giant's blow knocks it twice as far, as the server's
                // (`Game::strike_unit`; the integrator's, 2026-12-14).
                let back = rules::black::giant::knock_given(game.outfits.kit(me).giant(game.elapsed), roundtown_net::chat::Weapon::Fists);
                if game.units.strike_hard(seen.id, me, swing.at, swing.running, damage, back).is_some() {
                    debug!("your punch landed on unit {}", seen.id);
                }
            }
        }
    }
}

/// Offline, the units of the game for one frame: who a mind may go for
/// ([`Game::standing`]); their clock, reeling and lying counted, and the
/// void; every walker stepped by its kind's mind over the map the
/// computer's players keep; whoever a bus's front has come to run over;
/// and each end written once as [`Gone`].
#[allow(clippy::type_complexity)]
fn step_offline(
    time: Res<Time>,
    town: Res<TownClock>,
    game: Option<ResMut<Game>>,
    bodies: Query<(&Transform, &Venue, &Seat, Has<Zombie>), (With<WalkCycle>, Without<Dead>, Without<UnitSeen>)>,
    buses: Query<&Lapping>,
    mut gone: MessageWriter<Gone>,
    // Whoever a Life Grip pulls (since 2026-12-14, `black/grip.rs`).
    flying: Query<&Seat, With<crate::black::grip::Flight>>,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    if !game.playing() {
        return;
    }
    let game = &mut *game;
    let dt = time.delta_secs();
    let elapsed = game.elapsed;
    let standing: Vec<(usize, Vec3)> = bodies
        .iter()
        .filter(|(_, venue, seat, zombie)| venue.is_arena() && !*zombie && seat.0 < ARENA_SEATS)
        .filter(|(_, _, seat, _)| !game.outfits.kit(seat.0).unseen(elapsed))
        // Nobody a Life Grip pulls, as the server has it (`gripped`).
        .filter(|(_, _, seat, _)| !flying.iter().any(|flown| flown.0 == seat.0))
        .map(|(at, _, seat, _)| (seat.0, at.translation))
        .collect();
    if game.standing != standing {
        game.standing = standing;
    }
    game.units.tick(dt, town.now(), void_y());
    // (And into the lava, where the map has it: since 2026-12-14.)
    let layout = game.map.layout();
    game.units.take_under(|at| rules::lava_under(layout, at));
    if let Some(brains) = game.brains.as_deref() {
        let walkers: Vec<(u32, UnitKind)> = game.units.all().iter().filter(|unit| unit.kind.walks()).map(|unit| (unit.id, unit.kind)).collect();
        for (id, kind) in walkers {
            let walk = match kind {
                // The `minions` lane's.
                UnitKind::Knight => Vec2::ZERO,
                // The `minions` lane's.
                UnitKind::Ghoul => Vec2::ZERO,
                UnitKind::Car => continue,
            };
            game.units.step(id, &brains.nav, walk, dt);
        }
    }
    let hit: Vec<u32> = game
        .units
        .all()
        .iter()
        .filter(|unit| buses.iter().any(|bus| bus.now.runs_over(&bus.then, unit.was, unit.at(), PLAYER_RADIUS)))
        .map(|unit| unit.id)
        .collect();
    for id in hit {
        if game.units.run_over(id).is_some() {
            info!("a bus ran unit {id} over");
        }
    }
    for end in game.units.take_ended() {
        info!("seat {}'s {:?} {} ended, {:?}, by {:?}", end.owner, end.kind, end.id, end.why, end.by);
        // A Knight killed pays its killer a skull (since 2026-12-15, mine:
        // `rules::black::skulls::FOR_A_KNIGHT`).
        if end.why == roundtown_net::bridge_wars::units::UnitEnd::Killed {
            let paid = game.skulls.unit(end.kind, usize::from(end.owner), end.by.map(usize::from));
            game.pay_skulls(&paid);
        }
        gone.write(Gone(end));
    }
}

/// Offline, a lane's own blasts ([`Blast`]): everyone of another team in
/// its reach hurt through their shield, a number off each, the chat told
/// of a kill and the dead dead, knocked from where it went off if it
/// knocks; the units of other teams ([`Units::blast`]); and the sentries.
#[allow(clippy::type_complexity)]
fn blasts_offline(
    game: Option<ResMut<Game>>,
    mut blasts: MessageReader<Blast>,
    mut bodies: Query<
        (Entity, &Transform, &Venue, &mut Health, &Seat, &mut Shove, &mut PlayerJump),
        (With<WalkCycle>, Without<Dead>, Without<Zombie>, Without<UnitSeen>),
    >,
    mut fed: MessageWriter<Fed>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        blasts.clear();
        return;
    }
    let mut game = game.expect("checked");
    let game = &mut *game;
    for blast in blasts.read() {
        // How hard it knocks, players and units alike: a fireball's its
        // own, an RC Bomb's harder still, anything else's a punch's
        // (`black::rc::knock_of`, the one rule both hosts ask).
        let knock = blast.knocks.then_some(rules::black::rc::knock_of(blast.with));
        let mut hurt = false;
        for (body, place, venue, mut health, seat, mut shove, mut jump) in &mut bodies {
            let feet = place.translation;
            if !venue.is_arena() || seat.0 >= ARENA_SEATS || arena_team(seat.0) == blast.team || !in_reach_of(blast.at, blast.radius, feet) {
                continue;
            }
            let damage = game.outfits.through(seat.0, blast.damage);
            game.outfits.reveal(seat.0);
            health.take(damage);
            hurt = true;
            if let Some(said) = game.struck(seat.0, blast.by, blast.with, feet, health.gone()) {
                fed.write(said);
            }
            spawn_number(&mut commands, feet, damage);
            // As the server's `Game::harm` knocks for `with`: a
            // fireball's harder than a punch (since 2026-12-14, the
            // checker's; a punch's whatever `with` until then).
            if let Some((back, up)) = knock {
                shove.hurt = 0.0;
                shove.knock_by(&mut jump, blast.at.xz(), feet.xz(), false, back, up);
            }
            if health.gone() {
                let dead = game.die(seat.0);
                commands.entity(body).insert(dead);
            }
        }
        let at = blast.at;
        let radius = blast.radius;
        hurt |= !game.units.blast(&|feet| in_reach_of(at, radius, feet), at.xz(), blast.team, blast.damage, Some(blast.by), knock).is_empty();
        game.blast_sentries(&mut commands, at, radius, blast.team, blast.damage);
        if hurt && blast.by < ARENA_SEATS {
            game.outfits.reveal(blast.by);
        }
    }
}

/// Online, a laser or a sentry has shot a unit (`Tell::UnitShot`): its
/// line drawn to where the unit is drawn ([`laser::Shot`]).
fn hear(mut tells: MessageReader<Tell>, units: Query<(&Transform, &UnitSeen)>, mut shots: MessageWriter<laser::Shot>) {
    for tell in tells.read() {
        let Tell::UnitShot { team, unit, from } = *tell else {
            continue;
        };
        let Some((place, _)) = units.iter().find(|(_, seen)| seen.id == unit) else {
            continue;
        };
        shots.write(laser::Shot {
            team,
            at: place.translation,
            from: from.map(Vec3::from_array),
        });
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// How far across one blast of `with`'s knocks a player of another
    /// team standing 2 m from it, offline, in metres a second.
    fn knocked_by(with: Weapon) -> f32 {
        let mut world = World::new();
        world.insert_resource(super::super::tests::a_game());
        world.init_resource::<Messages<Blast>>();
        world.init_resource::<Messages<Fed>>();
        let body = world
            .spawn((
                WalkCycle::default(),
                Transform::from_xyz(2.0, 0.25, 130.0),
                Venue::Arena(ArenaMap::Town),
                Health::of(100.0),
                Seat(1),
                Shove::default(),
                PlayerJump::default(),
            ))
            .id();
        world.resource_mut::<Messages<Blast>>().write(Blast {
            at: Vec3::new(0.0, 0.25, 130.0),
            radius: 4.0,
            team: 0,
            by: 0,
            damage: 10.0,
            with,
            knocks: true,
        });
        world.run_system_once(blasts_offline).expect("it runs");
        world.get::<Shove>(body).expect("a body").across.length()
    }

    #[test]
    fn a_fireball_s_blast_knocks_a_player_as_hard_offline_as_the_server_has_it() {
        let blown = knocked_by(Weapon::Fireball);
        let other = knocked_by(Weapon::Dynamite);
        assert!(other > 0.0);
        assert!((blown / other - rules::FIREBALL_KNOCK).abs() < 1e-3, "{blown} against {other}");
    }
}
