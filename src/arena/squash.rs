//! Bridge Wars' buses run over whoever is in front of them (since
//! 2026-11-16; Hajun: "in the bridge wars minigame map, i want 2 buses to
//! go 2x normal speed around the road. and when a person is standing in
//! front of the moving bus, the bus 'squishes' that person, so the person
//! is squashed on the road for 10 second. they cannot move for 10second,
//! they are doing a 'flat on the ground with leg and arms extended outward
//! like a starfish' 'face towards the ground' emote with a 10s timer text
//! above the player, where they can be attacked by other players too
//! (being attacked doesnt reduce the timer) and they also take an initial
//! -20hp dmg. if they are already squished, they cannot be squished twice
//! even if another bus come, until they get up, and they can be squished
//! again. obviously u shouldnt be squished when u are on the side of the
//! bus trying to go in the bus from the side, only the front of the bus
//! should squish. this goes for ai too").
//!
//! The buses themselves are `car`'s (`car::Lapping`): the town's bus, one
//! to each of the four lanes of the ring of road round the pond in the
//! middle of the map since 2026-11-17 (two on its outside lane the day
//! before), going as the game has them (`roundtown_net::bridge_wars::Buses`,
//! [`steer_buses`]): online as the server sends it, offline as this device
//! drives them itself. **A bus stopped short of a crossing while anyone of
//! the players was on it**, from 2026-11-17 (Hajun: "the bus will stop
//! before the crosswalk if there is a person on the crosswalk until they
//! cross it ... It will not stop for ppl who are not on the crosswalk but
//! rather on the road and go over them like now"), and none ran over
//! anyone of the players who was on one; a zombie was not stopped for
//! (mine). **Since 2026-12-13 none stops** (Hajun: "bus will no longer
//! stop even if player is in crossway";
//! `roundtown_net::bridge_wars::STOPS_AT_CROSSINGS`, off): a bus goes
//! round at full speed, and runs over whoever its front comes to on a
//! crossing as anywhere on the road.
//!
//! * **Who says someone has been run over** ([`run_over`]). Your own
//!   device says it of you, online or off: it is where your body and the
//!   bus are at the very moment, as it is for a fall, and you are flat
//!   before the bus's floor has scooped you up; online it asks the server
//!   (`NetAsk::RunOver`), which takes the damage off you and has you flat
//!   for everyone. In a game played offline this device says it of
//!   everyone, the computer's players and the zombies with you, and takes
//!   the damage off them itself. Online, everyone else is the server's to
//!   say, or their own device's ([`follow_flat`], `Flattened`).
//! * **Only a bus's front** (`Bus::runs_over`): someone who was ahead of
//!   its front face a frame ago and whom the face has reached, within its
//!   width. Walking into its side you bump into it, or walk in at a
//!   doorway, as on the town's; riding it, in it or on its roof, you are
//!   carried.
//! * **Flat** (`crate::Squashed`): for `SQUASH_SECS`, ten seconds, lying
//!   on your face where you were with your arms and legs spread
//!   ([`lay_out`], `crate::squash_offset`), the seconds left written over
//!   you ([`count_down`]); you walk nowhere, jump, punch, build and use
//!   nothing; you are in nobody's way; a blow lands on you as on anyone,
//!   takes nothing off the time, and knocks you nowhere (mine: "they
//!   cannot move for 10second"); and no bus runs you over again until you
//!   are up. `SQUASH_DAMAGE`, 20, comes off your health as it happens,
//!   less what your shield keeps off, as a fireball's 20 does; with no
//!   more health than that, it kills you, which the chat says
//!   (`Feed::RunOver`).

use roundtown_net::bridge_wars::{BUS_ROAD, Buses, Down, Lying, SQUASH_DAMAGE, SQUASH_SECS, STOPS_AT_CROSSINGS, stopped_for};
use roundtown_net::{Flattened, UnitSeen};

use super::*;
use crate::car::{ArenaBuses, Lapping, ROAD};
use crate::clock::TownClock;
use crate::{Drinking, FLAT_BACK, FLAT_LIFT, FLAT_SQUASH, ForShow, Riding, Squashed, WalkBone};

