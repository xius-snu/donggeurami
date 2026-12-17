//! Playing online: the server in Seoul (`MULTIPLAYER.md`), reached in the
//! background while the town is already there to play in.
//!
//! The app never waits for the network. It opens on the town as it always
//! has, with seven AIs; this connects meanwhile, and once the server has let
//! you in, whoever else is in your channel of the town walks into it, and one
//! of the AIs leaves for each of them (`lobby::fill_the_town`). With no
//! server to be had — no signal, the server down — it is the town as it was
//! offline, and this keeps trying, less and less often.
//!
//! What goes over the network is in `roundtown_net`. What this does with it:
//!
//! * **Your own body** is moved here, at once, as it always was. Where it is
//!   goes to the server 15 times a second while it moves, and not at all
//!   while you stand still ([`tell_where_i_am`]). The server only ever moves
//!   it to put you somewhere else, like going home ([`hear`]).
//! * **Everyone else** comes as an entity of replicon's, which is given a body
//!   like any other (`lobby::dress`) and drawn where the server says they
//!   are, two updates behind, smoothed between them ([`smooth`]): updates
//!   come 15 times a second, and the screen is drawn 120 times.
//! * **Riding one of the town's cars** (`car`), two buses, where you are goes
//!   as a place on the car, in its own space ([`Spot::aboard`]), and someone
//!   riding it is drawn on the car as it is here and now: where they were on
//!   it two updates ago, with the car where it is ([`drawn`]). The cars go by
//!   the town's clock on every device, so they are in the same place on all
//!   of them, and a rider is never seen beside one, nor left behind it by the
//!   time an update takes.
//! * **The town's clock** (`clock`) is the server's: it is asked what time it
//!   is a few times as the device comes online and once a minute after
//!   ([`ask_the_time`]), and the quickest answer sets the clock
//!   ([`hear_the_time`]). The cars, the fountain's jet and the day go by it.
//! * **Going home and back** asks the server ([`Ask::Travel`]), which seats you
//!   and says where you arrive.
//!
//! When the app goes to the background the connection is closed, and when it
//! comes back it is made again: a phone can take back a sleeping app's
//! sockets, and the server would only time it out.
//!
//! On desktop `RT_SERVER` says which server instead: an address, a list of
//! them separated by commas, or `off` to stay offline.

use std::collections::VecDeque;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::SystemTime;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::AppLifecycle;
use bevy_replicon::prelude::*;
use bevy_replicon_renet::netcode::{
    ClientAuthentication, ConnectToken, NetcodeClientTransport, NetcodeErrorEvent,
    generate_random_bytes,
};
use bevy_replicon_renet::renet::ConnectionConfig;
use bevy_replicon_renet::{RenetChannelsExt, RenetClient, RepliconRenetPlugins};
use roundtown_net::{Ask, Member, Moved, PROTOCOL_ID, Spot, TICK_HZ, Tell, TheTime, Venue, WhatTime};

use crate::arena::OfflineArena;
use crate::builder::OfflineGame;
use crate::car::{self, Place};
use crate::clock::TownClock;
use crate::lobby::{self, Balance, Seat, Whereabouts};
use crate::signup::Profile;
use crate::table::AtTable;
use crate::{Frozen, Hit, OrbitCamera, Player, PlayerJump, Riding};

/// Where the server is: the Vultr VM in Seoul, over IPv6 first and then IPv4
/// (`MULTIPLAYER.md`, phase 1). A phone on a network with only IPv6 — Apple
/// tests every app on one — reaches it over the first; one with no IPv6, or a
/// broken one, gives up on it in [`TRY_FIRST`] seconds and uses the second.
const SERVERS: &[&str] = &[
    "[2401:c080:1c02:dd6:5400:6ff:fed3:eff6]:443",
    "141.164.62.193:443",
];

/// How long to wait for the first address to answer before trying the next,
/// and for the last, in seconds. An answer comes in a round trip, about 10 ms
/// in Korea; these only wait out an address that never will.
const TRY_FIRST: f64 = 3.0;
const TRY_LAST: f64 = 6.0;
/// How long to wait for the login to answer, in seconds: to reach it, and
/// for what it says (`login`).
const LOGIN_WAIT: f64 = 12.0;

/// How long to wait before trying again after every address failed, at
/// first, and at most, in seconds: doubling each time in between.
const REST_MIN: f64 = 4.0;
const REST_MAX: f64 = 60.0;

/// How far behind the server's latest the others are drawn, in seconds: two
/// of its updates, so that there is nearly always one on either side of the
/// moment drawn to smooth between.
pub(crate) const BEHIND: f64 = 2.0 / TICK_HZ;

/// How long someone is carried on the way they were going when their next
/// update is late, in seconds, before they are held where they last were.
const CARRY_ON: f64 = 0.1;

/// How far apart two updates can be, in metres, and still be a walk between
/// them rather than a jump to the second: further than anyone runs between
/// two of them.
const LEAP: f32 = 3.0;

/// How long between two updates someone is taken to have been going all the
/// while, at the most, in seconds ([`leaps`]): three of the server's, the
/// one that came and two that did not, or came together.
const LEAP_OVER: f64 = 3.0 / TICK_HZ;

/// Whether an update takes someone somewhere they were put rather than
/// went: `apart` metres from where their last had them, `between` seconds
/// before it. Further than a walk ([`LEAP`]), and further than the fastest
/// the server lets a body go would have taken them in that time
/// (`cars::MOST_SPEED`, the car anyone drives, boosted), which is as far as
/// one in their car goes whenever an update of theirs misses the server's
/// tick and two come in the next (since 2026-11-21, when the car began to
/// be drawn for everyone else, `drive`: until then anything past [`LEAP`]
/// was a leap, and a boosted car, 2 m an update, was put 4 m on and held
/// there each time).
fn leaps(apart: f32, between: f64) -> bool {
    apart > LEAP.max(roundtown_net::cars::MOST_SPEED * between.clamp(0.0, LEAP_OVER) as f32)
}

/// How fast the estimate of the server's clock drifts back, in seconds a
/// second, so that a route that has got slower is noticed within seconds.
const CLOCK_DRIFT: f64 = 0.01;

/// How many times the server is asked what time it is as the device comes
/// online, and how far apart, in seconds: the quickest answer sets the town's
/// clock (`clock`). An answer waits for the next look at what has come in, on
/// the server and here, and the wait puts the clock out by half of it; of
/// eight, the quickest has waited least. On this PC, with the server on it,
/// the clock was set to within 8 ms.
const FIRST_ASKS: u32 = 8;
const FIRST_APART: f64 = 0.1;
/// How often it is asked after that, in seconds, to keep the town's clock to
/// the server's as this device's own runs fast or slow: by a few
/// milliseconds a minute at the most.
const ASK_EVERY: f64 = 60.0;

/// The file who this device is lives in, beside the town save.
const DEVICE_FILE: &str = "device.id";

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins((RepliconPlugins, RepliconRenetPlugins));
    roundtown_net::protocol(app);
    app.insert_resource(Link::new())
        .init_resource::<Online>()
        .init_resource::<Clock>()
        .add_observer(transport_failed)
        .add_observer(outdated)
        .add_systems(
            PreUpdate,
            (hear_the_time, dress_newcomers, track_cars, redress, hear_spots, hear)
                .chain()
                .after(ClientSystems::Receive),
        )
        .add_systems(
            Update,
            (
                (lifecycle, link, send_profile).chain(),
                smooth.before(crate::move_bodies),
                tell_where_i_am.after(crate::move_bodies),
                // A swing is told before whatever it landed on: here, and
                // by whatever of a game's tells of a blow (`SwingsTold`).
                (
                    relay_swings.in_set(SwingsTold).after(crate::start_punch).before(crate::move_bodies),
                    relay_hits,
                )
                    .chain(),
            ),
        )
        .add_systems(PostUpdate, ask_the_time.before(ClientSystems::Send));
}

