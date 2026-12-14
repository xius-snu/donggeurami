//! An EMP in a game of Bridge Wars on this device (since 2026-12-13;
//! Hajun's sheet: "on tap, a faint purpleish 12m radius circle around you
//! forms that everyone can see for 8 seconds, and every enemy sentry,
//! anchor lasers, traps, blindtraps that ever get inside the emp radius are
//! disabled until the 8 second timer is up + 5 more second").
//!
//! **Offline** this device runs the game, and the EMP in it, as the server
//! does online (`server/src/arena/black/emp.rs`), by the same rules
//! (`roundtown_net::bridge_wars::black::emp`): yours (`arena::use_things`)
//! and the computer's players' (`arena::drive_bots`, `Order::black`) come
//! here as a `black::BlackUsed` with `Use::Emp`, once `black::may_use` has
//! allowed it ([`used`]); refused here too, as the server refuses it, for
//! whoever is dead or lying down. Pressed, a ring rides its presser
//! ([`Offline`]), what of another team it reaches is switched off in the
//! game's own `jams` at once and every frame of the ring's time after
//! ([`step_offline`]), and one is spent.
//!
//! **Either way** ([`see`]), what there is to draw is said to
//! `crate::black::emp` as its `Seen`: each ring round where its presser's
//! body is on this device (online the rings the server sends, `EmpRings`,
//! offline this device's own), and each sentry, trap and anchor's laser
//! that is off (the game's `jams`, which online follow the server's
//! `Jammed`), with where its "X" lies.

use bevy::prelude::*;
use bevy_replicon::prelude::Remote;
use roundtown_net::bridge_wars::black::emp::{EmpRings, Emps, Pulse, Things};
use roundtown_net::bridge_wars::jams::Jam;
use roundtown_net::{ARENA_TEAMS, Member, Use, Utility};

use super::super::{Game, offline_fight};
use super::BlackUsed;
use crate::black::emp::{OFF_OVER_ANCHOR, OFF_OVER_SENTRY, OFF_OVER_SNARE, Seen};
use crate::clock::TownClock;
use crate::{Dead, Player, Squashed, WalkCycle};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Offline>().add_systems(
        Update,
        (used, step_offline, see.in_set(crate::black::emp::Said))
            .chain()
            .after(crate::move_bodies)
            .before(super::super::reap),
    );
}

/// The rings of the game this device runs, offline: of which game, and the
/// rings round anyone in it now. Online the server's, and none here.
#[derive(Resource, Default)]
pub(in crate::arena) struct Offline {
    game: u32,
    emps: Emps,
}

impl Offline {
    /// The rings round anyone in game `game` at `now`, by the town's
    /// clock, as its computer's players see them (`bots::View::pulses`,
    /// the `bots` lane's, 2026-12-14, as the server's `Game::pulses_seen`):
    /// whose each is, by seat, and how many seconds it still lasts. None
    /// of another game's.
    pub(in crate::arena) fn seen_by_bots(&self, game: u32, now: f64) -> Vec<roundtown_net::bots::Pulse> {
        if self.game != game {
            return Vec::new();
        }
        self.emps
            .pulses()
            .iter()
            .filter(|pulse| pulse.lasts(now))
            .map(|pulse| roundtown_net::bots::Pulse {
                seat: pulse.seat,
                left: (pulse.since + f64::from(roundtown_net::bridge_wars::black::emp::EMP_SECS) - now) as f32,
            })
            .collect()
    }
}