/// How big the seconds left over someone lying flat are written, as a
/// share of the short side of the screen: bigger than a name over a head,
/// to be read at a glance from over the fight. How far from their middle
/// someone lying flat reaches, in metres, across them and along them, head
/// or feet, which what is written over them is clear of whichever way
/// they lie ([`far_end`]); how far up the screen the name and the bar
/// over anyone else reach from there, as such a share, the seconds
/// standing over those; and the gap left under them.
const CLOCK_TEXT: f32 = 4.0;
const FLAT_ACROSS: f32 = 0.55;
const FLAT_ALONG: f32 = 1.2;
const TAG_TALL: f32 = 4.0;
const CLOCK_GAP: f32 = 0.5;

/// How fast someone lying down who was in the air comes down to the
/// floor under them, in metres a second (since 2026-12-13, mine): slammed
/// in a jump, or asleep on a plank that fell.
const FLAT_FALL: f32 = 20.0;

/// How a sleeper's model lies on its back (since 2026-12-13, mine, by the
/// picture): how high over the ground its middle is, and how far along
/// the way it faced its model is put, so that its middle lies where it
/// stood ([`FLAT_LIFT`], [`FLAT_BACK`] for one on its face).
const SLEEP_LIFT: f32 = 0.2;
const SLEEP_BACK: f32 = -0.8;

/// The seconds left written over someone lying flat: whose.
#[derive(Component)]
struct FlatClock(Entity);

/// A body lying flat as it is drawn: which of its parts is its model, and
/// how that stood in it before it was laid down, to stand it up again by.
#[derive(Component)]
struct Laid {
    model: Entity,
    rest: Transform,
    kind: Down,
}

pub(super) fn plugin(app: &mut App) {
    // Before the buses are put where they are going.
    app.add_systems(PreUpdate, steer_buses.before(crate::car::drive));
    app.add_systems(
        Update,
        (
            // Once everyone has moved this frame, and before the fight's
            // dead and wounds are counted.
            (run_over, follow_flat, lie).chain().after(crate::move_bodies).before(reap),
            lay_out.after(lie),
            count_down.after(crate::follow_camera),
        ),
    );
}

/// Whether whoever is in `seat`, standing at `at` in a game played
/// offline, was killed by the bus that has just run them over, the damage
/// taken off `health`: and if so, dead as anyone is ([`Game::die`]), what
/// they held of sapphire and amethyst dropped round them on the road, and
/// the chat told.
fn hurt_offline(game: &mut Game, seat: usize, at: Vec3, health: &mut Health, fed: &mut MessageWriter<Fed>) -> Option<Dead> {
    let damage = game.outfits.through(seat, SQUASH_DAMAGE);
    game.outfits.reveal(seat);
    health.take(damage);
    if !health.gone() {
        return None;
    }
    if seat < ARENA_SEATS {
        fed.write(Fed(Feed::RunOver { seat: seat as u8 }));
    }
    game.run_down(seat, at);
    Some(game.die(seat))
}

/// Lays a seat's body down as `kind` for `secs`, in a game this device
/// plays offline (yours, one of the computer's players', a zombie's), by
/// the one rule ([`Lying::lay`]: the later end; asleep and run over or
/// slammed, flat instead; flat and put to sleep, as it was) on what it has
/// (`lying`): whether anything changed. What a lane calls offline (since
/// 2026-12-13); [`lie`] keeps it there from the frame after.
pub(crate) fn lay_down(commands: &mut Commands, body: Entity, lying: Option<&Squashed>, kind: Down, secs: f32) -> bool {
    let mut now = lying.map_or(Lying::default(), |squashed| Lying {
        kind: squashed.kind,
        left: squashed.left,
    });
    if !now.lay(kind, secs) {
        return false;
    }
    commands.entity(body).remove::<Drinking>().insert(Squashed {
        left: now.left,
        kind: now.kind,
    });
    true
}

/// Whoever was asleep and has been hurt is woken, in a game played
/// offline (since 2026-12-13): up the frame after ([`lie`]). The one place
/// for every way to be hurt offline, each taking it off their `Health`
/// ([`Health::take`]); the blow that woke them knocked them nowhere, as
/// they lay pinned when it landed. Hurt is less health than this saw of
/// them a frame before, or, the first frame they are seen asleep, a blow
/// since `regen` last counted (since 2026-12-14, the checker's: until then
/// a blow struck after this and before `regen` in a frame, by a lane's
/// system ordered against neither, was never seen, `regen` having counted
/// the time since it by the next frame).
pub(super) fn wake(
    game: Option<Res<Game>>,
    mut sleepers: Query<(Entity, &Health, &mut Squashed), Without<UnitSeen>>,
    mut was: Local<HashMap<Entity, f32>>,
) {
    if game.is_none_or(|game| game.online) {
        was.clear();
        return;
    }
    let mut now = HashMap::with_capacity(was.len());
    for (body, health, mut squashed) in &mut sleepers {
        if squashed.kind != Down::Asleep || squashed.left <= 0.0 {
            continue;
        }
        let hurt = match was.get(&body) {
            Some(&before) => health.left < before,
            None => health.since_hit == 0.0,
        };
        if hurt {
            squashed.left = 0.0;
        } else {
            now.insert(body, health.left);
        }
    }
    *was = now;
}

