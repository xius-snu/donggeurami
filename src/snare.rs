//! Bridge Wars' traps, as they look and as they hold (since 2026-12-06;
//! Hajun, 2026-12-05: "trap item - 2 amethyst (similar ux as dynamite where
//! u throw the trap at a certain place, and when it lands, after 0.5s it
//! activates and turns invisible (and semi invisible for the team who threw
//! it so u can see where u put ur own trap) kind of like overwatch junkrat
//! trap design (the design file is in assets/trap_hold and
//! assets/trap_active). and when someone step on it, it gives alert to the
//! person who threw that trap that "Someone stepped on your trap!" and the
//! person trapped is stuck there for 10seconds, they can still attack and
//! rotate but not move.  can be used on bridge").
//!
//! A trap is Hajun's model of one lying open (`trap_hold.glb`), thrown
//! along the arch a stick of dynamite is ([`Lob`]), turning flat as it
//! goes. It lies where it came down for everyone to see until it is armed,
//! half a second on; armed, it is drawn faint for its thrower's team and
//! not at all for anyone else ([`dress`]). Whoever it shuts on stands in
//! his model of one shut (`trap_active.glb`), drawn at their feet for as
//! long as they are held ([`shut`]), with the seconds left over them
//! ([`count_down`]), as someone a bus has laid flat has theirs.
//!
//! This is how they look, and what keeps a held body where it is held.
//! **Which traps there are, when one is armed, whom it shuts on and for
//! how long are the rules'** (`roundtown_net::bridge_wars::Snares`): the
//! server's online and this device's own offline (`arena::snares_offline`).
//! Online each trap is an entity the server sends ([`Snare`]) **and takes
//! away from every team but its thrower's as it arms**, so that a device
//! of another team is never told where an armed one lies; who is held, and
//! where, it says of the whole game ([`Held`], on the game's entity), and
//! that a trap of yours has shut on someone it tells you alone
//! (`Tell::Snapped`). Offline the device has every trap, and draws the
//! armed ones of your own team alone.
//!
//! Whoever a trap holds has [`Snared`] on their body: put there from the
//! server's word here ([`follow_held`]) or by the game this device runs.
//! Held, you turn and do not walk or jump (`crate::read_player_input`),
//! build no bridge (`bridge::toggle`), and still punch and use what is on
//! your buttons; a blow lands and knocks you nowhere ([`hold`]).

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::world_serialization::{WorldAsset, WorldAssetRoot};
use bevy_replicon::prelude::Remote;
use roundtown_net::bridge_wars::{Lob, SNARE_ARMS, SNARE_HOLDS, caught};
use roundtown_net::{Member, Snare, Snared as Held, Tell};

use crate::arena::{Fighting, InArena, Notice, TAG_OVER, Wears, on_screen};
use crate::clock::TownClock;
use crate::hud;
use crate::island::{Islands, Venue};
use crate::ui::{UiChanged, ui};
use crate::{Dead, Player, PlayerJump, Shove, Snared, Squashed, ThirdPersonCamera, WalkCycle};

/// Hajun's two models, each with its transforms applied in its own
/// Blender file at the size he made it (`blender/size_traps.py`, scale 1,
/// since 2026-12-06: Hajun, "i want it to be 2.5"): the trap lying open,
/// 2.55 m across and 2.42 deep, and the trap shut, 2.45 m long, 1.07
/// across and 1.24 high. Made half that on the day it came, the open one
/// 1.3 m across (mine, then).
const OPEN: &str = "trap_hold.glb";
const SHUT: &str = "trap_active.glb";
/// How much of itself an armed trap is drawn at for its thrower's team
/// (Hajun: "semi invisible for the team who threw it so u can see where u
/// put ur own trap"): see-through, and still plain from the camera over
/// the fight. Mine: 0.7 since later on 2026-12-06, when Hajun found that
/// "your teammate cannot see the trap"; at 0.45 it was a pale beige on the
/// pad's grey, all but lost from 15.5 m up on a phone.
const FAINT: f32 = 0.7;
/// How many times a trap turns about its own upright on its way.
const TURNS: f32 = 1.5;
/// How fast one with nothing to lie on falls faster, in metres a second a
/// second, and how far it falls before it is taken away: a stick of
/// dynamite's numbers (`dynamite`).
const FALL: f32 = 33.0;
const FALLEN: f32 = 35.0;
/// How fast you are drawn to the middle of the trap that has shut on you,
/// in metres a second: online, where it shut is where the server last had
/// you, and you may have run on a few metres before your device hears of
/// it; a tug back, quick enough to be there well before the server looks
/// (`SNARE_SETTLE` on the server, 1.5 s). 6 m/s until 2026-12-06, when
/// someone 2.5 m past one was still on their way back as the server
/// looked, and was put back. Mine.
const PULL: f32 = 16.0;
/// The seconds left over someone held: how big they are written, as a
/// share of the short side of the screen; how far up the screen the name
/// and the bar over anyone else reach, which the seconds stand over, and
/// the gap left under them: all as the seconds over someone lying flat
/// are (`arena::squash`). And how far over your own head yours are, who
/// have neither name nor bar: as far as "Invisible (12s)" is (`utility`),
/// and that much higher again while that is written there too.
const CLOCK_TEXT: f32 = 4.0;
const TAG_TALL: f32 = 4.0;
const CLOCK_GAP: f32 = 0.5;
const MINE_UP: f32 = 7.5;
const UNSEEN_TALL: f32 = 4.5;