/// Whether this device is playing online: let in by the server, which has said
/// who you are.
#[derive(Resource, Default)]
pub(crate) struct Online {
    me: Option<Member>,
    /// How many times the server has moved you, as of now: sent with every
    /// move, so that the server can tell a move from before it moved you.
    arrival: u8,
    /// The island the server last put you on. Your moves are sent only while
    /// you are where it thinks you are.
    venue: Option<Venue>,
}

impl Online {
    pub(crate) fn is(&self) -> bool {
        self.me.is_some()
    }
}

impl Online {
    /// Whether the server has put you somewhere other than the town: back
    /// in the game of Bridge Wars your seat waited in, say. The opening's
    /// cover does not wait to hear of a town you are not in (`intro`).
    pub(crate) fn elsewhere(&self) -> bool {
        self.venue.is_some_and(|venue| venue != Venue::Town)
    }

    /// Who you are online, while you are.
    #[allow(dead_code)]
    pub(crate) fn me(&self) -> Option<&Member> {
        self.me.as_ref()
    }

    /// Let in as `me`, as the server would have it, for the tests of what
    /// goes otherwise online (`table`, `friends`).
    #[cfg(test)]
    pub(crate) fn for_tests(me: Member) -> Self {
        Self {
            me: Some(me),
            ..default()
        }
    }
}

/// The connection to the server, and what it is doing.
#[derive(Resource)]
pub(crate) struct Link {
    servers: Vec<SocketAddr>,
    /// Who this device is, to the server: the same from one run to the next.
    device: [u8; 16],
    state: LinkState,
    /// How long to rest after the next failure.
    rest: f64,
    /// Getting in by the login, with a token, rather than saying who you are.
    secure: bool,
    /// The login's answer, while it is being asked.
    answer: Option<Mutex<Receiver<Answer>>>,
    /// The address the connection came up on, last.
    linked_to: Option<SocketAddr>,
    /// To be connected again from the start, as someone new.
    again: bool,
    /// The plot of the town the server last stood you by since the app was
    /// opened ([`Tell::Arrive`] on the town), whatever has become of the
    /// connection since; none until it has stood you anywhere. Said with
    /// every hello ([`Ask::Hello`]): with none, where you stand is only
    /// where this device guessed your plot to be (`land::thrown`), and the
    /// server stands you by the plot you have; with one, it leaves you
    /// where you are while that plot is yours still.
    plot: Option<u8>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum LinkState {
    /// Not trying: there is no server to try.
    Off,
    /// The app is in the background.
    Asleep,
    /// The server is newer than this app, which has to be updated to play
    /// online.
    Outdated,
    /// Waiting to try again until this time, in real seconds.
    Resting { until: f64 },
    /// Asking the login for a token for the server's `nth` address, since
    /// then.
    Asking { nth: usize, since: f64 },
    /// Trying the server's `nth` address, since then.
    Trying { nth: usize, since: f64 },
    /// Connected.
    Linked,
}

/// What the login answered.
type Answer = Result<ConnectToken, String>;

impl Link {
    fn new() -> Self {
        let desktop = cfg!(not(any(target_os = "android", target_os = "ios")));
        let configured = std::env::var("RT_SERVER").ok().filter(|_| desktop);
        let servers: Vec<SocketAddr> = match configured.as_deref() {
            Some("off") => Vec::new(),
            Some(list) => list
                .split(',')
                .filter_map(|address| address.trim().parse().ok())
                .collect(),
            None => SERVERS.iter().filter_map(|address| address.parse().ok()).collect(),
        };
        // Saying who you are without the login, for trying a server out on
        // this machine: only a debug build on desktop, never a store's.
        let secure = !(desktop
            && cfg!(debug_assertions)
            && std::env::var_os("RT_UNSECURE").is_some());
        Self {
            state: if servers.is_empty() {
                LinkState::Off
            } else {
                LinkState::Resting { until: 0.0 }
            },
            servers,
            device: device(),
            rest: REST_MIN,
            secure,
            answer: None,
            linked_to: None,
            again: false,
            plot: None,
        }
    }

    /// Asks the login to delete this device's account and everything kept
    /// about it, on a thread of its own: the answer comes on what this
    /// returns. Only while connected through the login.
    pub(crate) fn delete_account(&self) -> Option<Receiver<Result<(), String>>> {
        let server = self.linked_to.filter(|_| self.secure && self.state == LinkState::Linked)?;
        let device = self.device;
        let (answer, answered) = channel();
        std::thread::Builder::new()
            .name("delete".into())
            .spawn(move || {
                let _ = answer.send(crate::login::delete(server, device));
            })
            .ok()?;
        Some(answered)
    }

    /// Whether the server may yet say what the town is: it is being tried
    /// for the first time, or it is connected. Not with no server to try,
    /// with one newer than this app, in the background, nor once every
    /// address has failed and it rests before trying again: the opening's
    /// cover waits for the server only while this is so (`intro`, since
    /// 2026-11-24).
    pub(crate) fn hopeful(&self) -> bool {
        match self.state {
            LinkState::Off | LinkState::Asleep | LinkState::Outdated => false,
            // Not begun yet, as the app opens: about to.
            LinkState::Resting { until } => until <= 0.0,
            LinkState::Asking { .. } | LinkState::Trying { .. } | LinkState::Linked => true,
        }
    }

    /// The account is gone: this device forgets its secret, makes up a new
    /// one, and connects again as someone new.
    pub(crate) fn start_over(&mut self) {
        if let Some(path) = crate::map::data_file(DEVICE_FILE) {
            let _ = std::fs::remove_file(path);
        }
        self.device = device();
        self.again = true;
        // Someone new has been stood nowhere yet.
        self.plot = None;
    }
}

/// Who this device is: sixteen random bytes made up the first time it ran,
/// kept with the town save. They are the secret its account is found by, so
/// they come from the system's own randomness, and they are never shown to
/// anyone. Without anywhere to keep them, made up afresh each run.
fn device() -> [u8; 16] {
    let path = crate::map::data_file(DEVICE_FILE);
    let parse = |text: &str| -> Option<[u8; 16]> {
        let text = text.trim();
        (text.len() == 32).then_some(())?;
        let mut device = [0; 16];
        for (n, byte) in device.iter_mut().enumerate() {
            *byte = u8::from_str_radix(text.get(n * 2..n * 2 + 2)?, 16).ok()?;
        }
        Some(device)
    };
    if let Some(device) = path
        .as_deref()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| parse(&text))
    {
        return device;
    }
    let device: [u8; 16] = generate_random_bytes();
    if let Some(path) = path {
        let text: String = device.iter().map(|byte| format!("{byte:02x}")).collect();
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, text));
        if let Err(error) = written {
            warn!("could not keep who this device is in {}: {error}", path.display());
        }
    }
    device
}

/// Opens a connection to `server`, getting in as `authentication` says,
/// which renet and replicon take on from here: they say when it is up.
fn open(
    commands: &mut Commands,
    channels: &RepliconChannels,
    server: SocketAddr,
    authentication: ClientAuthentication,
) -> std::io::Result<()> {
    let client = RenetClient::new(ConnectionConfig {
        server_channels_config: channels.server_configs(),
        client_channels_config: channels.client_configs(),
        ..default()
    });
    let any = if server.is_ipv6() {
        SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0))
    } else {
        SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0))
    };
    let socket = UdpSocket::bind(any)?;
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let transport = NetcodeClientTransport::new(now, authentication, socket)
        .map_err(std::io::Error::other)?;
    commands.insert_resource(client);
    commands.insert_resource(transport);
    Ok(())
}