/// How the buses are going in the game you are in ([`ArenaBuses`], since
/// 2026-11-17): online, as the server last sent it; offline, as this
/// device drives them, by the town's clock, each thrown round its lane as
/// the game is first looked at and stopping short of the next crossing
/// ahead of it that any of the players is on, for as long as they are
/// (`Buses::drive`): standing, not riding a bus, nor dead. Not a zombie.
/// None stops since 2026-12-13 (`STOPS_AT_CROSSINGS`, off).
#[allow(clippy::type_complexity)]
fn steer_buses(
    game: Option<ResMut<Game>>,
    town: Res<TownClock>,
    sent: Query<&Buses, (With<Remote>, Changed<Buses>)>,
    bodies: Query<(&Transform, &Venue, &Seat, Option<&Riding>), (With<WalkCycle>, Without<Dead>, Without<ForShow>)>,
    mut log: ResMut<ArenaBuses>,
) {
    // Only the town's map has roads (Mars, since later on 2026-12-11, has
    // none): with no buses there, none is driven.
    let Some(mut game) = game.filter(|game| game.layout().buses) else {
        return;
    };
    if game.online {
        for buses in &sent {
            log.0.take(buses);
        }
        return;
    }
    let clock = town.now();
    let mut crowded = [false; 4];
    for (place, &venue, seat, riding) in &bodies {
        if venue != ROAD || seat.0 >= ARENA_SEATS || riding.is_some_and(|riding| riding.0.is_some()) {
            continue;
        }
        if let Some(crossing) = stopped_for(place.translation, STOPS_AT_CROSSINGS) {
            crowded[crossing] = true;
        }
    }
    let buses = game.buses.get_or_insert_with(|| Buses::new(clock, &mut || fastrand::f32()));
    buses.drive(clock, crowded);
    let buses = *buses;
    log.0.take(&buses);
}