/// A trap as it is drawn: its way through the air and how far along it is
/// ([`Lob`]: it is armed [`SNARE_ARMS`] after it comes down); who threw
/// it, by seat; whose word it goes by ([`Source`]); whether whoever runs
/// the game has taken it away; what has become of it ([`Lies`]); which way
/// it lies; the part of it that is its model, once it has one; and how
/// that was last drawn ([`Shown`]).
#[derive(Component)]
pub(crate) struct Trap {
    lob: Lob,
    seat: usize,
    source: Source,
    gone: bool,
    lies: Lies,
    yaw: f32,
    model: Option<Entity>,
    shown: Option<Shown>,
}

/// Whose word a trap drawn here goes by: the game this device runs, where
/// it is the trap of this number (`roundtown_net::bridge_wars::Laid::id`);
/// or the server, whose entity for it this is, thrown at this time by the
/// server's clock, which is the town's.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Source {
    Own(u32),
    Served { entity: Entity, born: f64 },
}

/// What has become of a trap: still in the air; lying where it came down;
/// or falling, this fast, with nothing to lie on.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Lies {
    Flying,
    Lying,
    Falling(f32),
}

/// How a trap's model is drawn: as it is; faint, for the team it is armed
/// for; or not at all.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shown {
    Solid,
    Faint,
    Hidden,
}

impl Trap {
    /// Which of the traps of the game this device runs it is, if it is
    /// one of those and the game still has it.
    pub(crate) fn own(&self) -> Option<u32> {
        match self.source {
            Source::Own(id) if !self.gone => Some(id),
            _ => None,
        }
    }

    /// It is this far along, in seconds since it was thrown: the word of
    /// the game this device runs.
    pub(crate) fn follow(&mut self, age: f32) {
        if self.lob.age != age {
            self.lob.age = age;
        }
    }

    /// Whoever runs the game has it no longer: it has shut, been blown up,
    /// made way for a fourth, or has nothing to lie on. What is drawn of it
    /// is gone, or falls ([`fly`]).
    pub(crate) fn let_go(&mut self) {
        if !self.gone {
            self.gone = true;
        }
    }

    /// Whether it is armed: lying, and for as long as that takes.
    fn armed(&self) -> bool {
        self.lies == Lies::Lying && self.lob.age >= self.lob.secs() + SNARE_ARMS
    }
}

/// The part of a [`Trap`] that is its model: what turns as it flies, and
/// what is drawn faint or put away once it is armed. A part of its own,
/// because the trap itself is shown and hidden with the island it is on
/// (`island::show_where_i_am`), every frame.
#[derive(Component)]
struct Model;

/// A trap shut on someone, drawn at their feet while they are held: on
/// whom.
#[derive(Component)]
struct Shut {
    on: Entity,
}

/// The seconds left written over someone a trap holds: over whom.
#[derive(Component)]
struct SnareClock(Entity);

/// The two models, and the faint copy of each of the open one's materials
/// that an armed trap is drawn in for its own team, by the material it is
/// a copy of.
#[derive(Resource)]
struct Look {
    open: Handle<WorldAsset>,
    shut: Handle<WorldAsset>,
    faint: HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>,
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, load).add_systems(
        Update,
        (
            (follow_server, fit_out, fly, dress).chain(),
            // Who is held, and held there, once everyone has moved this
            // frame; the trap shut on each of them after.
            (follow_held, hold, shut).chain().after(crate::move_bodies).before(crate::follow_camera),
            hear,
            count_down.after(crate::follow_camera),
            recolour,
        ),
    );
}