/// Getting in without the login: saying who you are, for a server on this
/// machine run without its key.
fn unsecure(server: SocketAddr, device: [u8; 16]) -> ClientAuthentication {
    let mut user_data = [0u8; 256];
    user_data[..16].copy_from_slice(&device);
    ClientAuthentication::Unsecure {
        protocol_id: PROTOCOL_ID,
        // Fresh for every connection: one that has dropped can still be on
        // the server's books for a while, under its old id.
        client_id: u64::from_le_bytes(generate_random_bytes()),
        server_addr: server,
        user_data: Some(user_data),
    }
}

/// Closes the connection, if there is one, telling the server so.
fn close(commands: &mut Commands, transport: Option<&mut NetcodeClientTransport>) {
    if let Some(transport) = transport {
        transport.disconnect();
    }
    commands.remove_resource::<RenetClient>();
    commands.remove_resource::<NetcodeClientTransport>();
}

/// The app going to the background closes the connection; coming back makes
/// it again, at once. Asleep, the town's clock keeps to the time of day.
fn lifecycle(
    mut lifecycle: MessageReader<AppLifecycle>,
    mut link: ResMut<Link>,
    mut transport: Option<ResMut<NetcodeClientTransport>>,
    mut town: ResMut<TownClock>,
    mut commands: Commands,
) {
    for event in lifecycle.read() {
        match event {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => {
                town.sleep();
                if !matches!(link.state, LinkState::Off | LinkState::Outdated | LinkState::Asleep) {
                    close(&mut commands, transport.as_deref_mut());
                    link.state = LinkState::Asleep;
                    info!("in the background: offline until it comes back");
                }
            }
            AppLifecycle::WillResume | AppLifecycle::Running => {
                if link.state == LinkState::Asleep {
                    link.state = LinkState::Resting { until: 0.0 };
                    link.rest = REST_MIN;
                }
            }
            AppLifecycle::Idle => {}
        }
    }
}

/// Keeps trying to connect while not, and notices when the connection goes:
/// everyone else goes with it, and the town is as it was offline.
#[allow(clippy::too_many_arguments)]
fn link(
    time: Res<Time<Real>>,
    mut link: ResMut<Link>,
    client: Res<State<ClientState>>,
    mut transport: Option<ResMut<NetcodeClientTransport>>,
    channels: Res<RepliconChannels>,
    me: Query<(&Transform, &Venue, &Riding), With<Player>>,
    cars: car::Cars,
    remote: Query<Entity, With<Remote>>,
    (offline_game, offline_arena, at_table): (Res<OfflineGame>, Res<OfflineArena>, Res<AtTable>),
    mut online: ResMut<Online>,
    mut clock: ResMut<Clock>,
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    let connected = *client.get() == ClientState::Connected;
    let forget = |commands: &mut Commands, online: &mut Online, clock: &mut Clock| {
        for entity in &remote {
            commands.entity(entity).despawn();
        }
        *online = Online::default();
        *clock = Clock::default();
    };
    match link.state {
        LinkState::Off | LinkState::Asleep | LinkState::Outdated => {
            link.answer = None;
            if transport.is_some() {
                close(&mut commands, transport.as_deref_mut());
            }
            if online.is() || !remote.is_empty() {
                forget(&mut commands, &mut online, &mut clock);
            }
        }
        LinkState::Resting { until } => {
            // Not in the middle of a game of House Builder or Bridge Wars
            // played offline, nor at a table of one of the four games this
            // device hosts (`table`): online, a game is the server's to run.
            // In the middle of one played online, the connection is wanted
            // back at once.
            if now >= until && !offline_game.0 && !offline_arena.0 && !at_table.offline() {
                try_address(&mut link, &mut commands, &channels, 0, now);
            }
        }
        LinkState::Asking { nth, since } => {
            let answer = link.answer.as_ref().and_then(|answer| {
                match answer.lock().ok()?.try_recv() {
                    Ok(answer) => Some(answer),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => Some(Err("the login went quiet".into())),
                }
            });
            match answer {
                Some(Ok(connect_token)) => {
                    link.answer = None;
                    let authentication = ClientAuthentication::Secure { connect_token };
                    connect(&mut link, &mut commands, &channels, nth, authentication, now);
                }
                Some(Err(error)) => {
                    debug!("{}: {error}", link.servers[nth]);
                    link.answer = None;
                    give_up_on(&mut link, &mut commands, &channels, nth, now);
                }
                None if now - since > LOGIN_WAIT => {
                    link.answer = None;
                    give_up_on(&mut link, &mut commands, &channels, nth, now);
                }
                None => {}
            }
        }
        LinkState::Trying { nth, since } => {
            if connected {
                let Ok((at, &venue, riding)) = me.single() else {
                    return;
                };
                asks.write(Ask::Hello {
                    venue,
                    spot: spot_of(at, riding, &cars),
                    plot: link.plot,
                });
                // And to be told of the channel of the town it is let into,
                // whose plot is whose and who is in their car (`lobby::
                // Channel`): a server from before ignores it.
                asks.write(Ask::Channel);
                // And where a search for a game stands (`search`, since
                // 2026-11-30): a server from before drops it.
                asks.write(Ask::Searching);
                link.state = LinkState::Linked;
                link.rest = REST_MIN;
                link.linked_to = Some(link.servers[nth]);
                info!("connected to {}", link.servers[nth]);
                return;
            }
            let wait = if nth + 1 < link.servers.len() {
                TRY_FIRST
            } else {
                TRY_LAST
            };
            if now - since > wait {
                // Never connected: there is nobody to say goodbye to.
                close(&mut commands, None);
                give_up_on(&mut link, &mut commands, &channels, nth, now);
            }
        }
        LinkState::Linked => {
            if link.again {
                // Someone new: the account has just been deleted.
                link.again = false;
                close(&mut commands, transport.as_deref_mut());
                forget(&mut commands, &mut online, &mut clock);
                link.state = LinkState::Resting { until: now };
            } else if !connected {
                info!("disconnected: offline until the server answers again");
                close(&mut commands, transport.as_deref_mut());
                forget(&mut commands, &mut online, &mut clock);
                link.state = LinkState::Resting {
                    until: now + REST_MIN * 0.5,
                };
            }
        }
    }
}

/// Starts trying the server's `nth` address: asking the login there for a
/// token first, on a thread of its own, or, without the login, connecting
/// at once.
fn try_address(
    link: &mut Link,
    commands: &mut Commands,
    channels: &RepliconChannels,
    nth: usize,
    now: f64,
) {
    let server = link.servers[nth];
    if link.secure {
        let (answer, answered) = channel();
        let device = link.device;
        let asked = std::thread::Builder::new()
            .name("login".into())
            .spawn(move || {
                let _ = answer.send(crate::login::token(server, device));
            });
        match asked {
            Ok(_) => {
                link.answer = Some(Mutex::new(answered));
                link.state = LinkState::Asking { nth, since: now };
            }
            Err(error) => {
                debug!("could not ask the login: {error}");
                give_up_on(link, commands, channels, nth, now);
            }
        }
        return;
    }
    connect(link, commands, channels, nth, unsecure(server, link.device), now);
}

/// Connects to the server's `nth` address, getting in as `authentication`
/// says.
fn connect(
    link: &mut Link,
    commands: &mut Commands,
    channels: &RepliconChannels,
    nth: usize,
    authentication: ClientAuthentication,
    now: f64,
) {
    let server = link.servers[nth];
    match open(commands, channels, server, authentication) {
        Ok(()) => link.state = LinkState::Trying { nth, since: now },
        Err(error) => {
            debug!("could not try {server}: {error}");
            give_up_on(link, commands, channels, nth, now);
        }
    }
}