/// Has each bus run over whoever its front has come to, of those this
/// device says it of: you, always; and in a game played offline everyone,
/// the computer's players and the zombies. Nobody riding a bus, nobody
/// dead, and nobody lying flat already.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn run_over(
    game: Option<ResMut<Game>>,
    buses: Query<&Lapping>,
    islands: Res<Islands>,
    mut bodies: Query<
        (
            Entity,
            &mut Transform,
            &Venue,
            &Seat,
            Option<&mut Health>,
            &mut PlayerJump,
            &mut Shove,
            Option<&mut Riding>,
            Has<Player>,
            Has<Remote>,
            Option<&Squashed>,
        ),
        // (Nor whoever a Life Grip pulls: since 2026-12-13.)
        (With<WalkCycle>, Without<Dead>, Without<ForShow>, Without<crate::black::grip::Flight>),
    >,
    // Where each stood a frame ago, and whether it was riding a bus then.
    mut stood: Local<HashMap<Entity, (Vec3, bool)>>,
    (mut requests, mut fed): (MessageWriter<NetAsk>, MessageWriter<Fed>),
    mut bridging: ResMut<bridge::Bridging>,
    mut commands: Commands,
) {
    let Some(mut game) = game.filter(|game| game.playing()) else {
        stood.clear();
        return;
    };
    let buses: Vec<Lapping> = buses.iter().copied().collect();
    let mut here: HashMap<Entity, (Vec3, bool)> = HashMap::with_capacity(stood.len());
    for (body, mut transform, &venue, seat, health, mut jump, mut shove, riding, mine, remote, lying) in &mut bodies {
        if venue != ROAD {
            continue;
        }
        // Lying flat already, nobody is run over again; asleep, they are,
        // and woken by it (since 2026-12-13).
        if lying.is_some_and(|lying| lying.kind != Down::Asleep && lying.left > 0.0) {
            continue;
        }
        let now = transform.translation;
        let on = riding.as_ref().is_some_and(|riding| riding.0.is_some());
        let (was, aboard) = stood.get(&body).copied().unwrap_or((now, on));
        here.insert(body, (now, on));
        // Whose it is to say: yours is this device's, always; and in a
        // game it runs itself, everyone's.
        let ours = mine || (!game.online && !remote);
        // Riding one, in it or on its roof, is being carried by it: as
        // they were a frame ago, since in a long frame a bus's floor has
        // whoever its front came to scooped up already.
        if !ours || aboard {
            continue;
        }
        // On a crossing, one of the players was stopped for, not run over
        // (until 2026-12-13: nobody since, `STOPS_AT_CROSSINGS`).
        if seat.0 < ARENA_SEATS && stopped_for(now, STOPS_AT_CROSSINGS).is_some() {
            continue;
        }
        let Some(bus) = buses.iter().find(|bus| bus.now.runs_over(&bus.then, was, now, PLAYER_RADIUS)) else {
            continue;
        };
        // Down on the road where they are, whatever they were at: out of
        // the air, and off whatever a knock was carrying them by.
        let ground = islands
            .get(ROAD)
            .and_then(|map| map.floor(now.xz(), now.y + 1.0))
            .unwrap_or(BUS_ROAD);
        if transform.translation.y != ground {
            transform.translation.y = ground;
        }
        *jump = PlayerJump::default();
        *shove = Shove {
            pinned: true,
            ..default()
        };
        if let Some(mut riding) = riding {
            riding.set_if_neq(Riding(None));
        }
        info!("a bus ran seat {} over at {:.1}", seat.0, now.xz());
        // The plank you were building with is out of your arms; and the
        // splat is heard (Hajun, 2026-12-01: "use splat when u get squashed
        // by bus"), whether the bus has killed you or laid you flat.
        if mine {
            bridging.set_if_neq(bridge::Bridging(false));
            crate::sound::effects::play(&crate::sound::effects::SPLAT);
        }
        if game.online {
            // The server's to take the damage off, and to tell everyone.
            requests.write(NetAsk::RunOver { bus: bus.bus as u8 });
            lay_down(&mut commands, body, lying, Down::RunOver, SQUASH_SECS);
            continue;
        }
        // (Nothing hurts a zombie: one a bus runs over is laid flat, and
        // no more.)
        let dead = health.filter(|_| seat.0 < ARENA_SEATS).and_then(|mut health| {
            let before = health.left;
            let dead = hurt_offline(&mut game, seat.0, now, &mut health, &mut fed);
            spawn_number(&mut commands, now, before - health.left);
            dead
        });
        match dead {
            Some(dead) => {
                shove.pinned = false;
                commands.entity(body).insert(dead);
            }
            None => {
                lay_down(&mut commands, body, lying, Down::RunOver, SQUASH_SECS);
            }
        }
    }
    *stood = here;
}