fn load(assets: Res<AssetServer>, mut commands: Commands) {
    commands.insert_resource(Look {
        open: assets.load(GltfAssetLabel::Scene(0).from_asset(OPEN)),
        shut: assets.load(GltfAssetLabel::Scene(0).from_asset(SHUT)),
        faint: HashMap::new(),
    });
}

/// A trap setting out on `lob`, thrown by whoever is in `seat`, on
/// `venue`, the fight's; by whose word it goes from here ([`Source`]).
/// Its model is put on it a frame later ([`fit_out`]). [`InArena`], to go
/// with the game.
pub(crate) fn throw(commands: &mut Commands, lob: Lob, seat: usize, source: Source, venue: Venue) -> Entity {
    commands
        .spawn((
            Trap {
                lob,
                seat,
                source,
                gone: false,
                lies: Lies::Flying,
                yaw: turned(lob.to),
                model: None,
                shown: None,
            },
            InArena,
            venue,
            Name::new("Trap"),
            Transform::from_translation(lob.at()),
            // Shown with the island it is on (`island::show_where_i_am`).
            Visibility::Hidden,
        ))
        .id()
}

/// Which way a trap lying at `at` is turned, about its upright, in
/// radians: thrown by where it lies, so that no two lie alike, and the
/// same on every device, which the server tells only where one is. The
/// trap shut on whoever stepped on one stands the same way, being held at
/// its middle ([`shut`]): the two models are one trap, the bar its jaws
/// turn on along the same line in both.
fn turned(at: Vec3) -> f32 {
    ((at.x * 12.9898 + at.z * 78.233).sin() * 43_758.547).rem_euclid(1.0) * TAU
}

/// Online, the traps are the server's: each it sends is thrown here as it
/// comes, as far along as the town's clock says it is by now (a device
/// that comes into a game under way is sent the ones lying armed for its
/// team, which lie there from the first frame), on the fight's venue
/// (`Fighting::served_on`; one sent before this device knew where the
/// fight was is moved there as soon as it does, `arena::settle`).
fn follow_server(
    fresh: Query<(Entity, &Snare), (With<Remote>, Added<Snare>)>,
    fighting: Res<Fighting>,
    clock: Res<TownClock>,
    me: Query<&Venue, With<Player>>,
    mut commands: Commands,
) {
    if fresh.is_empty() {
        return;
    }
    let venue = fighting.served_on(me.single().ok().copied());
    for (entity, snare) in &fresh {
        let age = if clock.is_the_servers() { ((clock.now() - snare.at) as f32).max(0.0) } else { 0.0 };
        let source = Source::Served { entity, born: snare.at };
        let thrown = throw(&mut commands, snare.lob(age), usize::from(snare.seat), source, venue);
        fighting.settle_later(&mut commands, thrown);
    }
}

/// Puts its model on each trap, the frame after it is thrown: Hajun's
/// trap lying open.
fn fit_out(look: Res<Look>, mut fresh: Query<(Entity, &mut Trap), Added<Trap>>, mut commands: Commands) {
    for (entity, mut trap) in &mut fresh {
        let model = commands
            .spawn((
                Model,
                Name::new("Trap, open"),
                WorldAssetRoot(look.open.clone()),
                Transform::from_rotation(Quat::from_rotation_y(trap.yaw)),
                Visibility::Inherited,
                ChildOf(entity),
            ))
            .id();
        trap.model = Some(model);
    }
}