/// The server's `nth` address did not answer: on to the next, or, with none
/// left, a rest before starting again.
fn give_up_on(
    link: &mut Link,
    commands: &mut Commands,
    channels: &RepliconChannels,
    nth: usize,
    now: f64,
) {
    if nth + 1 < link.servers.len() {
        try_address(link, commands, channels, nth + 1, now);
    } else {
        link.state = LinkState::Resting {
            until: now + link.rest,
        };
        link.rest = (link.rest * 2.0).min(REST_MAX);
    }
}

/// The connection broke underneath, or never got going: the network is not
/// there for this address, say, as with IPv6 on a network without it. Given
/// up on at once rather than waited out.
fn transport_failed(
    error: On<NetcodeErrorEvent>,
    mut link: ResMut<Link>,
    time: Res<Time<Real>>,
) {
    if let LinkState::Trying { nth, .. } = link.state {
        debug!("{}: {}", link.servers[nth], *error);
        link.state = LinkState::Trying {
            nth,
            since: time.elapsed_secs_f64() - TRY_LAST - 1.0,
        };
    }
}

/// The server is newer than this app. Online is for the newer app: this one
/// stops trying, and says so.
fn outdated(_: On<ProtocolMismatch>, mut link: ResMut<Link>, mut commands: Commands) {
    if link.state == LinkState::Outdated {
        return;
    }
    link.state = LinkState::Outdated;
    warn!("the server is newer than this app: offline until it is updated");
    let ui = crate::ui::ui();
    crate::hud::announce(
        &mut commands,
        Some(&ui.words.online.update_to_play),
        &ui.words.online.new_version,
        crate::hud::CAPTION,
        5.0,
    );
}

// -------------------------------------------------------------- your body

/// What the server says to this device alone of each of the four games of
/// 2026-11-18 (`Tell::BlendIn` and the rest), handed on to the game's own
/// module as a message of its own (`blend_in::Told` and the rest).
#[derive(SystemParam)]
struct GamesTold<'w> {
    blend_in: MessageWriter<'w, crate::blend_in::Told>,
    knock_off: MessageWriter<'w, crate::knock_off::Told>,
    bridge_race: MessageWriter<'w, crate::bridge_race::Told>,
    last_stand: MessageWriter<'w, crate::last_stand::Told>,
}

/// What the server tells this device alone: who you are, and where it has put
/// you. Put somewhere on the island you stand on already, you are moved
/// there only on a game's venue at a table (`table`, since 2026-11-18),
/// where the server stands you where its game is played: from the waiting
/// room to where play begins, from one table to the next. Anywhere else it
/// is where you stood as you came online, and you stay where you have got
/// to since: which the server says only of someone it left by the plot
/// that was theirs already ([`Link::plot`]); anyone else it stands in
/// front of the plot they have, facing it, the camera behind them
/// (`lobby::send`), and in their car as much further out as the car
/// reaches toward the plot, which it would otherwise stand over.
#[allow(clippy::too_many_arguments)]
fn hear(
    mut tells: MessageReader<Tell>,
    mut online: ResMut<Online>,
    mut link: ResMut<Link>,
    profile: Res<Profile>,
    mut asks: MessageWriter<Ask>,
    mut me: Query<(Entity, &mut Seat, &mut Balance), With<Player>>,
    mut bodies: Whereabouts,
    mut orbit: ResMut<OrbitCamera>,
    cars: car::Cars,
    mut games: GamesTold,
    (driving, my_car): (Res<crate::drive::Driving>, Query<&crate::drive::Shape, With<crate::drive::MyCar>>),
) {
    for tell in tells.read() {
        let Ok((you, mut seat, mut balance)) = me.single_mut() else {
            continue;
        };
        match tell {
            Tell::Welcome { me } => {
                info!("online as {}, a {}", me.name, me.look);
                // The account has you otherwise than you signed up: as a
                // new account does, with a name of the server's making.
                if let Some(ask) = profile.ask_for(me) {
                    asks.write(ask);
                }
                online.me = Some(me.clone());
            }
            Tell::Arrive {
                venue,
                seat: arrives,
                spot,
                arrival,
            } => {
                online.arrival = *arrival;
                online.venue = Some(*venue);
                // By this plot of the town, from here on, however the
                // connection goes ([`Link::plot`]).
                if *venue == Venue::Town && link.plot != Some(*arrives) {
                    link.plot = Some(*arrives);
                }
                // In a game of Bridge Wars too (`arena`, since 2026-11-08):
                // the server seats you in its waiting room, sends you to
                // your island, and stands you up again where your seat
                // arrives.
                seat.0 = usize::from(*arrives);
                match spot {
                    // Let in where you already were: nothing moves. But at
                    // a table, where the server stands you where you are to
                    // be on the island you are on (`table`).
                    Some(spot) => {
                        let here = bodies.get(you).map(|(_, _, &on, ..)| on).ok();
                        if here != Some(*venue) || venue.game().is_some() {
                            let (at, _) = placed(spot, &cars);
                            lobby::put(&mut bodies, &mut orbit, you, *venue, at);
                        }
                    }
                    None => match my_car.single() {
                        Ok(shape) if driving.on() && *venue == Venue::Town => {
                            let mut at = crate::island::arrival_of_a_person(*venue, seat.0);
                            let out = at.back().xz().normalize_or_zero();
                            let reach = driving.reach(shape, -out);
                            info!("stood by your plot in your car, {reach:.2} m further out than on foot: as far as the car reaches toward it");
                            at.translation += out.extend(0.0).xzy() * reach;
                            lobby::put(&mut bodies, &mut orbit, you, *venue, at);
                        }
                        _ => lobby::send(&mut bodies, &mut orbit, you, *venue, seat.0),
                    },
                }
            }
            // Someone's punch landed on you: knocked back from where they
            // stand, as the server has it, on your own device, whose moves
            // then show everyone where it took you.
            Tell::Knocked { from, running, blown, giant, .. } => {
                if let Ok((_, transform, _, mut jump, _, _, _, _, Some(mut shove))) = bodies.get_mut(you) {
                    let (at, _) = placed(from, &cars);
                    let here = transform.translation.xz();
                    // A fireball's blast knocks harder than a punch (since
                    // 2026-11-30).
                    let (back, up) = if *blown {
                        (roundtown_net::bridge_wars::FIREBALL_KNOCK, roundtown_net::bridge_wars::FIREBALL_LIFT)
                    } else {
                        (1.0, 1.0)
                    };
                    // A giant's blow twice as far (since 2026-12-13, the
                    // Giant Potion); and halved by your own `Shove` if you
                    // are one.
                    let back = if *giant { back * roundtown_net::bridge_wars::black::giant::GIANT_KNOCKS } else { back };
                    shove.knock_by(&mut jump, at.translation.xz(), here, *running, back, up);
                }
            }
            Tell::PutBack { arrival, spot } => {
                online.arrival = *arrival;
                if let Ok((_, mut transform, _, mut jump, _, _, _, riding, _)) = bodies.get_mut(you) {
                    let (at, on) = placed(spot, &cars);
                    transform.translation = at.translation;
                    transform.rotation = at.rotation;
                    *jump = PlayerJump::default();
                    if let Some(mut riding) = riding {
                        riding.set_if_neq(Riding(on));
                    }
                }
            }
            Tell::Balance(coins) => {
                balance.set_if_neq(Balance(*coins));
            }
            // What each of the four games says to you alone, to its own
            // module.
            Tell::BlendIn(told) => {
                games.blend_in.write(crate::blend_in::Told(told.clone()));
            }
            Tell::KnockOff(told) => {
                games.knock_off.write(crate::knock_off::Told(told.clone()));
            }
            Tell::BridgeRace(told) => {
                games.bridge_race.write(crate::bridge_race::Told(told.clone()));
            }
            Tell::LastStand(told) => {
                games.last_stand.write(crate::last_stand::Told(told.clone()));
            }
            // What it says of your friends is `friends`' to hear, and what
            // is said in your room, or happens in your game, `chat`'s and
            // `arena`'s; that you are at a table, `table`'s; who is in
            // your channel of the town, `lobby`'s; what is said of bags,
            // `bag`'s; and which car each driver is in, `drive`'s.
            Tell::Joined { .. }
            | Tell::Seated { .. }
            | Tell::Back { .. }
            | Tell::Refused(_)
            | Tell::Bought(_)
            | Tell::Social(_)
            | Tell::Said { .. }
            | Tell::Feed(_)
            | Tell::Entered { .. }
            | Tell::Channel(_)
            | Tell::Bag(_)
            | Tell::Resting(_)
            | Tell::Plots(_)
            | Tell::Cars(_)
            // Houses' (`rating`, `friends`), and what is painted in a game
            // of House Builder (`builder`).
            | Tell::House(_)
            | Tell::HouseBuilder(_)
            // Where a search for a game stands (`search`).
            | Tell::Search(_)
            | Tell::Rank(_)
            // An anchor's laser has shot someone (`arena::laser`).
            | Tell::Zapped { .. }
            // A trap of yours has shut on someone (`snare`).
            | Tell::Snapped { .. }
            // A sentry has shot someone (`arena::laser`).
            | Tell::Sentried { .. }
            // A Lifeline is carrying someone to their teammate
            // (`black::grip`; a Life Grip's pull until 2026-12-15).
            | Tell::Grip(_)
            // A laser or a sentry has shot a unit (`arena::units`).
            | Tell::UnitShot { .. }
            // Who rides in whose car (`passenger`), and who rides the water
            // slides (`slide`).
            | Tell::Passengers(_)
            | Tell::Sliding(_)
            // The vote for the map of a game of Bridge Wars found (`vote`).
            | Tell::Ballot(_)
            // What came of asking for your sign to say something
            // (`land::sign`).
            | Tell::Land(_)
            // A Sleep Dart thrown, and where it stopped (`black::dart`).
            | Tell::DartThrown { .. }
            | Tell::DartStopped { .. }
            // What a Lucky Box of yours gave you (`black::lucky`).
            | Tell::Lucky { .. }
            // Your Ground Slam is on, and someone's has come down
            // (`black::slam`).
            | Tell::Slam { .. }
            | Tell::Slammed { .. }
            // An RC Bomb's car (`black::rc`).
            | Tell::Rc(_) => {}
        }
    }
}