/// The bodies everyone in a game is drawn as here, to find a seat's by.
type Bodies<'w, 's> = Query<'w, 's, (&'static Transform, Option<&'static Member>, Has<Player>, Has<Dead>, Option<&'static Squashed>), With<WalkCycle>>;

/// Where the body of whoever is in `seat` stands on this device, if it is
/// up and alive: offline the game's own body for the seat; online yours,
/// or the one the server sends with their `Member`. `lying` too, for a
/// press: alive but lying down is not up then.
fn body_of(game: &Game, seat: usize, bodies: &Bodies, lying: bool) -> Option<Vec3> {
    let up = |dead: bool, squashed: Option<&Squashed>| !dead && !(lying && squashed.is_some_and(|squashed| squashed.left > 0.0));
    if !game.online {
        let entity = game.bodies.get(seat).copied().flatten()?;
        let (at, _, _, dead, squashed) = bodies.get(entity).ok()?;
        return up(dead, squashed).then_some(at.translation);
    }
    if seat == game.me {
        return bodies.iter().find(|(_, _, me, ..)| *me).and_then(|(at, _, _, dead, squashed)| up(dead, squashed).then_some(at.translation));
    }
    let id = game.seats.get(seat)?.id;
    bodies
        .iter()
        .find(|(_, member, me, ..)| !*me && member.is_some_and(|member| member.id == id && id != 0))
        .and_then(|(at, _, _, dead, squashed)| up(dead, squashed).then_some(at.translation))
}

/// Sweeps the rings of the game this device runs at `now`: where each
/// presser is, alive, and what of the game a ring can switch off.
fn sweep(game: &mut Game, emps: &mut Emps, now: f64, bodies: &Bodies) {
    let at: Vec<Option<Vec3>> = (0..game.seats.len())
        .map(|seat| if game.out.get(seat).copied().unwrap_or(false) { None } else { body_of(game, seat, bodies, false) })
        .collect();
    let layout = game.layout();
    let game = &mut *game;
    let things = Things {
        layout,
        sentries: &game.sentries,
        snares: &game.snares,
        anchors: &game.anchors,
    };
    emps.sweep(now, &|seat| at.get(seat).copied().flatten(), &things, &mut game.jams);
}

/// Each EMP pressed in this device's own game, by whoever is in `seat`:
/// refused, nothing spent, for whoever is dead or lying down (the server's
/// `use_black` refuses both; `black::may_use` here asks neither); and
/// otherwise a ring round them from now, what of another team it reaches
/// off at once, and one spent.
fn used(
    mut used: MessageReader<BlackUsed>,
    game: Option<ResMut<Game>>,
    town: Res<TownClock>,
    mut offline: ResMut<Offline>,
    bodies: Bodies,
) {
    let Some(mut game) = game else {
        used.clear();
        return;
    };
    for BlackUsed { seat, at, used } in used.read().copied() {
        let Use::Emp = used else {
            continue;
        };
        if game.online || !game.playing() || body_of(&game, seat, &bodies, true).is_none() {
            debug!("an EMP of seat {seat} at {at:.1} refused");
            continue;
        }
        let now = town.now();
        if offline.game != game.id {
            *offline = Offline { game: game.id, emps: Emps::default() };
        }
        offline.emps.press(seat, now);
        game.jams.tick(now);
        sweep(&mut game, &mut offline.emps, now, &bodies);
        game.outfits.spend(seat, Utility::Emp);
    }
}

/// A frame of the fight in the game this device runs, for its EMPs: each
/// ring swept round where its presser is now, and gone at its time or
/// with them; and none left over from a game gone or another.
fn step_offline(game: Option<ResMut<Game>>, town: Res<TownClock>, mut offline: ResMut<Offline>, bodies: Bodies) {
    if !offline_fight(&game) {
        if !offline.emps.pulses().is_empty() {
            offline.emps = Emps::default();
        }
        return;
    }
    let mut game = game.expect("checked");
    if offline.game != game.id {
        *offline = Offline { game: game.id, emps: Emps::default() };
    }
    if offline.emps.pulses().is_empty() {
        return;
    }
    let offline = &mut *offline;
    sweep(&mut game, &mut offline.emps, town.now(), &bodies);
}

/// Says what of the EMPs is to be drawn now (`black::emp::Seen`), online
/// and offline: the rings that last, round their pressers' bodies here;
/// and over each sentry, trap and anchor's laser that is off, its "X".
/// Written only as it changes.
#[allow(clippy::too_many_arguments)]
fn see(
    game: Option<Res<Game>>,
    town: Res<TownClock>,
    offline: Res<Offline>,
    told: Query<&EmpRings, With<Remote>>,
    sentries: Query<&roundtown_net::Sentry, With<Remote>>,
    snares: Query<&roundtown_net::Snare, With<Remote>>,
    bodies: Bodies,
    mut seen: ResMut<Seen>,
) {
    let Some(game) = game.filter(|game| game.playing()) else {
        if *seen != Seen::default() {
            *seen = Seen::default();
        }
        return;
    };
    let now = town.now();
    let pulses: Vec<Pulse> = if game.online {
        told.iter().flat_map(|rings| rings.0.iter().copied()).collect()
    } else if offline.game == game.id {
        offline.emps.pulses().to_vec()
    } else {
        Vec::new()
    };
    let rings: Vec<(u8, Vec3)> = pulses
        .iter()
        .filter(|pulse| pulse.lasts(now))
        .filter_map(|pulse| body_of(&game, usize::from(pulse.seat), &bodies, false).map(|at| (pulse.seat, at)))
        .collect();
    let jams = &game.jams;
    let mut off: Vec<(Jam, Vec3)> = Vec::new();
    let mut traps_off: Vec<u32> = Vec::new();
    if game.online {
        for sentry in &sentries {
            if jams.sentry_off(sentry.id) {
                off.push((Jam::Sentry(sentry.id), Vec3::new(sentry.to_x, sentry.to_y + OFF_OVER_SENTRY, sentry.to_z)));
            }
        }
        for snare in &snares {
            if jams.snare_off(snare.id) {
                off.push((Jam::Snare(snare.id), Vec3::new(snare.to_x, snare.to_y + OFF_OVER_SNARE, snare.to_z)));
                traps_off.push(snare.id);
            }
        }
    } else {
        for placed in game.sentries.placed() {
            if jams.sentry_off(placed.id) {
                off.push((Jam::Sentry(placed.id), placed.at() + Vec3::Y * OFF_OVER_SENTRY));
            }
        }
        for laid in game.snares.laid() {
            if laid.lying() && jams.snare_off(laid.id) {
                off.push((Jam::Snare(laid.id), laid.at() + Vec3::Y * OFF_OVER_SNARE));
                traps_off.push(laid.id);
            }
        }
    }
    let layout = game.layout();
    // An anchor's "X" only once its team has the laser: one reached before
    // it is bought is off all the same, and shows it as it is bought (the
    // checker's, 2026-12-14).
    for team in 0..ARENA_TEAMS {
        if game.anchors[team] > 0.0 && game.outfits.teams[team].laser > 0 && jams.laser_off(team as u8) {
            let anchor = layout.anchors[team];
            off.push((Jam::Laser(team as u8), Vec3::new(anchor.x, OFF_OVER_ANCHOR, anchor.y)));
        }
    }
    traps_off.sort_unstable();
    let now_seen = Seen {
        venue: Some(game.venue()),
        rings,
        off,
        traps_off,
    };
    if *seen != now_seen {
        *seen = now_seen;
    }
}