/// Online, lays flat and stands up everyone else as the server has them
/// (`Flattened`): whoever of the people and the computer's players in
/// your game a bus has run over, each for as long as the server's clock
/// says is left. You are your own device's to lay flat ([`run_over`]);
/// but if the server has you lying there for more than a moment yet and
/// this device does not, having been away when it happened, you lie down
/// for what is left of it.
///
/// Since 2026-12-13 each lies as the kind the server says, slammed and
/// asleep too, which only the server says of you: told so and not so
/// here, you lie down so, whatever is left; so here and told no longer
/// (woken, or up), you get up. A unit (`UnitSeen`) is `units`' to lay.
#[allow(clippy::type_complexity)]
fn follow_flat(
    game: Option<Res<Game>>,
    clock: Res<TownClock>,
    flattened: Query<&Flattened, With<Remote>>,
    mut others: Query<(Entity, &Member, Option<&mut Squashed>, Has<Dead>), (With<Remote>, With<WalkCycle>, Without<Player>, Without<UnitSeen>)>,
    mut me: Query<(Entity, Option<&mut Squashed>, Has<Dead>, Option<&Shove>), With<Player>>,
    mut knocked_awake: Local<Option<f64>>,
    mut commands: Commands,
) {
    let Some(game) = game.filter(|game| game.online && game.playing()) else {
        return;
    };
    let now = clock.now();
    let nobody = Flattened::default();
    let flat = flattened.single().unwrap_or(&nobody);
    let lies = |seat: usize| {
        flat.how(seat)
            .map(|(kind, until)| Squashed {
                left: (until - now) as f32,
                kind,
            })
            .filter(|told| told.left > 0.0)
    };
    for (body, member, squashed, dead) in &mut others {
        let seat = game.seats.iter().position(|seated| seated.id == member.id && member.id != 0);
        let told = seat.and_then(lies).filter(|_| !dead);
        match (told, squashed) {
            (Some(told), Some(mut squashed)) => {
                squashed.set_if_neq(told);
            }
            (Some(told), None) => {
                commands.entity(body).insert(told);
            }
            (None, Some(_)) => {
                commands.entity(body).remove::<Squashed>();
            }
            (None, None) => {}
        }
    }
    let Ok((you, squashed, dead, shove)) = me.single_mut() else {
        return;
    };
    if dead {
        return;
    }
    // Knocked out of your sleep by a blow the server told of (since
    // 2026-12-15, `Shove::woken`), with what it has sent of who lies yet
    // to say you are up: that sleep is over here, and you are not laid
    // down by it again as it comes in late; a sleep that ends at another
    // time is another dart's.
    let told = flat.how(game.me);
    let asleep_until = told.filter(|(kind, _)| *kind == Down::Asleep).map(|(_, until)| until);
    if shove.is_some_and(|shove| shove.woken) && asleep_until.is_some() {
        *knocked_awake = asleep_until;
    } else if asleep_until.is_none() {
        *knocked_awake = None;
    }
    let over = |until: f64| knocked_awake.is_some_and(|woke| (woke - until).abs() < 0.01);
    if asleep_until.is_some_and(over) {
        if let Some(mut squashed) = squashed
            && squashed.left > 0.0
        {
            squashed.left = 0.0;
        }
        return;
    }
    match (lies(game.me), squashed) {
        // Run over, your own device says it first; and only for more than
        // a moment yet, having been away when it happened.
        (Some(told), None) if told.kind == Down::RunOver => {
            if told.left > 1.0 {
                commands.entity(you).insert(told);
            }
        }
        (Some(told), None) => {
            commands.entity(you).insert(told);
        }
        // Run over here, as your device said: so, whatever the server has
        // yet to hear.
        (Some(_), Some(squashed)) if squashed.kind == Down::RunOver => {}
        (Some(told), Some(mut squashed)) => {
            if squashed.kind != told.kind || (squashed.left - told.left).abs() > 0.25 {
                *squashed = told;
            }
        }
        (None, Some(mut squashed)) if squashed.kind != Down::RunOver && squashed.left > 0.0 => {
            squashed.left = 0.0;
        }
        (None, _) => {}
    }
}

/// Keeps everyone lying flat where they lie, and stands them up once
/// their time is: counted down here for you and for everyone this device
/// moves; someone else online is up when the server says ([`follow_flat`]).
/// Nothing a blow would have carried them by is kept for when they are up,
/// and how long they reel from one is counted here, nobody else counting
/// it while they lie. And nobody lies flat out of a fight, or dead.
///
/// Only while Bridge Wars' own game is here (since 2026-11-18), and as it
/// goes, once, everyone stands up: until then whoever lay flat anywhere
/// out of its fight was stood up every frame, which would have undone
/// another game's own use of [`Squashed`].
///
/// Whoever lies down comes down (since 2026-12-13, mine): one this device
/// moves, slammed in a jump or asleep on a plank that went, falls to the
/// floor under it at [`FLAT_FALL`], or on into the void.
///
/// And a sleeper a blow has knocked (since 2026-12-15, Hajun's: "someone
/// hit by sleep dart should be able to be knocked back, groundslam is
/// ok."; [`Shove::woken`]) is up at once, and keeps what the blow carries
/// them by, where anyone else lying lets go of it: so that one asleep by
/// the edge goes off it. Asleep and held by no trap, a blow may so knock
/// them ([`Shove::asleep`], kept here).
#[allow(clippy::type_complexity)]
fn lie(
    time: Res<Time>,
    game: Option<Res<Game>>,
    islands: Res<Islands>,
    mut had: Local<bool>,
    mut bodies: Query<(
        Entity,
        &mut Squashed,
        &Venue,
        Option<&mut Shove>,
        Option<&mut PlayerJump>,
        Has<Dead>,
        Has<Remote>,
        Has<Intent>,
        &mut Transform,
        Has<UnitSeen>,
        Has<crate::Snared>,
    )>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let playing = match game.as_deref() {
        Some(game) => {
            *had = true;
            game.playing()
        }
        // The frame it goes, everyone up, once.
        None if std::mem::take(&mut *had) => false,
        None => return,
    };
    for (body, mut squashed, &venue, shove, jump, dead, remote, walked, mut place, unit, held) in &mut bodies {
        // (A unit lies and gets up as its game has it, `units::follow`,
        // online and off.)
        let remote = remote || unit;
        // Knocked out of its sleep (since 2026-12-15): up, as it flies.
        let woken = shove.as_ref().is_some_and(|shove| shove.woken);
        let mut up = !playing || !venue.is_arena() || dead || woken;
        if !remote {
            squashed.left -= dt;
            up |= squashed.left <= 0.0;
        }
        if !remote && !up {
            let at = place.translation;
            let floor = islands.get(venue).and_then(|map| map.floor(at.xz(), at.y + 0.5)).unwrap_or(f32::NEG_INFINITY);
            if at.y > floor {
                place.translation.y = (at.y - FLAT_FALL * dt).max(floor);
            }
        }
        if let Some(mut shove) = shove {
            if !woken && shove.across != Vec2::ZERO {
                shove.across = Vec2::ZERO;
            }
            // (One of the computer's players' is counted with its brain,
            // `drive_bots`.)
            if walked && shove.hurt > 0.0 {
                shove.hurt = (shove.hurt - dt).max(0.0);
            }
            if shove.pinned == up {
                shove.pinned = !up;
            }
            let asleep = !up && squashed.kind == Down::Asleep && !held;
            if shove.asleep != asleep {
                shove.asleep = asleep;
            }
            if shove.woken {
                shove.woken = false;
            }
        }
        if !woken
            && let Some(mut jump) = jump
            && jump.velocity_y != 0.0
        {
            jump.velocity_y = 0.0;
        }
        if up {
            commands.entity(body).remove::<Squashed>();
        }
    }
}