/// Every punch you threw this frame has been told the server
/// ([`relay_swings`]): whatever tells it of a blow one landed
/// (`Ask::HitAnchor`, `Ask::HitSentry`, `Ask::HitUnit`) runs after, as the
/// server takes a blow only as one of a swing it has heard of.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct SwingsTold;

/// Tells the server of every punch you throw ([`crate::Swung`], from
/// `start_punch`), landed or not (since 2026-12-14, `Ask::Swing`): where
/// you stood and which way you faced, and the moment of the server's time
/// everyone else is drawn at on this device as you threw it ([`BEHIND`]
/// its clock as this device has it, [`smooth`]), which is what you were
/// looking at. In the frame it is thrown, before anything of it is told
/// ([`relay_hits`], [`SwingsTold`]). The server counts them, no oftener
/// than seven a second (`roundtown_net::swing`), which is no oftener
/// than this device throws them (`SwingPace`).
fn relay_swings(
    time: Res<Time<Real>>,
    mut clock: ResMut<Clock>,
    mut swings: MessageReader<crate::Swung>,
    online: Res<Online>,
    mut asks: MessageWriter<Ask>,
) {
    for swing in swings.read() {
        if !online.is() {
            continue;
        }
        let seen = clock.now(time.elapsed_secs_f64()).map_or(0.0, |server| server - BEHIND);
        let turn = Quat::from_rotation_y((-swing.facing.x).atan2(-swing.facing.y));
        asks.write(Ask::Swing {
            spot: Spot::of(Vec3::new(swing.at.x, swing.feet, swing.at.y), turn),
            seen,
        });
    }
}

/// Tells the server of a punch of yours that landed on someone online
/// ([`Hit`], from `start_punch`), by who they are, so that their own device
/// knocks them back ([`Tell::Knocked`]). A punch on anyone this device
/// moves, an AI, never comes here: it is knocked on the spot.
fn relay_hits(
    mut hits: MessageReader<Hit>,
    members: Query<&Member, With<Remote>>,
    online: Res<Online>,
    mut asks: MessageWriter<Ask>,
) {
    for hit in hits.read() {
        if !online.is() {
            continue;
        }
        if let Ok(member) = members.get(hit.victim) {
            asks.write(Ask::Punch {
                who: member.id,
                running: hit.running,
            });
        }
    }
}

/// What the last move sent said, and when it went.
#[derive(Default)]
struct Sent {
    /// Seconds since the last one went.
    since: f32,
    last: Option<Spot>,
    /// Where you were last frame, to tell whether you have stopped.
    was: Option<Spot>,
    /// How many more times to send the place you stopped at, in case the one
    /// that said so was lost.
    again: u8,
}

/// Where you are, as the server is told it: on the island, or riding the car,
/// a place on the car, in its own space.
fn spot_of(at: &Transform, riding: &Riding, cars: &car::Cars) -> Spot {
    match riding.0.and_then(|car| cars.of(car)) {
        Some((number, place)) => {
            let on = place.local(at);
            Spot::of(on.translation, on.rotation).aboard(Some(number))
        }
        None => Spot::of(at.translation, at.rotation),
    }
}

/// Where `spot` puts a body, as it stands now, and the car it is riding, if
/// it is on one: on the car as it is now. On a car this device has not got
/// yet, it is put on the island, at the place it has on the car.
fn placed(spot: &Spot, cars: &car::Cars) -> (Transform, Option<Entity>) {
    let pose = Transform::from_translation(spot.translation()).with_rotation(spot.rotation());
    match spot.aboard.and_then(|number| cars.numbered(number)) {
        Some((car, place)) => (place.world(&pose), Some(car)),
        None => (pose, None),
    }
}

/// Sends where you are 15 times a second while you move: and once you stop, a
/// couple more times, marked still, in case the first was lost. Nothing while
/// you stand still, and nothing while you are anywhere the server has not
/// put you. Standing still on the car is standing still: where you are on
/// it does not change as it drives you round. Nothing either while a game
/// the server runs puts your body where it is itself ([`Frozen`] `placed`,
/// since 2026-11-18): where it has you is the server's.
fn tell_where_i_am(
    time: Res<Time>,
    online: Res<Online>,
    cars: car::Cars,
    me: Query<(&Transform, &Venue, &Riding, Option<&Frozen>, Has<crate::knock_off::Hopping>), With<Player>>,
    mut sent: Local<Sent>,
    mut moves: MessageWriter<Moved>,
) {
    let Ok((at, &venue, riding, frozen, hopping)) = me.single() else {
        return;
    };
    // A body a game places is the game's to say where it is; but for a hop
    // on the spot in Knock Off (since 2026-11-27), which everyone is to see.
    let placed = frozen.is_some_and(|frozen| frozen.placed) && !hopping;
    if !online.is() || online.venue != Some(venue) || placed {
        *sent = Sent::default();
        return;
    }
    let spot = mark_still(&mut sent.was, spot_of(at, riding, &cars));
    sent.since += time.delta_secs();
    if sent.since < (1.0 / TICK_HZ) as f32 {
        return;
    }
    sent.since = 0.0;
    let changed = sent.last.is_none_or(|last| !last.same(&spot));
    if changed {
        sent.again = if spot.still { 2 } else { 0 };
    } else if sent.again > 0 {
        sent.again -= 1;
    } else {
        return;
    }
    sent.last = Some(spot);
    moves.write(Moved {
        arrival: online.arrival,
        spot,
    });
}