/// Moves every trap on: along its arch, turning flat about its upright,
/// and down to lie where it lands, the way it lies ([`turned`]). How far
/// along one is, is its game's word: the town's clock, for the server's,
/// since the time the server threw it; the rules' own count, for one of a
/// game this device runs (`arena::snares_offline`, [`Trap::follow`]).
///
/// One whoever runs the game has taken away ([`Trap::let_go`], or the
/// server's entity for it gone: it shut on someone, a blast took it, its
/// thrower armed a fourth, it came down on nothing or what it lay on went;
/// or, for a device of another team, it armed) is gone here at once if it
/// has ground under it on this device, and falls into the void if it has
/// none. It lies or falls by the game's word alone: a trap the game still
/// has lies where the game has it, whatever this device makes of the
/// ground there.
fn fly(
    time: Res<Time>,
    clock: Res<TownClock>,
    islands: Res<Islands>,
    sources: Query<(), With<Snare>>,
    mut traps: Query<(Entity, &mut Trap, &Venue, &mut Transform), Without<Model>>,
    mut models: Query<&mut Transform, With<Model>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, mut trap, &venue, mut transform) in &mut traps {
        if let Source::Served { entity: source, .. } = trap.source
            && !trap.gone
            && !sources.contains(source)
        {
            trap.gone = true;
        }
        let age = match trap.source {
            _ if trap.gone => trap.lob.age + dt,
            Source::Served { born, .. } if clock.is_the_servers() => ((clock.now() - born) as f32).max(0.0),
            Source::Served { .. } => trap.lob.age + dt,
            Source::Own(_) => trap.lob.age,
        };
        if trap.lob.age != age {
            trap.lob.age = age;
        }
        let to = trap.lob.to;
        let island = islands.get(venue);
        let grounded = || {
            let ground = |spot: Vec2| island.and_then(|island| island.floor(spot, to.y + 1.0)).is_some_and(|floor| (floor - to.y).abs() < 1.0);
            caught(to.xz(), ground)
        };
        let mut at = transform.translation;
        match trap.lies {
            Lies::Flying => {
                at = trap.lob.at();
                if trap.lob.down() {
                    if !trap.gone {
                        trap.lies = Lies::Lying;
                    } else if grounded() {
                        commands.entity(entity).despawn();
                        continue;
                    } else {
                        // On down as fast as it was coming.
                        trap.lies = Lies::Falling(4.0 * trap.lob.apex() / trap.lob.secs());
                    }
                }
            }
            Lies::Lying => {
                at = to;
                if trap.gone {
                    if grounded() {
                        commands.entity(entity).despawn();
                        continue;
                    }
                    trap.lies = Lies::Falling(0.0);
                }
            }
            Lies::Falling(speed) => {
                at.y -= speed * dt;
                trap.lies = Lies::Falling(speed + FALL * dt);
                if at.y < to.y - FALLEN {
                    commands.entity(entity).despawn();
                    continue;
                }
            }
        }
        if transform.translation != at {
            transform.translation = at;
        }
        let turn = match trap.lies {
            Lies::Flying => {
                let share = (trap.lob.age / trap.lob.secs()).clamp(0.0, 1.0);
                Quat::from_rotation_y(trap.yaw - (1.0 - share) * TURNS * TAU)
            }
            Lies::Lying => Quat::from_rotation_y(trap.yaw),
            // Over and over as it falls.
            Lies::Falling(speed) => Quat::from_rotation_y(trap.yaw) * Quat::from_rotation_x(speed * 0.6),
        };
        if let Some(mut model) = trap.model.and_then(|model| models.get_mut(model).ok())
            && model.rotation != turn
        {
            model.rotation = turn;
        }
    }
}