/// Lays the model of everyone lying flat down on its face where they are,
/// squashed, and stands it up again as they get up: turned forward onto
/// its front about their feet, put back by half its height so that its
/// middle lies where they stood, and up by what keeps the front of it out
/// of the road (`crate::FLAT_SQUASH` and the rest). Their limbs are
/// spread by `animate_walk` (`crate::squash_offset`). Written once as
/// they go down and once as they get up.
///
/// Asleep (since 2026-12-13), it lies on its back, unsquashed
/// ([`SLEEP_LIFT`], [`SLEEP_BACK`]); laid one way and now another, it is
/// stood up and laid again.
#[allow(clippy::type_complexity)]
fn lay_out(
    flat: Query<(Entity, &Children, &Squashed, Option<&Laid>)>,
    up: Query<(Entity, &Laid), Without<Squashed>>,
    children: Query<&Children>,
    bones: Query<(), With<WalkBone>>,
    mut models: Query<&mut Transform>,
    mut commands: Commands,
) {
    for (body, parts, squashed, laid) in &flat {
        let was = match laid {
            Some(laid) if laid.kind == squashed.kind => continue,
            Some(laid) => Some(laid.rest),
            None => None,
        };
        // Its model is the part of it its limbs are under.
        let Some(model) = parts
            .iter()
            .find(|&part| children.iter_descendants(part).any(|under| bones.contains(under)))
        else {
            continue;
        };
        let Ok(mut place) = models.get_mut(model) else {
            continue;
        };
        let rest = was.unwrap_or(*place);
        // In the body's own space it faces -Z with +Y up: onto its face
        // is a quarter turn forward about its side to side axis, and onto
        // its back a quarter turn the other way.
        *place = if squashed.kind == Down::Asleep {
            let back = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            Transform {
                translation: Vec3::new(0.0, SLEEP_LIFT, SLEEP_BACK) + back * rest.translation,
                rotation: back * rest.rotation,
                scale: rest.scale,
            }
        } else {
            let down = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
            Transform {
                translation: Vec3::new(0.0, FLAT_LIFT, FLAT_BACK) + down * (rest.translation * FLAT_SQUASH),
                rotation: down * rest.rotation,
                scale: rest.scale * FLAT_SQUASH,
            }
        };
        commands.entity(body).insert(Laid {
            model,
            rest,
            kind: squashed.kind,
        });
    }
    for (body, laid) in &up {
        if let Ok(mut place) = models.get_mut(laid.model) {
            *place = laid.rest;
        }
        commands.entity(body).remove::<Laid>();
    }
}