/// `spot`, where you are this frame (read unmarked), marked still if it is
/// where you were the frame before (`was`); and this frame's kept in `was`
/// for the next, as it was read, never marked: `same` compares the mark,
/// so one kept marked made the next frame's not the same, and someone
/// standing was marked still and then not, frame by frame, and sent on and
/// on, some 7 times a second (found by Blend In's builder, where it told a
/// person from the town's own; fixed 2026-11-18).
fn mark_still(was: &mut Option<Spot>, mut spot: Spot) -> Spot {
    spot.still = was.is_some_and(|was| was.same(&spot));
    *was = Some(Spot { still: false, ..spot });
    spot
}

// ------------------------------------------------------- the town's clock

/// Asks the server what time it is ([`WhatTime`]), for the town's clock:
/// [`FIRST_ASKS`] times as the device comes online, [`FIRST_APART`] apart,
/// and every [`ASK_EVERY`] seconds after that. Last thing before what is
/// written goes out, so that the time it is asked at is as near as can be to
/// the time it goes.
fn ask_the_time(
    online: Res<Online>,
    town: Res<TownClock>,
    mut asked: Local<Option<(u32, f64)>>,
    mut asks: MessageWriter<WhatTime>,
) {
    if !online.is() {
        *asked = None;
        return;
    }
    let now = town.steady();
    let (count, last) = asked.get_or_insert((0, f64::NEG_INFINITY));
    let apart = if *count < FIRST_ASKS { FIRST_APART } else { ASK_EVERY };
    if now - *last < apart {
        return;
    }
    asks.write(WhatTime { asked: now });
    *count = count.saturating_add(1);
    *last = now;
}

/// Sets the town's clock by the server's answers ([`TheTime`]), as soon as
/// they have come in.
fn hear_the_time(mut answers: MessageReader<TheTime>, mut town: ResMut<TownClock>) {
    for answer in answers.read() {
        let heard = town.steady();
        town.heard(answer.asked, answer.now, heard);
    }
}

// --------------------------------------------------------- everyone else

/// Gives everyone the server has said is in your room a body, standing where
/// it says they are, once both who they are and where have come: replicon
/// puts the parts of an entity in one at a time, and drawn before its place
/// had come, someone stood in the middle of the fountain.
fn dress_newcomers(
    time: Res<Time<Real>>,
    mut clock: ResMut<Clock>,
    newcomers: Query<(Entity, &Member, &Spot), (With<Remote>, Without<Track>)>,
    cars: car::Cars,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    for (newcomer, member, spot) in &newcomers {
        let sent = f64::from(spot.tick) / TICK_HZ;
        clock.heard(sent, time.elapsed_secs_f64());
        let (at, on) = placed(spot, &cars);
        let mut entity = commands.entity(newcomer);
        lobby::dress(&mut entity, &assets, member, at);
        entity.insert((
            Riding(on),
            Track {
                updates: VecDeque::from([(sent, *spot)]),
            },
        ));
    }
}

/// A unit that is no body, an RC car (`roundtown_net::UnitSeen` with no
/// `Member`, since 2026-12-13): a place in the world, moved as everyone
/// else is ([`hear_spots`], [`smooth`]), for its lane to hang its model on
/// (`arena::units`).
#[allow(clippy::type_complexity)]
fn track_cars(
    time: Res<Time<Real>>,
    mut clock: ResMut<Clock>,
    newcomers: Query<(Entity, &Spot), (With<Remote>, With<roundtown_net::UnitSeen>, Without<Member>, Without<Track>)>,
    cars: car::Cars,
    mut commands: Commands,
) {
    for (newcomer, spot) in &newcomers {
        let sent = f64::from(spot.tick) / TICK_HZ;
        clock.heard(sent, time.elapsed_secs_f64());
        let (at, _) = placed(spot, &cars);
        commands.entity(newcomer).insert((
            at,
            Visibility::default(),
            Riding(None),
            Track {
                updates: VecDeque::from([(sent, *spot)]),
            },
        ));
    }
}

/// Someone in your room who has become someone else: signed up under a name
/// and in a look of their own (`Ask::Profile`), which the server sends as a
/// new member record. Their body takes the name, and the model if it is
/// another.
fn redress(
    changed: Query<(Entity, &Member, &Name, &WorldAssetRoot), (With<Remote>, With<Track>, Changed<Member>)>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    for (body, member, name, root) in &changed {
        if name.as_str() != member.name {
            commands.entity(body).insert(Name::new(member.name.clone()));
        }
        let dressed = lobby::dressed_as(&assets, &member.look);
        if *root != dressed {
            commands.entity(body).insert(dressed);
        }
    }
}

/// Tells the server who you are, as you signed up (`signup`), whenever that
/// changes while you are online: the first time, on the pages the app opens
/// on. On being let in, [`hear`] does the same if the account has you
/// otherwise.
fn send_profile(profile: Res<Profile>, online: Res<Online>, mut asks: MessageWriter<Ask>) {
    if !profile.is_changed() || profile.is_added() {
        return;
    }
    if let Some(ask) = online.me().and_then(|me| profile.ask_for(me)) {
        asks.write(ask);
    }
}

/// The server's clock, as near as this device can tell: how far ahead of its
/// own it runs, taken from the update that came quickest, the least held up
/// on the way.
#[derive(Resource, Default)]
struct Clock {
    ahead: Option<f64>,
    /// The real time it was last looked at.
    at: f64,
}

impl Clock {
    /// An update sent at the server's `sent` came in at `now`.
    fn heard(&mut self, sent: f64, now: f64) {
        let ahead = sent - now;
        if self.ahead.is_none() {
            self.at = now;
        }
        self.ahead = Some(self.ahead.map_or(ahead, |was| was.max(ahead)));
    }

    /// The server's time now, about: a little behind it, by the quickest any
    /// update has come.
    fn now(&mut self, now: f64) -> Option<f64> {
        let ahead = self.ahead.as_mut()?;
        *ahead -= (now - self.at).max(0.0) * CLOCK_DRIFT;
        self.at = now;
        Some(now + *ahead)
    }
}

/// Where someone has been, update by update, oldest first: when the server
/// sent it, in its seconds, and where they were.
#[derive(Component, Default)]
struct Track {
    updates: VecDeque<(f64, Spot)>,
}

/// Lays each update about someone out in the time the server sent it. One
/// that takes them somewhere else entirely — another island, or further than
/// a walk — starts their track again, so that they go there at once rather
/// than slide. Getting on the car or off it is no leap, though the place goes
/// from the island's space to the car's: they are seen to (`pose_at`).
fn hear_spots(
    time: Res<Time<Real>>,
    mut clock: ResMut<Clock>,
    mut tracks: Query<(&Spot, Ref<Venue>, &mut Track), (With<Remote>, Changed<Spot>)>,
) {
    let now = time.elapsed_secs_f64();
    for (spot, venue, mut track) in &mut tracks {
        let sent = f64::from(spot.tick) / TICK_HZ;
        clock.heard(sent, now);
        let leap = track.updates.back().is_some_and(|(last_sent, last)| {
            last.aboard == spot.aboard && leaps(last.translation().distance(spot.translation()), sent - last_sent)
        });
        if venue.is_changed() || leap {
            track.updates.clear();
        }
        match track.updates.back() {
            Some((last, _)) if *last >= sent => {}
            _ => track.updates.push_back((sent, *spot)),
        }
        while track.updates.len() > 2
            && track.updates.get(1).is_some_and(|(second, _)| *second < sent - 1.0)
        {
            track.updates.pop_front();
        }
    }
}