/// Draws each trap as whoever looks may see it: as it is until it is
/// armed (Hajun: "when it lands, after 0.5s it activates and turns
/// invisible"); armed, faint for its thrower's team ("semi invisible for
/// the team who threw it so u can see where u put ur own trap"), each
/// part of its model in a see-through copy of its own material, and not
/// at all for anyone else. Online the server takes an armed trap away from
/// every other team's devices, and this only hides one for the moment
/// before that word comes; offline it is what hides them. In a game the
/// computer plays alone, to be looked on at (`arena::watch`), every armed
/// trap is drawn faint, whoever's: nobody's team is yours there. And one
/// an EMP has switched off is drawn faint for everyone while it is off
/// (since 2026-12-13, Hajun: "the traps become visible too for the
/// duration"; `black::emp`), online the server sending it to every device
/// meanwhile. Written once as a trap's look changes.
#[allow(clippy::too_many_arguments)]
fn dress(
    fighting: Res<Fighting>,
    off: Res<crate::black::emp::Seen>,
    served: Query<&Snare>,
    mut traps: Query<&mut Trap>,
    mut models: Query<&mut Visibility, With<Model>>,
    children: Query<&Children>,
    parts: Query<&MeshMaterial3d<StandardMaterial>>,
    mut look: ResMut<Look>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let my_team = fighting.seat.and_then(|seat| fighting.team_of(usize::from(seat)));
    for mut trap in &mut traps {
        let Some(model) = trap.model else {
            continue;
        };
        let mine = fighting.watched || (my_team.is_some() && fighting.team_of(trap.seat) == my_team);
        // Switched off by an EMP: seen by everyone meanwhile.
        let id = match trap.source {
            Source::Own(id) => Some(id),
            Source::Served { entity, .. } => served.get(entity).ok().map(|snare| snare.id),
        };
        let mine = mine || id.is_some_and(|id| off.traps_off.binary_search(&id).is_ok());
        let wanted = match (trap.lies, trap.armed(), mine) {
            // Falling, it keeps the look it had.
            (Lies::Falling(_), ..) => trap.shown.unwrap_or(Shown::Solid),
            (_, false, _) => Shown::Solid,
            (_, true, true) => Shown::Faint,
            (_, true, false) => Shown::Hidden,
        };
        if trap.shown == Some(wanted) {
            continue;
        }
        let Ok(mut shown) = models.get_mut(model) else {
            continue;
        };
        if wanted == Shown::Faint {
            // Each part of the model in the faint copy of its material:
            // not until the model has loaded, and put away until then, so
            // that an armed trap is never drawn solid first.
            let mut swapped = false;
            for part in children.iter_descendants(model) {
                let Ok(real) = parts.get(part) else {
                    continue;
                };
                let faint = match look.faint.get(&real.0.id()) {
                    Some(faint) => faint.clone(),
                    None => {
                        let Some(mut copy) = materials.get(&real.0).cloned() else {
                            continue;
                        };
                        copy.base_color = copy.base_color.with_alpha(copy.base_color.alpha() * FAINT);
                        copy.alpha_mode = AlphaMode::Blend;
                        let faint = materials.add(copy);
                        look.faint.insert(real.0.id(), faint.clone());
                        faint
                    }
                };
                commands.entity(part).insert(MeshMaterial3d(faint));
                swapped = true;
            }
            if !swapped {
                shown.set_if_neq(Visibility::Hidden);
                continue;
            }
        }
        shown.set_if_neq(if wanted == Shown::Hidden { Visibility::Hidden } else { Visibility::Inherited });
        trap.shown = Some(wanted);
    }
}

/// Online, puts [`Snared`] on everyone the server says a trap holds
/// ([`Held`], on the game's entity) and takes it off as it lets them go:
/// you, by your seat, and everyone else by the seat their id has in the
/// fight, each with where they are held and how much longer, by the
/// town's clock. Offline the game this device runs does the same
/// (`arena::snares_offline`).
#[allow(clippy::type_complexity)]
fn follow_held(
    fighting: Res<Fighting>,
    clock: Res<TownClock>,
    held: Query<&Held, With<Remote>>,
    mut bodies: Query<(Entity, Option<&Member>, Option<&mut Snared>, Has<Dead>, Has<Player>), With<WalkCycle>>,
    mut commands: Commands,
) {
    if !(fighting.online && fighting.playing) {
        return;
    }
    let now = clock.now();
    let nobody = Held::default();
    let held = held.single().unwrap_or(&nobody);
    for (body, member, snared, dead, mine) in &mut bodies {
        let seat = if mine {
            fighting.seat.map(usize::from)
        } else {
            member.and_then(|member| fighting.members.iter().position(|id| *id == member.id && member.id != 0))
        };
        let hold = seat
            .and_then(|seat| held.hold(seat))
            .map(|(until, at)| Snared {
                at,
                // (No longer than a trap holds: until the town's clock is
                // the server's, as a device comes online, it may be a long
                // way out.)
                left: ((until - now) as f32).min(SNARE_HOLDS),
            })
            .filter(|hold| hold.left > 0.0 && !dead);
        match (hold, snared) {
            (Some(hold), Some(mut snared)) => {
                snared.set_if_neq(hold);
            }
            (Some(hold), None) => {
                commands.entity(body).insert(hold);
            }
            (None, Some(_)) => {
                commands.entity(body).remove::<Snared>();
            }
            (None, None) => {}
        }
    }
}