/// Where, in the world, the end of someone lying flat that is furthest up
/// the screen is, just over the road: their head, their feet or a hand,
/// as they lie, the camera being turned as `eye` is. What is written over
/// them stands over this, their name and bar among it ([`place_tags`]):
/// over where their head was when they stood, it would be off to one
/// side of them as they lie.
pub(super) fn far_end(body: &Transform, eye: Quat) -> Vec3 {
    // Which way across the ground is up the screen.
    let up = (eye * Vec3::Y).with_y(0.0).normalize_or(Vec3::NEG_Z);
    let facing = (body.rotation * Vec3::NEG_Z).with_y(0.0).normalize_or(Vec3::NEG_Z);
    // (A giant's twice as far, lying as big as it stands: since
    // 2026-12-13, the Giant Potion, which grows the body's own scale.)
    let reach = (FLAT_ACROSS + (FLAT_ALONG - FLAT_ACROSS) * facing.dot(up).abs()) * body.scale.x;
    body.translation + up * reach + Vec3::Y * 0.2
}

/// What is written over someone with `left` seconds still to lie: the
/// whole seconds, counted down from ten, "10s" to "1s".
fn seconds_left(left: f32) -> String {
    format!("{}s", left.max(0.0).ceil().max(1.0) as u32)
}