/// Draws everyone else where they were [`BEHIND`] ago in the server's time,
/// between the two updates either side of that moment, and anyone riding the
/// car, on the car as it is now ([`drawn`]). Late updates: carried on the way
/// they were going for a moment, then held; on the car, held where they were
/// on it. Only what has changed is written, so that someone standing still is
/// not taken for someone who moved. Not anyone a game on this device puts
/// where they are itself ([`Frozen`] `placed`, since 2026-11-18): as each
/// device plays a slide of Knock Off out from the same start, by the
/// town's clock. Nor anyone who rides in a car someone else drives
/// (`passenger`).
fn smooth(
    time: Res<Time<Real>>,
    mut clock: ResMut<Clock>,
    cars: car::Cars,
    mut bodies: Query<(&mut Transform, &Track, &mut Riding, Option<&Frozen>, Has<crate::passenger::Aboard>), With<Remote>>,
) {
    let Some(server) = clock.now(time.elapsed_secs_f64()) else {
        return;
    };
    for (mut transform, track, mut riding, frozen, aboard) in &mut bodies {
        // Nor anyone riding in a car someone else drives, who is where
        // that car is drawn here (`passenger::carry`, since 2026-12-03).
        if frozen.is_some_and(|frozen| frozen.placed) || aboard {
            continue;
        }
        let Some((pose, aboard)) = drawn(&track.updates, server, |car, ago| cars.before(car, ago)) else {
            continue;
        };
        // (As big as it is drawn: a giant's own scale is `black::giant`'s,
        // since 2026-12-13.)
        transform.set_if_neq(Transform { scale: transform.scale, ..pose });
        // Riding, for walking on the car rather than being carried along by it
        // (`lobby::walk_from_motion`), once they are more on it than off.
        let on = aboard
            .filter(|&(_, share)| share >= 0.5)
            .and_then(|(car, _)| cars.numbered(car))
            .map(|(car, _)| car);
        riding.set_if_neq(Riding(on));
    }
}

/// Where someone is drawn at the server's time `server`, by their track
/// `updates`: where they were [`BEHIND`] that, and if they were on the car
/// then, carried on with it since, as far as it has gone, so that they are
/// drawn on it as it is now. `car_before(car, ago)` says where the car
/// numbered `car` was `ago` seconds before now. With it, the car they are
/// riding, and how far they are on it: all the way, or partly, getting on or
/// off it between two updates.
fn drawn(
    updates: &VecDeque<(f64, Spot)>,
    server: f64,
    car_before: impl Fn(u8, f64) -> Option<Place>,
) -> Option<(Transform, Option<(u8, f32)>)> {
    let then = server - BEHIND;
    let car_at = |car: u8, sent: f64| car_before(car, server - sent);
    let (pose, aboard) = pose_at(updates, then, &car_at)?;
    let Some((car, share)) = aboard else {
        return Some((pose, None));
    };
    let (Some(now), Some(back)) = (car_before(car, 0.0), car_at(car, then)) else {
        return Some((pose, aboard));
    };
    let carried = now.world(&back.local(&pose));
    Some((
        Transform::from_translation(pose.translation.lerp(carried.translation, share))
            .with_rotation(pose.rotation.slerp(carried.rotation, share)),
        aboard,
    ))
}

/// Where the track `updates` has its body at the server's time `then`, in the
/// island's space, and the car it is riding then, if any, and how far
/// ([`on_the_car`]). A place on the car is where the car was when it was
/// sent, by `car_at(car, sent)`.
fn pose_at(
    updates: &VecDeque<(f64, Spot)>,
    then: f64,
    car_at: impl Fn(u8, f64) -> Option<Place>,
) -> Option<(Transform, Option<(u8, f32)>)> {
    let pose = |spot: &Spot| {
        Transform::from_translation(spot.translation()).with_rotation(spot.rotation())
    };
    let world = |&(sent, spot): &(f64, Spot)| match spot.aboard.and_then(|car| car_at(car, sent)) {
        Some(place) => place.world(&pose(&spot)),
        None => pose(&spot),
    };
    let (first, last) = (updates.front()?, updates.back()?);
    let after = updates
        .iter()
        .position(|(sent, _)| *sent > then)
        .unwrap_or(updates.len() - 1);
    let aboard = on_the_car(updates, after, then);
    if then <= first.0 {
        return Some((world(first), aboard));
    }
    if then >= last.0 {
        // Late, on the car: where it was on it, wherever the car has got to.
        if let Some(car) = last.1.aboard {
            let held = car_at(car, then).map_or_else(|| world(last), |place| place.world(&pose(&last.1)));
            return Some((held, aboard));
        }
        // Late, off it: on the way it was going, for a moment, unless it had
        // stopped.
        let before = updates.len().checked_sub(2).and_then(|n| updates.get(n));
        return Some((
            match before {
                Some(before) if !last.1.still && last.0 > before.0 && before.1.aboard.is_none() => {
                    let over = (then - last.0).min(CARRY_ON) as f32;
                    let velocity =
                        (last.1.translation() - before.1.translation()) / (last.0 - before.0) as f32;
                    pose(&last.1).with_translation(last.1.translation() + velocity * over)
                }
                _ => world(last),
            },
            aboard,
        ));
    }
    let (a, b) = (&updates[after - 1], &updates[after]);
    let share = ((then - a.0) / (b.0 - a.0)) as f32;
    let (from, to) = (world(a), world(b));
    Some((
        Transform::from_translation(from.translation.lerp(to.translation, share))
            .with_rotation(from.rotation.slerp(to.rotation, share)),
        aboard,
    ))
}

/// How long it takes to draw someone getting on the car as on it, in seconds,
/// and getting off it as off it. Drawn on it, a rider is drawn on the car as
/// it is now, [`BEHIND`] further on than where everyone else is drawn, and
/// getting on, they have that to make up: over this long, they slide along
/// the car into place, rather than leap there.
const GETTING_ON: f64 = 0.25;