/// Keeps everyone a trap holds where they are held ([`Snared`]): a blow
/// that lands on one takes and knocks them nowhere ([`Shove::pinned`]),
/// nothing a blow had them going by carries them on, and they do not
/// rise; and you, as one shuts on you, are drawn to its middle, a pace at
/// the most (the server puts back a device that stays out of it,
/// `SNARE_SLACK`), and told so across the screen ("You're trapped!").
/// The computer's players are stood there by their own brains
/// (`roundtown_net::bots`), and everyone else online by their own devices.
/// As a fight ends, nobody is held; and whoever is let go is knocked
/// about again as anyone is, unless a bus has them lying flat.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn hold(
    time: Res<Time>,
    fighting: Res<Fighting>,
    mut held: Query<(Entity, &Snared, &Venue, &mut Transform, Option<&mut Shove>, Option<&mut PlayerJump>, Has<Player>)>,
    trapped: Query<(), (Added<Snared>, With<Player>)>,
    mut freed: RemovedComponents<Snared>,
    mut loose: Query<(&mut Shove, Has<Squashed>), Without<Snared>>,
    mut notices: MessageWriter<Notice>,
    mut commands: Commands,
) {
    for body in freed.read() {
        if let Ok((mut shove, flat)) = loose.get_mut(body)
            && shove.pinned
            && !flat
        {
            shove.pinned = false;
        }
    }
    // A game the computer plays alone is nobody's to be told of.
    if !trapped.is_empty() && !fighting.watched {
        notices.write(Notice(ui().words.arena.snared.clone()));
    }
    let dt = time.delta_secs();
    for (body, snared, &venue, mut transform, shove, jump, mine) in &mut held {
        if !fighting.playing || fighting.venue != Some(venue) {
            commands.entity(body).remove::<Snared>();
            continue;
        }
        if let Some(mut shove) = shove {
            if !shove.pinned {
                shove.pinned = true;
            }
            if shove.across != Vec2::ZERO {
                shove.across = Vec2::ZERO;
            }
        }
        if let Some(mut jump) = jump
            && jump.velocity_y > 0.0
        {
            jump.velocity_y = 0.0;
        }
        if mine {
            let gap = (snared.at - transform.translation).with_y(0.0);
            let far = gap.length();
            if far > 0.005 {
                transform.translation += gap * ((PULL * dt).min(far) / far);
            }
        }
    }
}

/// Draws Hajun's trap shut at the feet of everyone one holds, for as long
/// as it does: where they are held, turned as the trap that lay there was
/// ([`turned`]). Whoever is held unseen, on an invisibility potion, is
/// given away by it, and by the seconds over them: the trap is seen to
/// have shut on someone.
fn shut(
    look: Res<Look>,
    held: Query<(Entity, &Snared, &Venue)>,
    mut shuts: Query<(Entity, &Shut, &mut Transform)>,
    mut commands: Commands,
) {
    for (body, snared, &venue) in &held {
        if shuts.iter().any(|(_, shut, _)| shut.on == body) {
            continue;
        }
        commands.spawn((
            Shut { on: body },
            InArena,
            venue,
            Name::new("Trap, shut"),
            WorldAssetRoot(look.shut.clone()),
            Transform::from_translation(snared.at).with_rotation(Quat::from_rotation_y(turned(snared.at))),
            // Shown with the island it is on (`island::show_where_i_am`).
            Visibility::Hidden,
        ));
    }
    for (entity, shut, mut place) in &mut shuts {
        match held.get(shut.on) {
            Ok((_, snared, _)) => {
                if place.translation != snared.at {
                    place.translation = snared.at;
                    place.rotation = Quat::from_rotation_y(turned(snared.at));
                }
            }
            Err(_) => commands.entity(entity).despawn(),
        }
    }
}

/// Online, a trap of yours has shut on someone (`Tell::Snapped`, told to
/// its thrower alone): said across your screen, in Hajun's words, in its
/// turn among the game's headlines (`arena::say_notices`). Offline the
/// game this device runs says the same (`arena::snares_offline`).
fn hear(mut tells: MessageReader<Tell>, fighting: Res<Fighting>, mut notices: MessageWriter<Notice>) {
    for tell in tells.read() {
        if matches!(tell, Tell::Snapped { .. }) && fighting.online {
            notices.write(Notice(ui().words.arena.snare_sprung.clone()));
        }
    }
}

/// What is written over someone held with `left` seconds to go: the whole
/// seconds, counted down from ten, "10s" to "1s", as over someone lying
/// flat.
fn seconds_left(left: f32) -> String {
    format!("{}s", left.max(0.0).ceil().max(1.0) as u32)
}