/// Writes the seconds left over everyone lying flat, you among them, each
/// laid out once and moved over its body without being laid out again, as
/// a name over a head is; over the name and the bar of anyone else, and
/// just over you, who have neither.
#[allow(clippy::type_complexity)]
fn count_down(
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    windows: Query<&Window>,
    flat: Query<(Entity, &Transform, &Squashed, &Venue, Has<Player>, Has<Dead>), Without<ThirdPersonCamera>>,
    here: Query<&Venue, With<Player>>,
    mut clocks: Query<(Entity, &FlatClock, &mut Text, &mut Visibility, &mut UiTransform, &ComputedNode)>,
    mut commands: Commands,
) {
    for (body, _, squashed, ..) in &flat {
        // Asleep, no seconds (since 2026-12-13: what is over a sleeper is
        // the dart's).
        if squashed.kind != Down::Asleep && !clocks.iter().any(|(_, of, ..)| of.0 == body) {
            commands.spawn((
                InArena,
                FlatClock(body),
                Name::new("Seconds left lying flat"),
                hud::words(String::new(), CLOCK_TEXT, ui().colours.arena.squashed),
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
    let turned = eye.rotation;
    let eye = GlobalTransform::from(*eye);
    let in_arena = here.single().is_ok_and(|venue| venue.is_arena());
    let vmin = window.width().min(window.height()) / 100.0;
    for (clock, of, mut text, mut shown, mut place, node) in &mut clocks {
        let Ok((_, body, squashed, &venue, mine, dead)) = flat.get(of.0) else {
            commands.entity(clock).despawn();
            continue;
        };
        // Over the end of them that is furthest up the screen, as they
        // lie; and over the name and bar of anyone who has those, which
        // stand there too.
        let point = (in_arena && venue.is_arena() && !dead && squashed.kind != Down::Asleep)
            .then(|| camera.world_to_viewport(&eye, far_end(body, turned)).ok())
            .flatten()
            .filter(|point| on_screen(window, *point));
        let Some(end) = point else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let said = seconds_left(squashed.left);
        if text.0 != said {
            text.0 = said;
        }
        let foot = end.y - (CLOCK_GAP + if mine { 0.0 } else { TAG_TALL }) * vmin;
        let size = node.size() * node.inverse_scale_factor();
        place.set_if_neq(UiTransform {
            translation: Val2::px(end.x - size.x * 0.5, foot - size.y),
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        });
        shown.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seconds_left_are_whole_and_count_down_from_ten_to_one() {
        assert_eq!(seconds_left(SQUASH_SECS), "10s");
        assert_eq!(seconds_left(9.99), "10s");
        assert_eq!(seconds_left(9.0), "9s");
        assert_eq!(seconds_left(0.4), "1s");
        // Never nothing, in the frame before they are up.
        assert_eq!(seconds_left(0.0), "1s");
        assert_eq!(seconds_left(-0.1), "1s");
    }

    #[test]
    fn a_sleeper_hurt_anywhere_in_a_frame_is_woken_and_one_healed_sleeps_on() {
        let mut world = World::new();
        world.insert_resource(crate::arena::tests::a_game());
        // (One system run frame after frame, keeping what it saw.)
        let wake = world.register_system(wake);
        let asleep = || {
            (
                Health {
                    left: 100.0,
                    full: 150.0,
                    since_hit: 6.0,
                    room: 150.0,
                    spared: false,
                },
                Squashed {
                    left: 5.0,
                    kind: Down::Asleep,
                },
            )
        };
        let hit = world.spawn(asleep()).id();
        let healed = world.spawn(asleep()).id();
        let frame = |world: &mut World| world.run_system(wake).expect("it runs");
        let left = |world: &World, body: Entity| world.get::<Squashed>(body).expect("lying").left;
        frame(&mut world);
        assert_eq!((left(&world, hit), left(&world, healed)), (5.0, 5.0), "nobody hurt");
        // A blow after `wake` in a frame, and then `regen` counting the
        // frame's time since it: seen the next frame all the same.
        {
            let mut health = world.get_mut::<Health>(hit).expect("a body");
            health.take(12.0);
            health.since_hit += 1.0 / 60.0;
        }
        // Healed (a heal pool, a potion): no blow.
        world.get_mut::<Health>(healed).expect("a body").mend(4.0);
        frame(&mut world);
        assert_eq!(left(&world, hit), 0.0, "woken");
        assert_eq!(left(&world, healed), 5.0, "sleeps on");
        // Laid asleep again, unhurt since: asleep.
        world.get_mut::<Squashed>(hit).expect("lying").left = 5.0;
        frame(&mut world);
        assert_eq!(left(&world, hit), 5.0);
    }

    /// Since 2026-12-15 (Hajun: "someone hit by sleep dart should be able
    /// to be knocked back, groundslam is ok."): asleep and held by no trap,
    /// a body is one a blow may knock ([`Shove::asleep`]); knocked, it is
    /// up at once and carried by the blow; slammed, or asleep in a trap,
    /// it is hit where it lies and carried by nothing.
    #[test]
    fn a_sleeper_knocked_is_up_and_carried_and_one_slammed_or_held_is_not() {
        let mut world = World::new();
        world.insert_resource(crate::arena::tests::a_game());
        world.init_resource::<Time>();
        world.init_resource::<Islands>();
        let lie = world.register_system(lie);
        let body = |world: &mut World, kind: Down| {
            world
                .spawn((
                    Squashed { left: 5.0, kind },
                    Venue::Arena(ArenaMap::Town),
                    Shove::default(),
                    PlayerJump::default(),
                    Intent::default(),
                    Transform::default(),
                ))
                .id()
        };
        let asleep = body(&mut world, Down::Asleep);
        let slammed = body(&mut world, Down::Slammed);
        let held = body(&mut world, Down::Asleep);
        world.entity_mut(held).insert(crate::Snared { at: Vec3::ZERO, left: 5.0 });
        let frame = |world: &mut World| {
            world.run_system(lie).expect("it runs");
            world.flush();
        };
        frame(&mut world);
        let shove = |world: &World, body: Entity| {
            let shove = world.get::<Shove>(body).expect("a body");
            (shove.pinned, shove.asleep, shove.woken, shove.across)
        };
        assert!(matches!(shove(&world, asleep), (true, true, ..)));
        assert!(matches!(shove(&world, slammed), (true, false, ..)));
        assert!(matches!(shove(&world, held), (true, false, ..)), "held by a trap, knocked nowhere");
        // A punch on each.
        let mut bodies = world.query::<(&mut Shove, &mut PlayerJump)>();
        for body in [asleep, slammed, held] {
            let (mut shove, mut jump) = bodies.get_mut(&mut world, body).expect("a body");
            assert!(shove.knock(&mut jump, Vec2::ZERO, Vec2::X, true), "it lands");
        }
        frame(&mut world);
        let rise = |world: &World, body: Entity| world.get::<PlayerJump>(body).expect("a body").velocity_y;
        let knocked = roundtown_net::bridge_wars::black::dart::SLEEPERS_KNOCKED;
        assert_eq!(world.get::<Squashed>(asleep).is_none(), knocked, "up as it flies");
        assert_eq!(shove(&world, asleep).3.x > 0.0, knocked, "carried away from the blow");
        assert_eq!(rise(&world, asleep) > 0.0, knocked, "and up");
        assert!(!shove(&world, asleep).2, "said once");
        for body in [slammed, held] {
            assert!(world.get::<Squashed>(body).is_some(), "still down");
            assert_eq!(shove(&world, body).3, Vec2::ZERO);
            assert_eq!(rise(&world, body), 0.0);
        }
    }
}