/// The car the body in `updates` is riding at the server's time `then`, and
/// how far it is on it, from 0 to 1: all the way, once it has been on it for
/// [`GETTING_ON`], and still partly, for as long after it got off. The
/// update after `then` is the `after`th, or the last, if `then` is later.
fn on_the_car(updates: &VecDeque<(f64, Spot)>, after: usize, then: f64) -> Option<(u8, f32)> {
    let now = updates[after].1.aboard;
    // The last update before the run of them on the same car, or off it, as
    // the one after `then`: when it got on, or off.
    let changed = (0..after).rev().find(|&index| updates[index].1.aboard != now);
    let since = |index: usize| ((then - updates[index].0) / GETTING_ON).clamp(0.0, 1.0) as f32;
    match (now, changed) {
        (Some(car), Some(index)) => Some((car, since(index))),
        (Some(car), None) => Some((car, 1.0)),
        (None, Some(index)) => {
            let car = updates[index].1.aboard?;
            let left = 1.0 - since(index);
            (left > 0.0).then_some((car, left))
        }
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Quat;

    use super::*;

    fn spot(x: f32, still: bool) -> Spot {
        Spot {
            still,
            ..Spot::of(Vec3::new(x, 0.0, 0.0), Quat::IDENTITY)
        }
    }

    fn track(updates: &[(f64, Spot)]) -> VecDeque<(f64, Spot)> {
        updates.iter().copied().collect()
    }

    /// Where a body off the car is, at `then`.
    fn x_at(updates: &VecDeque<(f64, Spot)>, then: f64) -> f32 {
        pose_at(updates, then, |_, _| None).unwrap().0.translation.x
    }

    #[test]
    fn someone_standing_is_still_frame_after_frame() {
        // Walking, then standing for a second at 120 frames a second: still
        // from the second frame stood on, every frame, never still and then
        // not (which kept a standing body sent on and on).
        let mut was = None;
        for x in [0.0, 0.1, 0.2] {
            assert!(!mark_still(&mut was, spot(x, false)).still, "{x}");
        }
        for frame in 0..120 {
            assert!(mark_still(&mut was, spot(0.2, false)).still, "frame {frame}");
        }
        // And on the move again, not.
        assert!(!mark_still(&mut was, spot(0.3, false)).still);
    }

    #[test]
    fn between_two_updates_it_is_between_them() {
        let updates = track(&[(1.0, spot(0.0, false)), (1.1, spot(1.0, false))]);
        let x = x_at(&updates, 1.05);
        assert!((x - 0.5).abs() < 1e-4, "{x}");
    }

    #[test]
    fn late_it_carries_on_for_a_moment_and_then_holds() {
        let updates = track(&[(1.0, spot(0.0, false)), (1.1, spot(1.0, false))]);
        let x = x_at(&updates, 1.15);
        assert!((x - 1.5).abs() < 1e-3, "{x}");
        let x = x_at(&updates, 5.0);
        assert!((x - 2.0).abs() < 1e-3, "{x}");
    }

    #[test]
    fn stopped_it_stays_stopped() {
        let updates = track(&[(1.0, spot(0.0, false)), (1.1, spot(1.0, true))]);
        let x = x_at(&updates, 2.0);
        assert!((x - 1.0).abs() < 1e-4, "{x}");
    }

    /// The car going along x at 7 m/s, turning gently, and where it was
    /// `ago` seconds before `now`, by its clock.
    fn driving(now: f64) -> impl Fn(u8, f64) -> Option<Place> {
        move |_, ago| {
            let t = (now - ago) as f32;
            Some(Place {
                at: Vec3::new(7.0 * t, 0.1, 0.0),
                turn: Quat::from_rotation_y(0.05 * t),
            })
        }
    }

    fn on_the_car(x: f32, still: bool) -> Spot {
        Spot {
            still,
            ..Spot::of(Vec3::new(x, 1.0, 0.5), Quat::from_rotation_y(0.3)).aboard(Some(0))
        }
    }

    #[test]
    fn a_rider_is_drawn_on_the_car_as_it_is_now() {
        // Standing still on the car: one update when they stopped, and none
        // since, as the car drives on.
        let updates = track(&[(10.0, on_the_car(1.0, false)), (10.0667, on_the_car(1.2, true))]);
        for now in [10.2, 10.5, 13.0] {
            let car = driving(now);
            let (pose, aboard) = drawn(&updates, now, &car).unwrap();
            assert_eq!(aboard, Some((0, 1.0)));
            // Where they stood on the car, with the car where it is now, not
            // where it was two updates ago, a metre back.
            let should = car(0, 0.0).unwrap().outward(Vec3::new(1.2, 1.0, 0.5));
            assert!(pose.translation.distance(should) < 1e-3, "at {now}: {} for {should}", pose.translation);
        }
        // Walking along it: between where they were on it, on the car now.
        let walking = track(&[(10.0, on_the_car(0.0, false)), (10.1, on_the_car(1.0, false))]);
        let now = 10.05 + BEHIND;
        let car = driving(now);
        let (pose, _) = drawn(&walking, now, &car).unwrap();
        let should = car(0, 0.0).unwrap().outward(Vec3::new(0.5, 1.0, 0.5));
        assert!(pose.translation.distance(should) < 0.01, "{} for {should}", pose.translation);
    }

    #[test]
    fn a_car_at_its_fastest_is_going_there_and_a_body_put_somewhere_is_not() {
        let tick = 1.0 / TICK_HZ;
        let boost = roundtown_net::cars::DRIVEN_TOP_SPEED;
        // The car anyone drives, as fast as it goes: an update on, and two
        // at once, the one before having missed the server's tick.
        assert!(!leaps(boost * tick as f32, tick));
        assert!(!leaps(boost * 2.0 * tick as f32, 2.0 * tick));
        assert!(!leaps(boost * 3.0 * tick as f32, 3.0 * tick));
        // A walk, and a run, after however long standing.
        assert!(!leaps(0.5, tick));
        assert!(!leaps(2.9, 0.0));
        assert!(!leaps(2.9, 60.0));
        // Put somewhere: further in one update than anything goes, and
        // anywhere far off after however long.
        assert!(leaps(boost * 1.5 * tick as f32, tick));
        assert!(leaps(12.0, 2.0 * tick));
        assert!(leaps(12.0, 60.0));
        assert!(leaps(100.0, 60.0));
        // Two updates out of order are no time at all: a walk's length.
        assert!(leaps(3.1, -tick));
        assert!(!leaps(2.9, -tick));
    }

    #[test]
    fn getting_on_and_off_the_car_is_never_a_leap() {
        // Running beside the car, jumping across onto it, riding it, and
        // jumping off it sideways, carried along with it until coming down
        // on the road: a frame at a time, the rider is never drawn going
        // further than the car and a jump could take them, and once they
        // have been on it a moment, they are drawn on it as it is.
        let car = |t: f64| Vec3::new(7.0 * t as f32, 0.1, 0.0);
        let at = |step: u32| 10.0 + f64::from(step) / TICK_HZ;
        let mut updates = VecDeque::new();
        for step in 0..60u32 {
            let t = at(step);
            let spot = match step {
                0..10 => Spot::of(car(t) + Vec3::new(-1.0, -0.3, 2.5), Quat::IDENTITY),
                10..15 => {
                    let k = (step - 10) as f32 / 5.0;
                    Spot::of(car(t) + Vec3::new(-1.0, -0.3 + 1.3 * k, 2.5 * (1.0 - k)), Quat::IDENTITY)
                }
                15..40 => Spot::of(Vec3::new(-1.0, 1.0, 0.0), Quat::IDENTITY).aboard(Some(0)),
                40..45 => {
                    let k = (step - 40) as f32;
                    Spot::of(Vec3::new(-1.0, 1.0 - 0.26 * k, 0.4 * k), Quat::IDENTITY).aboard(Some(0))
                }
                _ => Spot::of(car(at(45)) + Vec3::new(-1.0, -0.3, 2.0), Quat::IDENTITY),
            };
            updates.push_back((t, spot));
        }
        let mut was: Option<Vec3> = None;
        for frame in 0..(58 * 8) {
            let now = at(0) + BEHIND + f64::from(frame) / 120.0;
            let (pose, _) = drawn(&updates, now, driving_straight(now)).unwrap();
            if let Some(was) = was {
                let went = was.distance(pose.translation);
                assert!(went < 0.2, "{went} m in a frame at {now}");
            }
            was = Some(pose.translation);
            // Riding it, on it as it is now.
            if now > at(15) + GETTING_ON + BEHIND && now < at(40) {
                let on = car(now) + Vec3::new(-1.0, 1.0, 0.0);
                assert!(pose.translation.distance(on) < 1e-3, "{} for {on}", pose.translation);
            }
        }
    }

    /// The car going straight along x at 7 m/s.
    fn driving_straight(now: f64) -> impl Fn(u8, f64) -> Option<Place> {
        move |_, ago| {
            Some(Place {
                at: Vec3::new(7.0 * (now - ago) as f32, 0.1, 0.0),
                turn: Quat::IDENTITY,
            })
        }
    }

    #[test]
    fn the_clock_goes_by_the_quickest_update() {
        let mut clock = Clock::default();
        clock.heard(10.0, 100.05);
        clock.heard(10.1, 100.12);
        clock.heard(10.2, 100.40);
        // The second came quickest: 0.02 s after it was sent, against 0.05
        // and 0.2.
        let server = clock.now(100.12).unwrap();
        assert!((server - 10.1).abs() < 1e-3, "{server}");
    }
}