/// Writes the seconds left over everyone a trap holds, you among them
/// (the integrator's, 2026-12-05: whoever is caught "sees how long is
/// left in some plain way"; mine: as someone a bus has laid flat does),
/// each laid out once and moved over its body without being laid out
/// again: over the name and the bar of anyone else, and over your own
/// head, clear of "Invisible (12s)" if that is written there. Not over
/// someone lying flat as well, who has those seconds over them and will
/// be let go by both together or the trap first.
#[allow(clippy::type_complexity)]
fn count_down(
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    windows: Query<&Window>,
    held: Query<(Entity, &Transform, &Snared, &Venue, Has<Player>, Has<Dead>, Has<Squashed>, Option<&Wears>), Without<ThirdPersonCamera>>,
    here: Query<&Venue, With<Player>>,
    mut clocks: Query<(Entity, &SnareClock, &mut Text, &mut Visibility, &mut UiTransform, &ComputedNode)>,
    mut commands: Commands,
) {
    for (body, ..) in &held {
        if !clocks.iter().any(|(_, of, ..)| of.0 == body) {
            commands.spawn((
                InArena,
                SnareClock(body),
                Name::new("Seconds left in a trap"),
                hud::words(String::new(), CLOCK_TEXT, ui().colours.arena.snared),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    top: Val::ZERO,
                    ..default()
                },
                UiTransform::default(),
                Visibility::Hidden,
                GlobalZIndex(-1),
            ));
        }
    }
    let (Ok((camera, eye)), Ok(window)) = (cameras.single(), windows.single()) else {
        return;
    };
    let eye = GlobalTransform::from(*eye);
    let mine_here = here.single().ok().copied();
    let vmin = window.width().min(window.height()) / 100.0;
    for (clock, of, mut text, mut shown, mut place, node) in &mut clocks {
        let Ok((_, body, snared, &venue, mine, dead, flat, wears)) = held.get(of.0) else {
            commands.entity(clock).despawn();
            continue;
        };
        let point = (mine_here == Some(venue) && !dead && !flat)
            .then(|| camera.world_to_viewport(&eye, body.translation + Vec3::Y * TAG_OVER).ok())
            .flatten()
            .filter(|point| on_screen(window, *point));
        let Some(head) = point else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let said = seconds_left(snared.left);
        if text.0 != said {
            text.0 = said;
        }
        let up = if !mine {
            CLOCK_GAP + TAG_TALL
        } else if wears.is_some_and(|wears| wears.unseen) {
            MINE_UP + UNSEEN_TALL
        } else {
            MINE_UP
        };
        let size = node.size() * node.inverse_scale_factor();
        place.set_if_neq(UiTransform {
            translation: Val2::px(head.x - size.x * 0.5, head.y - up * vmin - size.y),
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        });
        shown.set_if_neq(Visibility::Inherited);
    }
}

/// Takes the seconds' colour again as the file changes on desktop.
fn recolour(changed: Res<UiChanged>, mut written: Query<&mut TextColor, With<SnareClock>>) {
    if !changed.is_changed() || changed.is_added() {
        return;
    }
    let colour = TextColor(ui().colours.arena.snared);
    for mut ink in &mut written {
        ink.set_if_neq(colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seconds_left_in_a_trap_are_whole_and_count_down_from_ten_to_one() {
        assert_eq!(seconds_left(SNARE_HOLDS), "10s");
        assert_eq!(seconds_left(9.99), "10s");
        assert_eq!(seconds_left(9.0), "9s");
        assert_eq!(seconds_left(0.4), "1s");
        // Never nothing, in the frame before they are let go.
        assert_eq!(seconds_left(0.0), "1s");
        assert_eq!(seconds_left(-0.1), "1s");
    }

    #[test]
    fn a_trap_and_the_trap_shut_where_it_lay_are_turned_alike_and_no_two_traps_alike() {
        let lies = Vec3::new(-6.0, 0.25, 126.0);
        assert_eq!(turned(lies), turned(lies));
        assert!((0.0..TAU).contains(&turned(lies)));
        // A pace off, turned another way.
        let beside = turned(lies + Vec3::X);
        assert!((beside - turned(lies)).abs() > 0.05, "{beside} and {}", turned(lies));
    }
}
