//! Players: letting them in, passing on where they are, and moving them from
//! room to room.
//!
//! Each device that connects is an entity of replicon's, a client. Once it has
//! said where it is ([`Ask::Hello`]) and its protocol has been found to match,
//! it is let in ([`admit`]): the server makes a body for it, a second entity
//! holding everything everyone else in its room is sent about it — its
//! [`Member`] record, its [`Spot`] and its [`Venue`] — and tells the device who
//! it is and where it has been put.
//!
//! The body is the device's to move. Its moves come in as [`Moved`], and each
//! one is checked against the last before it is passed on ([`Pace`]): no
//! faster than a body runs, no higher than a jump, not off the edge of the
//! world. One that fails is dropped and the device is put back where it was.
//! Walking through walls is not checked: the server has no islands. Nor where
//! the town's cars are, two buses, which every device works out from the
//! town's clock, set by this server's (`clock`): a body riding one moves in
//! the car's own space ([`Spot::aboard`]), checked there as anywhere else,
//! and getting off it, it can be no further from where it got on than the
//! car could have taken it.
//!
//! Who a device is, [`Who`], comes with its connection. In netcode's secure
//! mode it is the account its token from the login names, loaded from the
//! database (`accounts`). Without one, for trying the server out, it is the
//! sixteen bytes the device sends of its own. A device that drops and comes
//! back is the same player, and finds its body where it left it, if that was
//! kept: in the middle of a game of House Builder, it waits for them, and
//! so, since 2026-11-15, does their seat in a game of Bridge Wars
//! (`Arenas::keeps`, `Arenas::returns`), and since 2026-11-18 their seat at
//! a table of one of the four games (`Tables::keeps`, `Tables::returns`).
//!
//! **Who a body is, and who it passes for.** A body is sent as its
//! [`Member`], which is its account's own, as its owner chose it; but a
//! game may have a body pass for someone else for a while, under another
//! name and look (since 2026-11-18: Blend In's hider passes for one of the
//! town's people). So every person's body also keeps its account's own
//! member apart ([`Account`]), and one that passes for someone else is
//! marked so ([`Disguised`]): what the account is told of itself, its name
//! changed, and what is kept, go by the account; and every way out of a
//! game puts the account's own back on the body ([`undisguise`]).

use std::collections::HashMap;

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon::shared::backend::connected_client::NetworkId;
use bevy_replicon_renet::netcode::NetcodeServerTransport;
use roundtown_net::rank::{self, Worn};
use roundtown_net::search::Search;
use roundtown_net::{
    Ask, Driver, MOST_SLIDES, Member, Minigame, Moved, Passenger, Posed, Pose, Refusal, Seated, Slider, Spot, Tell, Venue,
    arrival_of_a_person, bag, cars, land,
    profile,
};
use sha2::{Digest, Sha256};

use crate::accounts::{Bank, Loaded, Record};
use crate::arena::{Arenas, Return};
use crate::builder::Games;
use crate::rank::Ranks;
use crate::rooms::{ClientRoom, InRoom, NotFor, Room, Seating, Towns};
use crate::social::Social;
use crate::tables::{self, Tables};

/// How fast a body can go across the ground, in metres a second: the car
/// anyone can drive, boosted (`cars::DRIVEN_TOP_SPEED`, since 2026-11-05,
/// 40 since 2026-11-06; the game's `MOVE_SPEED`, 7, until then), with some
/// slack for the odd update arriving early. Every body is allowed as much:
/// nothing said a body was in the car until 2026-11-21 ([`Ask::Drive`],
/// [`Body::driving`]), and an app from before still does not say. The
/// number is the rules' now (`cars::MOST_SPEED`), a device going by it too.
const MOST_SPEED: f32 = cars::MOST_SPEED;
/// How fast a body can rise, in metres a second: a jump, `JUMP_SPEED`, with
/// slack. Falling is not limited.
const MOST_RISE: f32 = 8.5 * 1.3;
/// How far a body can seem to go between two updates that arrive together, in
/// metres: what is kept in hand for updates that arrive bunched up, after a
/// pause on the way.
const BURST: f32 = 4.0;
/// How far out from the middle of every island a body can be, in metres: the
/// game's `OCEAN_LIMIT`, and a little.
const EDGE_OF_THE_WORLD: f32 = 581.0;
/// How fast the car can take a body riding it across the island, in metres a
/// second: its top speed, with the same slack as a run's, and a run on top,
/// along it.
const MOST_RIDE: f32 = cars::TOP_SPEED * 1.3 + MOST_SPEED;
/// How far apart two bodies can be, in metres, for a punch of the one to
/// land on the other ([`Ask::Punch`]): the game's reach, 3 m from the
/// puncher's middle to the other's side, and as much again for where each
/// has got to since its device last said.
const PUNCH_REACH: f32 = 6.5;

/// The names a player is given, with a number after: plain ASCII, as
/// every name was until 2026-11-14. The game's own AIs go by the same names
/// without one.
const NAMES: &[&str] = &[
    "Mochi", "Dubu", "Hodu", "Bori", "Gamja", "Mandu", "Kimbap", "Yuja", "Maru", "Nabi", "Kong",
    "Podo", "Sagwa", "Gyul", "Hobak", "Bam", "Dalgi", "Haru", "Byeol", "Nuri",
];

/// How often the town's channels are looked over, in seconds
/// ([`mind_the_town`]).
const MIND_EVERY: f32 = 0.5;

/// How soon after the last change to an account's sign another is taken, in
/// seconds: one asked sooner is let be and answered with what the sign says
/// (since 2026-12-06; each change is written to the database and told to
/// the whole channel).
const SIGN_AGAIN: f64 = 1.0;

/// A new player's name: "Mochi 482".
pub(crate) fn new_name() -> String {
    format!(
        "{} {}",
        NAMES[fastrand::usize(..NAMES.len())],
        fastrand::u16(100..1000)
    )
}

/// Hearing what devices ask, letting them in and passing their moves on:
/// what comes after it in a tick finds everyone let in that tick with their
/// body.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PlayerSystems;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Everyone>()
        .add_observer(gone)
        .add_observer(body_gone)
        .add_systems(Update, (mind_the_town, gather).chain().run_if(in_state(ServerState::Running)))
        .add_systems(
            PreUpdate,
            (hear, admit, moves)
                .chain()
                .in_set(PlayerSystems)
                .after(ServerSystems::Receive)
                .after(crate::accounts::answers)
                .run_if(in_state(ServerState::Running)),
        )
        // Once everything of the tick that seats anyone or stands them up
        // has run, the games' own too; and before replicon sends, as
        // everything that tells anything here has to be ([`tell`]).
        .add_systems(
            PostUpdate,
            (mind_passengers, tell_channels).chain().before(ServerSystems::Send).run_if(in_state(ServerState::Running)),
        );
}

/// A device that has asked to be told of its channel of the town
/// ([`Ask::Channel`], since 2026-11-21): one whose app knows how to read it.
#[derive(Component)]
pub(crate) struct Watching;

/// A device that has asked to be told who in its channel of the town sits
/// or lies on something ([`Ask::Resting`], since 2026-11-22): one whose app
/// knows how to draw it.
#[derive(Component)]
pub(crate) struct Posing;

/// A device that has asked to be told who in its channel of the town rides
/// one of its water slides ([`Ask::Slides`], since 2026-12-16): one whose
/// app knows the slides.
#[derive(Component)]
pub(crate) struct SeesSlides;

/// A device that has asked to be told which car each of those in its
/// channel of the town who are in theirs is in ([`Ask::Cars`], since
/// 2026-11-25): one whose app knows the cars there are.
#[derive(Component)]
pub(crate) struct Garaging;

/// A device that has asked to be told who in its channel of the town rides
/// in whose car ([`Ask::Passengers`], since 2026-12-03): one whose app
/// knows how to draw it.
#[derive(Component)]
pub(crate) struct Carpooling;

/// A device that has asked to be told where its search for a game stands
/// ([`Ask::Searching`], since 2026-11-30): one whose app shows it.
#[derive(Component)]
pub(crate) struct SeesSearch;

/// Whatever device plays `body_of` is told where its search for a game
/// stands, if its app asked to be ([`SeesSearch`]); an app from before is
/// told nothing of it.
pub(crate) fn tell_search(
    tells: &mut MessageWriter<ToClients<Tell>>,
    sees: &Query<(), With<SeesSearch>>,
    body_of: &Body,
    search: Search,
) {
    if let Some(client) = body_of.client
        && sees.contains(client)
    {
        tell(tells, client, Tell::Search(search));
    }
}

/// Who a player is: their account, in secure mode, or the hash of the
/// device's own sixteen bytes without it. The id everyone else sees them by.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Who(pub u64);

/// Who the device connected as `network` is, from what came with its
/// connection.
fn who(transport: &NetcodeServerTransport, network: &NetworkId, kept: bool) -> Option<Who> {
    let data = transport.user_data(network.get())?;
    if kept {
        // The login put the account in the token it signed.
        let id = u64::from_le_bytes(data[..8].try_into().ok()?);
        return (id != 0).then_some(Who(id));
    }
    let hash = Sha256::digest(&data[..16]);
    Some(Who(u64::from_le_bytes(hash[..8].try_into().ok()?)))
}

/// A device that has said hello, waiting to be let in once its protocol has
/// been checked and its account loaded.
#[derive(Component)]
struct Hello {
    venue: Venue,
    spot: Spot,
    /// The plot of the town it says the server last stood it by, if any
    /// since its app was opened ([`Ask::Hello`], [`stays`]).
    plot: Option<u8>,
}

/// A device whose account is being loaded.
#[derive(Component)]
struct Loading;

/// The body a device plays.
#[derive(Component)]
pub(crate) struct Plays(pub Entity);

/// A player's body, as the server keeps it: alongside what is sent of it.
#[derive(Component)]
pub(crate) struct Body {
    /// The device playing it, while one is connected.
    pub client: Option<Entity>,
    pub who: Who,
    pub room: Room,
    /// Where on the island it arrives: in the town, its seat in its channel.
    pub seat: u8,
    /// How many times the server has moved it. A device's moves say which
    /// arrival they are from, and those from before the last are dropped.
    pub arrival: u8,
    /// The town channel it was last in, to go back to.
    pub town: Option<u16>,
    /// What it has to spend: what the database last said, or without one, all
    /// there is of it.
    pub coins: u32,
    /// In its own car, in the town, as its device last said ([`Ask::Drive`],
    /// since 2026-11-21): for the rest of its channel to see the car.
    pub driving: bool,
    /// Which of its cars that is, as its device last said ([`Ask::Car`],
    /// since 2026-11-25): with none said, the one everyone begins with.
    pub car: Option<String>,
    /// Sitting or lying on something in the town, as its device last said
    /// ([`Ask::Rest`], since 2026-11-22): for the rest of its channel to
    /// see it so.
    pub pose: Option<Pose>,
    /// Riding the town's water slide numbered so, as its device last said
    /// ([`Ask::Slide`], since 2026-12-16): for the rest of its channel to
    /// see it lying in it.
    pub slide: Option<u8>,
    /// Seated in this game, the one numbered so, while it is still standing
    /// in the town, the game waiting for people (since 2026-11-30,
    /// `roundtown_net::search`): busy, and not free to go into another.
    pub searching: Option<(Minigame, u32)>,
    /// The title it wears under its name in the town, as its device last
    /// said and the server allowed ([`rank::Ask::Wear`], since 2026-12-03;
    /// `rank::Ranks::may_wear`): Newcomer until it says another. Kept
    /// nowhere but here, for as long as the body is.
    pub wears: Worn,
    /// Riding in the car someone else of its channel of the town drives
    /// ([`Ask::Ride`], since 2026-12-03; Hajun: "make it so anyone can
    /// ride the car you are riding with a proximity indicator so u ride
    /// together for the lobby"): for everyone in the channel to draw it in
    /// that car. For as long as that one drives and the two are in the
    /// channel ([`mind_passengers`]).
    pub rides: Option<Ride>,
    /// When it last got out of a car someone else drove, or was put out
    /// of one, in the server's seconds, until the step that took it out
    /// has been taken ([`steps_out`]).
    alit: Option<f64>,
    pace: Pace,
}

/// A seat in a car someone else drives ([`Body::rides`]): the body of
/// whoever drives it, and when the seat was taken, in the server's seconds,
/// which is the order a car's passengers are told in.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Ride {
    pub car: Entity,
    pub since: f64,
}

impl Body {
    /// A body the computer plays, in `seat` of `room`: no device, no coins.
    pub(crate) fn bot(room: Room, seat: u8, now: f64) -> Self {
        Self {
            client: None,
            who: Who(0),
            room,
            seat,
            arrival: 0,
            town: None,
            coins: 0,
            driving: false,
            car: None,
            pose: None,
            slide: None,
            searching: None,
            wears: Worn::Newcomer,
            rides: None,
            alit: None,
            pace: Pace::new(now),
        }
    }

    /// A person's body, played by the device `client`, the account `who`,
    /// in `seat` of `room`, with `coins` to spend, just arrived.
    pub(crate) fn person(client: Entity, who: Who, room: Room, seat: u8, town: Option<u16>, coins: u32, now: f64) -> Self {
        Self {
            client: Some(client),
            who,
            room,
            seat,
            arrival: 0,
            town,
            coins,
            driving: false,
            car: None,
            pose: None,
            slide: None,
            searching: None,
            wears: Worn::Newcomer,
            rides: None,
            alit: None,
            pace: Pace::new(now),
        }
    }

    /// The server has put the body where it stands now: whatever its device
    /// sent from before is from somewhere else, and dropped ([`moves`]), and
    /// what it has in hand to move with is counted afresh. The arrival its
    /// device is to send with its moves from now on.
    pub(crate) fn arrive(&mut self, now: f64) -> u8 {
        self.arrival = self.arrival.wrapping_add(1);
        self.pace = Pace::new(now);
        self.arrival
    }
}

/// The account a person's body is, as its owner chose it, kept apart from
/// the [`Member`] the body is sent as (since 2026-11-18): the two are one
/// but while a game has the body pass for someone else ([`Disguised`]).
/// Put on every person's body as it is let in ([`admit`]), and changed with
/// the name and the look ([`Ask::Profile`]). What the account's own device
/// is told of who it is ([`Tell::Welcome`]) and what is kept of it go by
/// this.
#[derive(Component, Clone, PartialEq, Debug)]
pub(crate) struct Account(pub Member);

/// The body passes for someone else, a game having put another [`Member`] on
/// it (Blend In's hider among the town's people, and every seeker too):
/// until the game takes it off, the account's own name and look are kept
/// off it, chosen anew or not ([`Ask::Profile`]); and every way out of a
/// game takes it off ([`undisguise`]).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Disguised;

/// Every person's account, apart from who their body passes for.
pub(crate) type Accounts<'w, 's> = Query<'w, 's, (&'static Account, Has<Disguised>)>;

/// Puts the account's own member back on `body` ([`Account`]) if a game has
/// it passing for someone else ([`Disguised`]), as it leaves the game,
/// however it leaves; and nothing if not, so that nobody in its room is
/// sent it again for nothing.
pub(crate) fn undisguise(commands: &mut Commands, body: Entity, accounts: &Accounts) {
    if let Ok((account, true)) = accounts.get(body) {
        commands.entity(body).insert(account.0.clone()).remove::<Disguised>();
    }
}

/// Who `body`, which wears `worn`, is by its account, going into another
/// game: the account's own member, put back on the body if a game had it
/// passing for someone else ([`undisguise`]), for the game it goes into to
/// seat it as. Someone out of a game of the four before it is over may go
/// straight from it into Bridge Wars or House Builder (`tables::Seat::out`,
/// since 2026-11-18), in whatever it had them wear.
pub(crate) fn themselves(commands: &mut Commands, body: Entity, accounts: &Accounts, worn: &Member) -> Member {
    undisguise(commands, body, accounts);
    accounts.get(body).map_or_else(|_| worn.clone(), |(account, _)| account.0.clone())
}

/// Tells `body`'s device to stand where the server has it, `spot` on
/// `venue`, as a fresh arrival: where it is to begin a game afresh from
/// ([`Tell::Arrive`]), and back there if it is anywhere else
/// ([`Tell::PutBack`]).
pub(crate) fn stand_where_it_is(tells: &mut MessageWriter<ToClients<Tell>>, body: &mut Body, spot: Spot, venue: Venue, now: f64) {
    let arrival = body.arrive(now);
    let Some(client) = body.client else {
        return;
    };
    tell(
        tells,
        client,
        Tell::Arrive {
            venue,
            seat: body.seat,
            spot: Some(spot),
            arrival,
        },
    );
    tell(tells, client, Tell::PutBack { arrival, spot });
}

/// What a body has in hand to move with: it is earned as time passes, at the
/// fastest a body could go, and spent as it goes. A move that costs more than
/// there is in hand could not have been made.
///
/// On the car, the same goes in the car's own space: walking and jumping on
/// it are walks and jumps. Getting on, the body can be anywhere on it, as the
/// server cannot tell where the car is; getting off, it can be no further
/// from where it got on than the car could have taken it in the time
/// between, and it run.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pace {
    /// When the last move was taken, in the server's seconds.
    at: f64,
    across: f32,
    up: f32,
    /// Where on the island the body got onto the car it is riding, and when:
    /// `None` off it, or on it since before the server knew it.
    boarded: Option<(Vec3, f64)>,
}

impl Pace {
    fn new(now: f64) -> Self {
        Self {
            at: now,
            across: BURST,
            up: BURST,
            boarded: None,
        }
    }

    /// Takes the move from `from` to `to` at `now`, if a body could have made
    /// it.
    fn take(&mut self, from: &Spot, to: &Spot, now: f64) -> bool {
        let since = (now - self.at).max(0.0) as f32;
        let across = (self.across + since * MOST_SPEED).min(BURST);
        let up = (self.up + since * MOST_RISE).min(BURST);
        let (a, b) = (from.translation(), to.translation());
        let on_the_car = b.length() <= cars::REACH;
        let in_the_world = b.x.abs().max(b.z.abs()) <= EDGE_OF_THE_WORLD;
        let mut spent = (0.0, 0.0);
        match (from.aboard, to.aboard) {
            // Getting on: anywhere on the car.
            (None, Some(_)) => {
                if !on_the_car {
                    return false;
                }
                self.boarded = Some((a, now));
            }
            // From one car onto another, the same.
            (Some(was), Some(is)) if was != is => {
                if !on_the_car {
                    return false;
                }
            }
            // Getting off: as far from where it got on as the car could have
            // gone since.
            (Some(_), None) => {
                let ridden = self.boarded.is_none_or(|(on, when)| {
                    let far = MOST_RIDE * (now - when).max(0.0) as f32 + BURST;
                    b.xz().distance(on.xz()) <= far
                });
                if !ridden || !in_the_world {
                    return false;
                }
                self.boarded = None;
            }
            // Within one space, the island's or the car's: a walk, a jump or
            // a fall, and on the car, never far from it.
            (_, is) => {
                let went = a.xz().distance(b.xz());
                let rose = (b.y - a.y).max(0.0);
                let kept = if is.is_some() { on_the_car } else { in_the_world };
                if went > across || rose > up || !kept {
                    return false;
                }
                spent = (went, rose);
            }
        }
        self.at = now;
        self.across = across - spent.0;
        self.up = up - spent.1;
        true
    }
}

/// Every player's body, by who they are, for as long as the body is kept.
#[derive(Resource, Default)]
pub(crate) struct Everyone(pub HashMap<Who, Entity>);

/// Everything sent to one device.
///
/// **A system that tells anything in `PostUpdate` is ordered
/// `.before(ServerSystems::Send)`.** replicon reads what has been told
/// and, a system later, drains it (`send_or_buffer`, then `send_locally`,
/// which a server runs every frame), and a system of ours with no order of
/// its own may be run between the two, by whatever order the schedule
/// happens to come out in: what it tells is then drained unread, and no
/// device ever hears it, with nothing in any log. It happened on
/// 2026-12-03: one more system in `PostUpdate` moved [`tell_channels`] and
/// `rank::rate_games` to between them, and no device was told its channel,
/// its plots, what anyone wears or what a game did to its rank. replicon's
/// own log shows it (`RUST_LOG=info,bevy_replicon=debug`: "sending message"
/// three times and then "writing message locally" twelve). A test reads
/// the server's source for it
/// (`whatever_is_added_to_post_update_is_before_replicon_sends`).
pub(crate) fn tell(tells: &mut MessageWriter<ToClients<Tell>>, client: Entity, tell: Tell) {
    tells.write(ToClients {
        targets: SendTargets::Single(ClientId::Client(client)),
        message: tell,
    });
}

/// What devices ask, apart from their moves and House Builder.
#[allow(clippy::too_many_arguments)]
fn hear(
    mut asks: MessageReader<FromClient<Ask>>,
    clients: Query<Option<&Plays>, With<ConnectedClient>>,
    mut bodies: Query<(&mut Body, &mut Spot, &mut Venue, &Member)>,
    accounts: Accounts,
    bags: Query<&crate::bag::Holds>,
    (mut towns, everyone): (ResMut<Towns>, Res<Everyone>),
    bank: Res<Bank>,
    mut social: ResMut<Social>,
    time: Res<Time>,
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
    mut signed: Local<HashMap<u64, f64>>,
) {
    for ask in asks.read() {
        let Some(client) = ask.client_id.entity() else {
            continue;
        };
        let Ok(plays) = clients.get(client) else {
            continue;
        };
        match (&ask.message, plays) {
            (Ask::Hello { venue, spot, plot }, None) => {
                commands.entity(client).insert(Hello {
                    venue: *venue,
                    spot: *spot,
                    plot: *plot,
                });
            }
            (Ask::Travel(to), Some(&Plays(body))) => {
                let Ok((mut body_of, spot, venue, member)) = bodies.get_mut(body) else {
                    continue;
                };
                let (room, seat) = match (to, body_of.room) {
                    // A game of Bridge Wars is its own to leave (`arena`),
                    // and so is a table (`tables`).
                    (_, Room::Arena(_) | Room::Table(..)) => continue,
                    // Home: a room of your own.
                    (Venue::Home, Room::Town(_)) => {
                        towns.away(body);
                        (Room::Home(member.id), 0)
                    }
                    (Venue::Home, Room::Home(_)) => (Room::Home(member.id), 0),
                    (Venue::Town, Room::Home(_)) => {
                        let (channel, seat) = towns.sit(body, body_of.who.0, body_of.town);
                        body_of.town = Some(channel);
                        (Room::Town(channel), seat)
                    }
                    _ => {
                        tell(&mut tells, client, Tell::Refused(Refusal::Busy));
                        continue;
                    }
                };
                move_to(
                    &mut commands,
                    &mut tells,
                    body,
                    (body_of, spot, venue),
                    room,
                    *to,
                    seat,
                    time.elapsed_secs_f64(),
                );
            }
            // Who they are, as they chose: kept with the account, and told
            // to everyone in the room by their member record being
            // replaced, and to them again as a welcome. Not while a game
            // has them passing for someone else ([`Disguised`]): then the
            // account has it, and the body is sent it as the game ends.
            (Ask::Profile { name, look }, Some(&Plays(body))) => {
                let (Some(name), true) = (profile::name(name), profile::look(look)) else {
                    warn!("{client:?} sent a name or a look that is no good: {name:?}, {look:?}");
                    continue;
                };
                let Ok((_, _, _, member)) = bodies.get(body) else {
                    continue;
                };
                let (account, disguised) = match accounts.get(body) {
                    Ok((account, disguised)) => (account.0.clone(), disguised),
                    Err(_) => (member.clone(), false),
                };
                // The tag that goes with the name: their own, unless
                // someone of that name has it, and then another (`social`),
                // so that no two accounts have both the same.
                let Some(tag) = social.rename(account.id, &name) else {
                    warn!("{} cannot be called {name}: every tag of that name is taken", account.id);
                    continue;
                };
                let member = Member {
                    name,
                    look: look.clone(),
                    ..account
                };
                info!("{} is now {}#{tag}, a {}", member.id, member.name, member.look);
                bank.profile(member.id, &member.name, &member.look, tag);
                commands.entity(body).insert(Account(member.clone()));
                if !disguised {
                    commands.entity(body).insert(member.clone());
                }
                // The name on their plot's sign is to be the new one
                // ([`Tell::Plots`], once the body has it).
                if let Some(channel) = towns.channel_of(body) {
                    towns.stir(channel);
                }
                tell(&mut tells, client, Tell::Welcome { me: member });
            }
            // What the sign on their plot is to say: their name and the word
            // they chose (`land::Ask::Place`, since later on 2026-12-06), or
            // words of their own (`land::Ask::Sign`, that morning), only
            // while signs may be written on (`land::WORDS`, off since):
            // otherwise nothing is done and nothing answered, as with a
            // line of chat typed; held to the rule here whatever their
            // device's box let through (`land::sign`: cleaned, measured,
            // refused with a swear word in it). Their own and nobody
            // else's, there being no other to name; kept with the account,
            // and the channel their plot is in told at once, as of anything
            // else about whose a plot is ([`tell_channels`]). Answered
            // either way, for the box to go or to say why not; and within
            // a second of the last change let be ([`SIGN_AGAIN`]), answered
            // with what the sign says.
            (Ask::Land(asked), Some(&Plays(body))) => {
                use roundtown_net::land::{self, Sign};
                let asked_for = match asked {
                    land::Ask::Place(place) => Ok(Sign::Says(*place)),
                    land::Ask::Sign(words) if land::WORDS => land::sign(words).map(|words| words.map_or_else(Sign::default, Sign::Words)),
                    land::Ask::Sign(_) => {
                        debug!("{client:?} asked for words of its own on its sign, which may not be written");
                        continue;
                    }
                };
                let Ok((body_of, ..)) = bodies.get(body) else {
                    continue;
                };
                let who = body_of.who.0;
                let now = time.elapsed_secs_f64();
                let written = match asked_for {
                    Ok(_) if signed.get(&who).is_some_and(|&then| now - then < SIGN_AGAIN) => {
                        debug!("{who}'s sign asked again too soon, and let be");
                        Ok(towns.sign_of(who))
                    }
                    Ok(sign) => {
                        if towns.write(who, sign.clone()) {
                            info!("{who}'s sign says {sign:?}");
                            bank.keep_sign(who, sign.clone());
                            if let Some(channel) = towns.channel_of(body) {
                                towns.stir(channel);
                            }
                            signed.retain(|_, then| now - *then < SIGN_AGAIN);
                            signed.insert(who, now);
                        }
                        Ok(sign)
                    }
                    Err(why) => {
                        warn!("{who}'s sign cannot say what {client:?} sent ({why:?})");
                        Err(why)
                    }
                };
                tell(&mut tells, client, Tell::Land(land::Tell::Signed(written)));
            }
            // Fallen off the town into the void: back where its seat
            // arrives, as a fresh arrival, so that the leap back is not a
            // move to be checked and undone.
            (Ask::Respawn, Some(&Plays(body))) => {
                let Ok((body_of, spot, venue, _)) = bodies.get_mut(body) else {
                    continue;
                };
                let (room, seat) = (body_of.room, body_of.seat);
                // In a game of Bridge Wars a fall is a death, which the
                // game answers (`arena`); at a table, its game answers it
                // as it will (`tables`).
                if matches!(room, Room::Arena(_) | Room::Table(..)) {
                    continue;
                }
                if !matches!(room, Room::Town(_)) {
                    tell(&mut tells, client, Tell::Refused(Refusal::Busy));
                    continue;
                }
                move_to(
                    &mut commands,
                    &mut tells,
                    body,
                    (body_of, spot, venue),
                    room,
                    Venue::Town,
                    seat,
                    time.elapsed_secs_f64(),
                );
            }
            // A punch landed on someone in the room: their device is told
            // to knock them back from the puncher, if the two are near
            // enough for it where each last said it was. On a bus, each is
            // a place on the bus, and off it on the island: in different
            // spaces there is no telling, and the punch is taken as it is.
            (Ask::Punch { who, running }, Some(&Plays(body))) => {
                let Ok((hitter, from, on, member)) = bodies.get(body) else {
                    continue;
                };
                let (room, from, on, by) = (hitter.room, *from, *on, member.id);
                // In a game of Bridge Wars the punch wounds as well, and
                // the game deals it (`arena`); at a table, its game judges
                // every punch, on people and on the computer's alike
                // (`tables`).
                if matches!(room, Room::Arena(_) | Room::Table(..)) {
                    continue;
                }
                let victim = bodies.iter().find_map(|(other, spot, venue, member)| {
                    (member.id == *who && other.room == room && *venue == on)
                        .then_some((other.client, *spot))
                });
                let Some((Some(their_device), spot)) = victim else {
                    continue;
                };
                let near = match (from.aboard, spot.aboard) {
                    (a, b) if a == b => from.translation().xz().distance(spot.translation().xz()) <= PUNCH_REACH,
                    _ => true,
                };
                if !near {
                    continue;
                }
                tell(
                    &mut tells,
                    their_device,
                    Tell::Knocked {
                        by,
                        from,
                        running: *running,
                        blown: false,
                        giant: false,
                    },
                );
            }
            // An app that reads what is said of its channel of the town:
            // told from here on ([`tell_channels`]), and at once if it is
            // in one already. Said before it is let in, as a rule, and its
            // being seated is what tells it first.
            (Ask::Channel, plays) => {
                commands.entity(client).insert(Watching);
                if let Some(&Plays(body)) = plays
                    && let Ok((body_of, ..)) = bodies.get(body)
                    && let Room::Town(channel) = body_of.room
                {
                    towns.stir(channel);
                }
            }
            // Into its own car, or out of it: in the town alone, where the
            // car is to be had, and the rest of its channel is told. Into
            // it only if it owns that car (`bag`, since 2026-11-21): the one
            // it said ([`Ask::Car`]), or the one everyone begins with, which
            // everyone has who has not sold it.
            (Ask::Drive(on), Some(&Plays(body))) => {
                let Ok((mut body_of, ..)) = bodies.get_mut(body) else {
                    continue;
                };
                let car = body_of.car.clone().unwrap_or_else(|| bag::CAR.to_string());
                if *on && bags.get(body).is_ok_and(|holds| holds.bag.count(&car) == 0) {
                    continue;
                }
                if let Room::Town(channel) = body_of.room
                    && body_of.driving != *on
                {
                    body_of.driving = *on;
                    // Into its own, it is out of anyone else's.
                    body_of.rides = None;
                    towns.stir(channel);
                }
            }
            // An app that draws who sits and who lies: told from here on
            // ([`tell_channels`]), and at once if it is in a channel
            // already, as of the channel itself.
            (Ask::Resting, plays) => {
                commands.entity(client).insert(Posing);
                if let Some(&Plays(body)) = plays
                    && let Ok((body_of, ..)) = bodies.get(body)
                    && let Room::Town(channel) = body_of.room
                {
                    towns.stir(channel);
                }
            }
            // Sat or lain down on something, or up again: in the town
            // alone, where there is anything to rest on, and the rest of
            // its channel is told. Where it rests is where its body is,
            // which its moves say as they always did.
            (Ask::Rest(pose), Some(&Plays(body))) => {
                let Ok((mut body_of, ..)) = bodies.get_mut(body) else {
                    continue;
                };
                if let Room::Town(channel) = body_of.room
                    && body_of.pose != *pose
                {
                    body_of.pose = *pose;
                    towns.stir(channel);
                }
            }
            // An app that draws who rides in whose car: told from here on
            // ([`tell_channels`]), and at once if it is in a channel
            // already.
            (Ask::Passengers, plays) => {
                commands.entity(client).insert(Carpooling);
                if let Some(&Plays(body)) = plays
                    && let Ok((body_of, ..)) = bodies.get(body)
                    && let Room::Town(channel) = body_of.room
                {
                    towns.stir(channel);
                }
            }
            // Into the car of someone of its channel of the town who is
            // driving it, or out of the one it rode in (since 2026-12-03):
            // on its feet, near enough, and a seat left in it
            // ([`may_ride`]). The channel is told who rides with whom
            // ([`Tell::Passengers`]), which is how its own device hears
            // that it is in.
            (Ask::Ride(with), Some(&Plays(body))) => {
                let now = time.elapsed_secs_f64();
                let car = with.and_then(|who| everyone.0.get(&Who(who)).copied()).filter(|&driver| driver != body);
                // The car asked for: who drives it, where, and how many
                // ride in it already, the one asking not counted.
                let asked = car.and_then(|driver| {
                    let (driver_of, at, ..) = bodies.get(driver).ok()?;
                    let riders = bodies.iter().filter(|(other, ..)| other.rides.is_some_and(|ride| ride.car == driver)).count();
                    Some((driver, driver_of.room, driver_of.driving, *at, riders))
                });
                let Ok((mut body_of, spot, ..)) = bodies.get_mut(body) else {
                    continue;
                };
                let Room::Town(channel) = body_of.room else {
                    continue;
                };
                let rides = match (with, asked) {
                    (None, _) => None,
                    (Some(_), Some((driver, room, driving, at, riders))) => {
                        // In it already: there it stays.
                        let in_it = body_of.rides.filter(|ride| ride.car == driver);
                        let riders = riders - usize::from(in_it.is_some());
                        if !(room == body_of.room && driving && may_ride(&body_of, &spot, &at, riders)) {
                            continue;
                        }
                        Some(in_it.unwrap_or(Ride { car: driver, since: now }))
                    }
                    // Nobody here by that name: as it was.
                    (Some(_), None) => continue,
                };
                if body_of.rides != rides {
                    if rides.is_none() {
                        body_of.alit = Some(now);
                    }
                    body_of.rides = rides;
                    // Where it gets out is where the car has taken it.
                    body_of.pace = Pace::new(now);
                    towns.stir(channel);
                }
            }
            // An app that knows the cars there are: told from here on which
            // car each driver in its channel is in ([`tell_channels`]), and
            // at once if it is in a channel already.
            (Ask::Cars, plays) => {
                commands.entity(client).insert(Garaging);
                if let Some(&Plays(body)) = plays
                    && let Ok((body_of, ..)) = bodies.get(body)
                    && let Room::Town(channel) = body_of.room
                {
                    towns.stir(channel);
                }
            }
            // An app that shows where its search for a game stands: told
            // from here on (`roundtown_net::search`).
            (Ask::Searching, _) => {
                commands.entity(client).insert(SeesSearch);
            }
            // An app that draws who rides the water slides: told from here
            // on ([`tell_channels`]), and at once if it is in a channel
            // already (since 2026-12-16).
            (Ask::Slides, plays) => {
                commands.entity(client).insert(SeesSlides);
                if let Some(&Plays(body)) = plays
                    && let Ok((body_of, ..)) = bodies.get(body)
                    && let Room::Town(channel) = body_of.room
                {
                    towns.stir(channel);
                }
            }
            // On a water slide, or off it: in the town alone, which has
            // them, and one of as many as there may be; the rest of its
            // channel is told. Where it is is where its body is, which its
            // moves say as they always did.
            (Ask::Slide(slide), Some(&Plays(body))) => {
                let Ok((mut body_of, ..)) = bodies.get_mut(body) else {
                    continue;
                };
                let slide = slide.filter(|&slide| slide < MOST_SLIDES);
                if let Room::Town(channel) = body_of.room
                    && body_of.slide != slide
                {
                    body_of.slide = slide;
                    towns.stir(channel);
                }
            }
            // Which car it is in, or is getting into: a car there is, and
            // the rest of its channel is told if it is in it now. Whether
            // it owns it is asked as it gets in ([`Ask::Drive`]).
            (Ask::Car(car), Some(&Plays(body))) => {
                let Ok((mut body_of, ..)) = bodies.get_mut(body) else {
                    continue;
                };
                if bag::thing(car).is_none_or(|thing| thing.group != bag::Group::Vehicles) {
                    continue;
                }
                if body_of.car.as_deref() != Some(car.as_str()) {
                    body_of.car = Some(car.clone());
                    if body_of.driving
                        && let Room::Town(channel) = body_of.room
                    {
                        towns.stir(channel);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Tells every device in a channel of the town that something has changed
/// in, and that asked to be told ([`Watching`]), of everyone in it: who
/// is in the town on which plot, and who is in their own car
/// ([`Tell::Channel`]), the whole channel each time, 48 at the most;
/// and whose every plot of the channel is ([`Tell::Plots`], since
/// 2026-11-23: all 48, those away in a game and those nobody here has
/// among them, by the name each account goes by). And each that asked that
/// too ([`Posing`]), who in it sits or lies on something
/// ([`Tell::Resting`], [`resting_in`]), and who rides its water slides
/// ([`SeesSlides`], [`Tell::Sliding`], [`sliding_in`]); and each that asked that
/// ([`Garaging`], since 2026-11-25), which car each driver is in
/// ([`Tell::Cars`], [`cars_in`]). And each that said what its own player
/// wears (`rank::Ask::Wear`, since 2026-12-03), the title everyone in it
/// wears under their name but Newcomer ([`rank::Tell::Wears`],
/// `Ranks::wearing`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn tell_channels(
    mut towns: ResMut<Towns>,
    bodies: Query<(&Body, &Member)>,
    accounts: Query<&Account>,
    watching: Query<(), With<Watching>>,
    posing: Query<(), With<Posing>>,
    sees_slides: Query<(), With<SeesSlides>>,
    garaging: Query<(), With<Garaging>>,
    carpooling: Query<(), With<Carpooling>>,
    ranks: Res<Ranks>,
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    // Looked at before it is taken: nothing is written on a tick nothing
    // has changed in.
    if !towns.is_stirred() {
        return;
    }
    for channel in towns.take_stirred() {
        let seated = towns.seated(channel);
        let (everyone, devices) = channel_of(&seated, |body| bodies.get(body).ok());
        let resting = resting_in(&seated, |body| bodies.get(body).ok());
        let sliding = sliding_in(&seated, |body| bodies.get(body).ok());
        let cars = cars_in(&seated, |body| bodies.get(body).ok());
        let riding = passengers_in(&seated, |body| bodies.get(body).ok());
        let named = |body: Entity| accounts.get(body).ok().map(|account| (account.0.name.clone(), account.0.look.clone()));
        let deeds = towns.deeds(channel, named);
        // Worked out only if anyone here is to be told it.
        let mut wears: Option<Vec<rank::Wearing>> = None;
        for device in devices {
            if watching.contains(device) {
                tell(&mut tells, device, Tell::Channel(everyone.clone()));
                tell(&mut tells, device, Tell::Plots(deeds.clone()));
            }
            if posing.contains(device) {
                tell(&mut tells, device, Tell::Resting(resting.clone()));
            }
            if sees_slides.contains(device) {
                tell(&mut tells, device, Tell::Sliding(sliding.clone()));
            }
            if garaging.contains(device) {
                tell(&mut tells, device, Tell::Cars(cars.clone()));
            }
            if carpooling.contains(device) {
                tell(&mut tells, device, Tell::Passengers(riding.clone()));
            }
            if ranks.sees_titles(device) {
                let wears = wears.get_or_insert_with(|| {
                    let people = seated.iter().filter_map(|&(_, body)| bodies.get(body).ok()).map(|(body, member)| (member.id, body.wears));
                    ranks.wearing(people, crate::rank::unix_now())
                });
                tell(&mut tells, device, Tell::Rank(rank::Tell::Wears(wears.clone())));
            }
        }
    }
}

/// Everyone seated in a channel who is in their own car, and which, as
/// they are told of ([`Driver`]), given each taken seat and the body in it
/// and what is known of a body: the car each said, or the one everyone
/// begins with.
fn cars_in<'a>(seated: &[(u8, Entity)], known: impl Fn(Entity) -> Option<(&'a Body, &'a Member)>) -> Vec<Driver> {
    seated
        .iter()
        .filter_map(|&(_, body)| known(body))
        .filter(|(body, _)| body.driving)
        .map(|(body, member)| Driver {
            who: member.id,
            car: body.car.clone().unwrap_or_else(|| bag::CAR.to_string()),
        })
        .collect()
}

/// Everyone seated in a channel who rides in a car someone else drives,
/// as they are told of ([`Passenger`]), given each taken seat and the body
/// in it and what is known of a body: in the order they got in, which is
/// the order their names stand over the car in. Nobody, most of the time.
fn passengers_in<'a>(seated: &[(u8, Entity)], known: impl Fn(Entity) -> Option<(&'a Body, &'a Member)>) -> Vec<Passenger> {
    let mut riding: Vec<(f64, Passenger)> = seated
        .iter()
        .filter_map(|&(_, body)| known(body))
        .filter_map(|(body, member)| {
            let ride = body.rides?;
            let (_, driver) = known(ride.car)?;
            Some((ride.since, Passenger { who: member.id, with: driver.id }))
        })
        .collect();
    riding.sort_by(|a, b| a.0.total_cmp(&b.0));
    riding.into_iter().map(|(_, passenger)| passenger).collect()
}

/// Whether `body`, standing at `spot`, may be let into a car whose driver
/// is at `driver`, with `riders` riding in it already: on its feet, out of
/// its own car and off anything it sat on, neither of the two on a bus,
/// whose places are in the bus's own space, and near enough with a seat
/// left (`cars::may_board`).
fn may_ride(body: &Body, spot: &Spot, driver: &Spot, riders: usize) -> bool {
    !body.driving
        && body.pose.is_none()
        && spot.aboard.is_none()
        && driver.aboard.is_none()
        && cars::may_board(spot.translation(), driver.translation(), riders)
}

/// Whether `rider` may go on riding in the car of `driver`, whose body it
/// is if it is still there: for as long as that one drives it, the two of
/// them in one channel of the town, and the rider neither in a car of its
/// own nor sat on anything.
fn still_rides(rider: &Body, driver: Option<&Body>) -> bool {
    driver.is_some_and(|driver| driver.driving && matches!(rider.room, Room::Town(_)) && driver.room == rider.room)
        && !rider.driving
        && rider.pose.is_none()
}

/// Puts out of a car whoever can no longer be riding in it
/// ([`still_rides`]): its driver has got out, gone into a game or another
/// channel, or gone altogether, or the rider has. The channel is told, and
/// the rider's own device hears it as everyone does. Before the channels
/// are told ([`tell_channels`]), once everything of the tick that moves
/// anyone has run. Nothing is written while nobody rides, which is nearly
/// always.
fn mind_passengers(mut bodies: Query<(Entity, &mut Body)>, time: Res<Time>, mut towns: ResMut<Towns>) {
    let out: Vec<Entity> = bodies
        .iter()
        .filter(|(_, body)| body.rides.is_some_and(|ride| !still_rides(body, bodies.get(ride.car).ok().map(|(_, driver)| driver))))
        .map(|(rider, _)| rider)
        .collect();
    for rider in out {
        let Ok((_, mut body)) = bodies.get_mut(rider) else {
            continue;
        };
        body.rides = None;
        body.alit = Some(time.elapsed_secs_f64());
        body.pace = Pace::new(time.elapsed_secs_f64());
        if let Room::Town(channel) = body.room {
            towns.stir(channel);
        }
    }
}

/// Everyone seated in a channel who sits or lies on something, as they are
/// told of ([`Posed`]), given each taken seat and the body in it and what
/// is known of a body. Nobody, most of the time.
fn resting_in<'a>(seated: &[(u8, Entity)], known: impl Fn(Entity) -> Option<(&'a Body, &'a Member)>) -> Vec<Posed> {
    seated
        .iter()
        .filter_map(|&(_, body)| known(body))
        .filter_map(|(body, member)| Some(Posed { who: member.id, pose: body.pose? }))
        .collect()
}

/// Everyone seated in a channel who rides a water slide, and which, as they
/// are told of ([`Slider`]), given each taken seat and the body in it and
/// what is known of a body. Nobody, most of the time.
fn sliding_in<'a>(seated: &[(u8, Entity)], known: impl Fn(Entity) -> Option<(&'a Body, &'a Member)>) -> Vec<Slider> {
    seated
        .iter()
        .filter_map(|&(_, body)| known(body))
        .filter_map(|(body, member)| Some(Slider { who: member.id, slide: body.slide? }))
        .collect()
}

/// Everyone seated in a channel, as they are told of ([`Seated`]), and the
/// devices playing them, given each taken seat and the body in it and what
/// is known of a body. A body that is gone is left out.
fn channel_of<'a>(
    seated: &[(u8, Entity)],
    known: impl Fn(Entity) -> Option<(&'a Body, &'a Member)>,
) -> (Vec<Seated>, Vec<Entity>) {
    let mut everyone = Vec::new();
    let mut devices = Vec::new();
    for &(seat, body) in seated {
        let Some((body, member)) = known(body) else {
            continue;
        };
        everyone.push(Seated {
            who: member.id,
            seat,
            driving: body.driving,
        });
        devices.extend(body.client);
    }
    (everyone, devices)
}

/// Puts `body` in `room`, on `venue` where `seat` arrives, and tells its
/// device so.
#[allow(clippy::too_many_arguments)]
pub(crate) fn move_to(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    entity: Entity,
    body: (Mut<Body>, Mut<Spot>, Mut<Venue>),
    room: Room,
    to: Venue,
    seat: u8,
    now: f64,
) {
    place(commands, tells, entity, body, room, to, seat, None, now);
}

/// Puts `body` in `room`, on `venue`: where `seat` arrives there, or, with an
/// `at`, standing there. Tells its device so.
#[allow(clippy::too_many_arguments)]
pub(crate) fn place(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    entity: Entity,
    (mut body, mut spot, mut venue): (Mut<Body>, Mut<Spot>, Mut<Venue>),
    room: Room,
    to: Venue,
    seat: u8,
    at: Option<Spot>,
    now: f64,
) {
    // Everyone the server puts anywhere is a person: in the town, in
    // front of their own plot, facing it (`land::arrival`, since
    // 2026-12-06; in the middle of it from 2026-11-20 until then).
    *spot = at.unwrap_or_else(|| {
        let (at, turn) = arrival_of_a_person(to, usize::from(seat));
        Spot::of(at, turn)
    });
    venue.set_if_neq(to);
    body.seat = seat;
    body.arrival = body.arrival.wrapping_add(1);
    body.pace = Pace::new(now);
    if body.room != room {
        body.room = room;
        // Out of its own car, which is the town's alone and which its
        // device gets out of as it is sent to any other island; from one
        // channel of the town to another it stays in it. And up from
        // whatever it sat or lay on, which stayed where it was; and off a
        // water slide, which its device gets off as it leaves the town.
        if !matches!(room, Room::Town(_)) {
            body.driving = false;
        }
        body.pose = None;
        body.slide = None;
        commands.entity(entity).insert(InRoom(room));
        if let Some(client) = body.client {
            commands.entity(client).insert(ClientRoom(room));
        }
    }
    if let Some(client) = body.client {
        tell(
            tells,
            client,
            Tell::Arrive {
                venue: to,
                seat,
                spot: at,
                arrival: body.arrival,
            },
        );
    }
}

/// Whether a device let into the town is left standing where it says it
/// stands, and not stood where its plot arrives (`land::arrival`): only
/// when it `said` it is in the town, by the plot the server last stood it
/// by (`had`: [`Ask::Hello`]'s `plot`), and that is the plot it has now,
/// **kept for it all the while** (`seating`, `Towns::seat`). So someone
/// whose phone only put the app away, back within `land::GRACE`, is where
/// they were, their land as it was. And **whoever is seated afresh is
/// stood at their own arrival, wherever they said they were**: back after
/// their plot was let go of, the channel's plots thrown again since, or
/// seated in another channel; and so is a device whose app has only just
/// been opened, which stands where it guessed its plot to be before any
/// server said, however far it has walked from there since, whether or
/// not a plot was kept for it (`had` none: closed and opened again within
/// the while, it has a plot kept and stands by some other).
///
/// Until 2026-12-06 a device was left wherever it said it stood unless
/// that was within two metres of the middle of some plot
/// (`land::just_arrived`, a guess at "has only just opened"), which left
/// on someone else's land, or on nobody's, whoever had walked two metres
/// before the server answered, and whoever was back after their plot had
/// been given up (Hajun, 2026-12-05: "there was a bug where soemtime when i
/// open the app, i would be standing on a plot that is not my plot, so fix
/// that"; `docs/online.md` has how each was seen). Nothing a device says
/// here gets it anything a walk would not: where it stands in the town is
/// its own to say (`moves`).
fn stays(said: Venue, had: Option<u8>, seating: Seating) -> bool {
    said == Venue::Town && seating.kept && had == Some(seating.plot)
}

/// The room a device that says it is on `venue` is let into, its seat
/// there, and whether it is left standing where it says it stands: the
/// town, by the plot it says it was last stood by (`had`) if that is its
/// plot still ([`stays`]), or home, where it already is. Anywhere else, the
/// middle of a game of House Builder or Bridge Wars, or of one of the four
/// played at tables (2026-11-18), that it was playing offline, it is
/// brought to the town: online, a game is the server's, and whoever is
/// back for a game of the server's finds it by their body, which the game
/// kept for them ([`admit`]).
fn room_for(
    (venue, had): (Venue, Option<u8>),
    id: u64,
    body: Entity,
    rather: Option<u16>,
    towns: &mut Towns,
) -> (Room, Venue, u8, bool) {
    match venue {
        Venue::Home => (Room::Home(id), venue, 0, true),
        Venue::Town
        | Venue::Lobby
        | Venue::Plot(_)
        | Venue::Arena(_)
        | Venue::BlendIn
        | Venue::KnockOff
        | Venue::BridgeRace
        | Venue::LastStand => {
            let seating = towns.seat(body, id, rather);
            (Room::Town(seating.channel), Venue::Town, seating.plot, stays(venue, had, seating))
        }
    }
}

/// Lets in every device that has said hello and whose protocol matches: the
/// body it had, if it dropped and came back while that was kept, or a new one
/// where it says it is, once its account has been loaded.
#[allow(clippy::too_many_arguments)]
fn admit(
    hellos: Query<
        (Entity, &Hello, &NetworkId, Has<Loading>),
        (With<AuthorizedClient>, Without<Plays>),
    >,
    transport: Res<NetcodeServerTransport>,
    bank: Res<Bank>,
    mut loaded: MessageReader<Loaded>,
    mut everyone: ResMut<Everyone>,
    mut bodies: Query<(&mut Body, &mut Spot, &mut Venue, &Member)>,
    accounts: Accounts,
    mut towns: ResMut<Towns>,
    mut games: ResMut<Games>,
    mut arenas: ResMut<Arenas>,
    mut tables: ResMut<Tables>,
    mut social: ResMut<Social>,
    time: Res<Time>,
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    let mut records: HashMap<u64, Option<Record>> = loaded
        .read()
        .map(|loaded| (loaded.id, loaded.record.clone()))
        .collect();
    for (client, hello, network, loading) in &hellos {
        let Some(who) = who(&transport, network, bank.kept()) else {
            commands.entity(client).despawn();
            continue;
        };

        // Back again: the body is still here.
        if let Some(&body) = everyone.0.get(&who)
            && let Ok((mut kept, mut spot, venue, member)) = bodies.get_mut(body)
        {
            // Still connected from before, as far as the server knows: that
            // connection is the one that has gone.
            if let Some(old) = kept.client.replace(client)
                && old != client
            {
                commands.entity(old).try_despawn();
            }
            commands
                .entity(client)
                .insert((Plays(body), who, ClientRoom(kept.room)))
                .remove::<(Hello, Loading)>();
            commands.entity(body).insert(NotFor(client));
            // This device has heard nothing of its friends yet, though the
            // account may never have been seen to leave.
            social.connected(who.0);
            let member = member.clone();
            // Who the account is, whoever a game has its body passing for
            // ([`Account`]): told the disguise, the device would take it
            // for a name it had not chosen, and change the account's to
            // its own again ([`Ask::Profile`]), over the disguise.
            let me = accounts.get(body).map_or_else(|_| member.clone(), |(account, _)| account.0.clone());
            tell(&mut tells, client, Tell::Welcome { me });
            tell(&mut tells, client, Tell::Balance(kept.coins));
            let in_game = matches!(kept.room, Room::Game(_) | Room::Arena(_) | Room::Table(..));
            // A table of one of the four games kept the body in its seat,
            // and says what becomes of whoever is back for it, as Bridge
            // Wars does (`Tables::returns`): carrying on where it stands,
            // put back in the game, which its table begins afresh on it
            // (`tables`, as it next runs), or given up, below.
            if let Room::Table(game, _) = kept.room {
                match tables.returns(kept.room, body, hello.venue == game.venue()) {
                    // The app was only put away: it carries on, where it
                    // says it stands if that is where the server had it or
                    // a step from there, and otherwise where the server has
                    // it, as in Bridge Wars.
                    tables::Return::Resume => {
                        let near = hello.spot.aboard.is_none()
                            && hello.spot.translation().distance(spot.translation()) <= BURST;
                        if near {
                            *spot = hello.spot;
                            let arrival = kept.arrive(now);
                            tell(
                                &mut tells,
                                client,
                                Tell::Arrive {
                                    venue: *venue,
                                    seat: kept.seat,
                                    spot: Some(*spot),
                                    arrival,
                                },
                            );
                        } else {
                            stand_where_it_is(&mut tells, &mut kept, *spot, *venue, now);
                        }
                        info!("{} is back, in {:?}, and carries on", member.name, kept.room);
                        continue;
                    }
                    tables::Return::Back { seat } => {
                        info!("{} is back, put back in seat {seat} of {:?}", member.name, kept.room);
                        continue;
                    }
                    tables::Return::GiveUp => {}
                }
            }
            // A game of Bridge Wars kept the body in its seat, and says
            // what becomes of whoever is back for it (`Arenas::returns`).
            if let Room::Arena(_) = kept.room {
                // (On the map its game is played on, since later on
                // 2026-12-11.)
                let map = arenas.map_of(kept.room).unwrap_or_default();
                match arenas.returns(kept.room, body, hello.venue == Venue::Arena(map)) {
                    // The app was only put away: it carries on, where it
                    // says it stands if that is where the server had it or
                    // a step from there, and otherwise where the server
                    // has it, the body having stood again on its island
                    // since.
                    Return::Resume => {
                        let near = hello.spot.aboard.is_none()
                            && hello.spot.translation().distance(spot.translation()) <= BURST;
                        if near {
                            *spot = hello.spot;
                        }
                        kept.arrival = kept.arrival.wrapping_add(1);
                        kept.pace = Pace::new(now);
                        tell(
                            &mut tells,
                            client,
                            Tell::Arrive {
                                venue: Venue::Arena(map),
                                seat: kept.seat,
                                spot: Some(*spot),
                                arrival: kept.arrival,
                            },
                        );
                        if !near {
                            tell(
                                &mut tells,
                                client,
                                Tell::PutBack {
                                    arrival: kept.arrival,
                                    spot: *spot,
                                },
                            );
                        }
                        info!("{} is back, in {:?}, and carries on", member.name, kept.room);
                        continue;
                    }
                    // The app was closed and opened again, or its player
                    // died while it was away: the game begun afresh on
                    // it, standing where the body stands.
                    Return::Back { seat, metres, compass } => {
                        // (And what its Black Market sells, since
                        // 2026-12-13: a seat given back has its game, and
                        // the game its stock.)
                        let stock = arenas.stock_of(kept.room).unwrap_or_else(roundtown_net::bridge_wars::black::unsaid);
                        tell(&mut tells, client, Tell::Back { seat, metres, compass, map, stock });
                        kept.arrival = kept.arrival.wrapping_add(1);
                        kept.pace = Pace::new(now);
                        tell(
                            &mut tells,
                            client,
                            Tell::Arrive {
                                venue: Venue::Arena(map),
                                seat: kept.seat,
                                spot: Some(*spot),
                                arrival: kept.arrival,
                            },
                        );
                        tell(
                            &mut tells,
                            client,
                            Tell::PutBack {
                                arrival: kept.arrival,
                                spot: *spot,
                            },
                        );
                        info!("{} is back, put back in seat {seat} of {:?}", member.name, kept.room);
                        continue;
                    }
                    // Nothing to come back to: the seat is given up, below.
                    Return::GiveUp => {}
                }
            }
            let still_playing = matches!(kept.room, Room::Game(_)) && matches!(hello.venue, Venue::Lobby | Venue::Plot(_));
            if in_game && still_playing {
                // Back into the game of House Builder it was in.
                tell(&mut tells, client, Tell::Joined { seat: kept.seat });
                kept.arrival = kept.arrival.wrapping_add(1);
                kept.pace = Pace::new(now);
                tell(
                    &mut tells,
                    client,
                    Tell::Arrive {
                        venue: *venue,
                        seat: kept.seat,
                        spot: Some(*spot),
                        arrival: kept.arrival,
                    },
                );
                info!("{} is back, in {:?}", member.name, kept.room);
                continue;
            }
            if in_game {
                // It gave the game up while the connection was gone, and is
                // whoever its account is again.
                games.walk_out(kept.room, body);
                arenas.walk_out(kept.room, body);
                tables.walk_out(kept.room, body);
                undisguise(&mut commands, body, &accounts);
            }
            // Let in where it says it is, if that is by the plot it was
            // last stood by and has still ([`stays`]); and out of a game
            // it has given up, where its plot arrives, as anyone a game
            // lets go of is stood.
            let town = kept.town;
            let (room, at, seat, stays) = room_for((hello.venue, hello.plot), member.id, body, town, &mut towns);
            if let Room::Town(channel) = room {
                kept.town = Some(channel);
            }
            place(
                &mut commands,
                &mut tells,
                body,
                (kept, spot, venue),
                room,
                at,
                seat,
                (stays && !in_game).then_some(hello.spot),
                now,
            );
            info!("{} is back, in {room:?}", member.name);
            continue;
        }

        // New this time: as the account says, once it has been loaded.
        let record = if bank.kept() {
            match records.remove(&who.0) {
                Some(Some(record)) => record,
                Some(None) => {
                    // No such account: deleted, it may be, since the token.
                    warn!("no account {} to let in", who.0);
                    commands.entity(client).despawn();
                    continue;
                }
                None => {
                    if !loading {
                        bank.load(who.0);
                        commands.entity(client).insert(Loading);
                    }
                    continue;
                }
            }
        } else {
            // Nothing is kept: whoever has been here since the server
            // started is who they were then, by their name, their tag and
            // what they have earned (`social`); anyone else is made up.
            match social.person(who.0) {
                Some(person) => Record {
                    name: person.name.clone(),
                    tag: Some(person.tag),
                    xp: person.xp,
                    ..Record::made_up()
                },
                None => Record::made_up(),
            }
        };
        // Known to their friends by this name and tag from here on: the
        // account's own, or, with none yet, one given now.
        let tag = social.enroll(who.0, &record.name, record.tag, record.xp);
        // What they own, and what of it stands on their plot (`bag`).
        let holds = crate::bag::Holds::of(&record);
        let member = Member {
            id: who.0,
            name: record.name,
            look: record.look,
            ai: false,
        };
        let body = commands.spawn_empty().id();
        // To the channel their group is in, if they are in one and it has
        // room (Hajun, 2026-11-23: "they should move to the same channel").
        let with = social
            .mates(who.0)
            .into_iter()
            .find_map(|mate| everyone.0.get(&Who(mate)).and_then(|&mate| towns.channel_of(mate)));
        let (room, venue, seat, stays) = room_for((hello.venue, hello.plot), who.0, body, with, &mut towns);
        let town = match room {
            Room::Town(channel) => Some(channel),
            _ => None,
        };
        // Left where it says it stands only by the plot it was last stood
        // by, kept for it ([`stays`]); a device that has only just opened,
        // or whose plot is another now, is stood where the plot it has
        // arrives: where it stood is someone else's land, or nobody's.
        let spot = stays.then_some(hello.spot);
        let placed = spot.unwrap_or_else(|| {
            let (at, turn) = arrival_of_a_person(venue, usize::from(seat));
            Spot::of(at, turn)
        });
        commands.entity(body).insert((
            Replicated,
            member.clone(),
            Account(member.clone()),
            placed,
            venue,
            InRoom(room),
            NotFor(client),
            Body::person(client, who, room, seat, town, record.coins, now),
            holds,
        ));
        commands
            .entity(client)
            .insert((Plays(body), who, ClientRoom(room)))
            .remove::<(Hello, Loading)>();
        everyone.0.insert(who, body);
        tell(&mut tells, client, Tell::Welcome { me: member.clone() });
        tell(&mut tells, client, Tell::Balance(record.coins));
        tell(
            &mut tells,
            client,
            Tell::Arrive {
                venue,
                seat,
                spot,
                arrival: 0,
            },
        );
        info!("{}#{tag} joined, in {room:?}", member.name);
    }
}

/// Passes on where each body has moved to, once it is sure the body could
/// have; otherwise puts it back where it was.
fn moves(
    mut moves: MessageReader<FromClient<Moved>>,
    clients: Query<&Plays>,
    mut bodies: Query<(&mut Body, &mut Spot)>,
    time: Res<Time>,
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    let now = time.elapsed_secs_f64();
    for moved in moves.read() {
        let Some(client) = moved.client_id.entity() else {
            continue;
        };
        let Ok(&Plays(body)) = clients.get(client) else {
            continue;
        };
        // Riding in someone's car ([`Body::rides`]): where that car is.
        let car = bodies
            .get(body)
            .ok()
            .and_then(|(body, _)| body.rides)
            .map(|ride| bodies.get(ride.car).ok().map(|(_, at)| *at));
        let Ok((mut body, mut spot)) = bodies.get_mut(body) else {
            continue;
        };
        // From before the server last moved it: from somewhere else.
        if moved.arrival != body.arrival {
            continue;
        }
        if spot.same(&moved.spot) {
            continue;
        }
        // A passenger is wherever its device has the car, with no walk to
        // check: taken while that is anywhere about where the driver is
        // (`rides_near`), and dropped, not put back, if it is not. What
        // it has in hand to walk with is counted afresh as it gets out.
        if let Some(car) = car {
            if car.is_some_and(|car| rides_near(&car, &moved.spot)) {
                *spot = moved.spot;
            }
            continue;
        }
        if body.pace.take(&spot, &moved.spot, now) {
            *spot = moved.spot;
        } else if steps_out(body.alit.take(), now, &spot, &moved.spot) {
            // Out of a car a moment ago, onto the road beside where its
            // own device had the car: the one step no walk could make.
            *spot = moved.spot;
            body.pace = Pace::new(now);
        } else {
            body.arrival = body.arrival.wrapping_add(1);
            body.pace = Pace::new(now);
            tell(
                &mut tells,
                client,
                Tell::PutBack {
                    arrival: body.arrival,
                    spot: *spot,
                },
            );
        }
    }
}

/// How long after getting out of a car someone else drove a body may
/// take the step out of it, in seconds, and how far that step may be, in
/// metres ([`steps_out`]).
const OUT_GRACE: f64 = 2.0;
const OUT_REACH: f32 = 12.0;

/// Whether the move from `from` to `to`, which no walk could have made
/// (`Pace::take`), is the step out of a car someone else drove, by a body
/// that got out of it at `alit`: within [`OUT_GRACE`] of that and no
/// further than [`OUT_REACH`], on the island at both ends. A passenger
/// gets out beside the car as its own device draws it, up to a car's
/// length from its middle, and its device may have had the car some
/// metres on from where it last said it was, a car going as fast as it
/// does; and whether the server hears first that it is out or where it
/// stands now is as the two happen to come. One such step, then: the
/// next that no walk could make puts it back, as ever.
fn steps_out(alit: Option<f64>, now: f64, from: &Spot, to: &Spot) -> bool {
    alit.is_some_and(|alit| now - alit <= OUT_GRACE)
        && from.aboard.is_none()
        && to.aboard.is_none()
        && from.translation().distance(to.translation()) <= OUT_REACH
}

/// Whether a passenger whose device says it is at `said` is about where
/// the car's driver is, at `car`: within `cars::RIDE_SLACK` of it, or
/// either of them on a bus, whose places are in the bus's own space.
fn rides_near(car: &Spot, said: &Spot) -> bool {
    car.aboard.is_some() || said.aboard.is_some() || car.translation().distance(said.translation()) <= cars::RIDE_SLACK
}

/// A device has gone. Its body goes with it, unless it is in the middle of a
/// game of House Builder, which keeps its seat for it, or in a game of
/// Bridge Wars, which does too (`Arenas::keeps`, since 2026-11-15): the
/// body stands in the game where it stood, to be hit like anyone, until its
/// device is back ([`admit`]) or the game is over. Until then a game of
/// Bridge Wars went on without it and its seat was given up for good,
/// however short a while the device was gone; and a phone's is gone
/// whenever its app leaves the foreground (the game's `net::lifecycle`).
/// A seat at a table of one of the four games waits as Bridge Wars' does,
/// once its game is being played (`Tables::keeps`, since 2026-11-18);
/// before then it is given up, and its fee given back.
#[allow(clippy::too_many_arguments)]
fn gone(
    remove: On<Remove, ConnectedClient>,
    clients: Query<&Plays>,
    mut bodies: Query<(&mut Body, &Member)>,
    mut everyone: ResMut<Everyone>,
    mut arenas: ResMut<Arenas>,
    mut tables: ResMut<Tables>,
    mut commands: Commands,
) {
    let Ok(&Plays(entity)) = clients.get(remove.entity) else {
        return;
    };
    let Ok((mut body, member)) = bodies.get_mut(entity) else {
        return;
    };
    // Taken over by a new connection from the same player.
    if body.client != Some(remove.entity) {
        return;
    }
    body.client = None;
    match body.room {
        Room::Arena(_) if arenas.keeps(body.room, entity) => {
            info!("{} dropped out of {:?}: their seat waits for them", member.name, body.room);
        }
        Room::Table(..) if tables.keeps(body.room, entity) => {
            info!("{} dropped out of {:?}: their seat waits for them", member.name, body.room);
        }
        Room::Town(_) | Room::Home(_) | Room::Arena(_) | Room::Table(..) => {
            if let Room::Arena(_) = body.room {
                arenas.walk_out(body.room, entity);
            }
            if let Room::Table(..) = body.room {
                tables.walk_out(body.room, entity);
            }
            // Its plot of the town is kept a while ([`body_gone`]).
            everyone.0.remove(&body.who);
            commands.entity(entity).despawn();
            info!("{} left", member.name);
        }
        Room::Game(_) => {
            info!("{} dropped out of {:?}", member.name, body.room);
        }
    }
}

/// A body is gone, however it went: whatever plot of the town it had is
/// kept as it leaves it for a while (`Towns::leave`, `land::GRACE`), with
/// what stands on it as its bag has it now, so that someone whose phone
/// only put the app away finds their land where it was, and so does
/// everyone else in the channel meanwhile.
fn body_gone(
    remove: On<Remove, Body>,
    bodies: Query<(Option<&Account>, Option<&crate::bag::Holds>)>,
    mut towns: ResMut<Towns>,
) {
    let lot = bodies
        .get(remove.entity)
        .ok()
        .and_then(|(account, holds)| Some(holds?.lot(&account?.0)));
    towns.leave(remove.entity, lot);
}

/// Looks the town's channels over, [`MIND_EVERY`] seconds: lets go of the
/// plots kept long enough for someone who went (`Towns::tick`), and says
/// which plots someone is standing on, none of which whoever comes next
/// takes from under them (Hajun, 2026-11-23: "unless there is a real
/// player standing on that plot, then replace the next number plot on the
/// priority").
fn mind_the_town(time: Res<Time>, mut since: Local<f32>, mut towns: ResMut<Towns>, bodies: Query<(&Body, &Spot, &Venue)>) {
    *since += time.delta_secs();
    if *since < MIND_EVERY {
        return;
    }
    *since = 0.0;
    towns.tick(time.elapsed_secs_f64());
    let standing = bodies
        .iter()
        .filter_map(|(body, spot, venue)| {
            let Room::Town(channel) = body.room else {
                return None;
            };
            if *venue != Venue::Town || spot.aboard.is_some() {
                return None;
            }
            Some((channel, land::plot_at(spot.translation().xz())?))
        })
        .collect();
    towns.stood_on(standing);
}

/// Brings a group together in one channel of the town as someone comes
/// into it (`Social::take_gathered`; Hajun, 2026-11-23: "if u invite
/// someone to ur group, they should move to the same channel (if they are
/// already on the same channel it doesnt matter), but they should first
/// try to move to the channel of the leader, but if its full with 16
/// players, then maybe it should go to another channel with 2+ empty spots
/// so that they are on same channel"): whoever of it has a plot in another
/// channel than its leader is moved to the leader's, their land with them;
/// or, that one having no room for them, all of them, the leader too, to
/// the fullest channel that has room for the whole group, or a new one.
/// Whoever is in the town is stood on their new plot and told; whoever is
/// away in a game finds theirs there when they are back.
#[allow(clippy::too_many_arguments)]
fn gather(
    mut social: ResMut<Social>,
    everyone: Res<Everyone>,
    mut towns: ResMut<Towns>,
    mut bodies: Query<(&mut Body, &mut Spot, &mut Venue)>,
    lots: Query<(&Account, &crate::bag::Holds)>,
    time: Res<Time>,
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    for (leader, members) in social.take_gathered() {
        let body_of = |who: u64| everyone.0.get(&Who(who)).copied();
        let Some(target) = body_of(leader).and_then(|body| towns.channel_of(body)) else {
            continue;
        };
        // Everyone of the group who has a plot anywhere, and those of them
        // who have it somewhere else than the leader.
        let with_plots: Vec<(u64, Entity)> = members
            .iter()
            .filter_map(|&who| Some((who, body_of(who)?)))
            .filter(|&(_, body)| towns.channel_of(body).is_some())
            .collect();
        let apart = with_plots.iter().filter(|&&(_, body)| towns.channel_of(body) != Some(target)).count();
        if apart == 0 {
            continue;
        }
        let to = if towns.room_in(target) >= apart {
            target
        } else {
            towns.roomy(with_plots.len(), target).unwrap_or(towns.channels())
        };
        for (who, body) in with_plots {
            let lot = lots.get(body).ok().map(|(account, holds)| holds.lot(&account.0));
            let Some(plot) = towns.transfer(body, to, lot) else {
                continue;
            };
            let Ok((mut body_of, spot, venue)) = bodies.get_mut(body) else {
                continue;
            };
            body_of.town = Some(to);
            info!("{who} is moved to channel {to} of the town, with their group");
            if matches!(body_of.room, Room::Town(_)) {
                place(&mut commands, &mut tells, body, (body_of, spot, venue), Room::Town(to), Venue::Town, plot, None, now);
                social.gathered_to(who);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// Every system the server adds to `PostUpdate` is ordered before
    /// replicon sends ([`tell`]): read off the source, the schedule's own
    /// order saying nothing until it is wrong.
    #[test]
    fn whatever_is_added_to_post_update_is_before_replicon_sends() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|kind| kind != "rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            // The code, not its tests (this one names the schedule too).
            let code = text.split("#[cfg(test)]").next().unwrap();
            let mut from = 0;
            while let Some(at) = code[from..].find("PostUpdate,") {
                let start = from + at;
                from = start + 1;
                // Not in a comment.
                let line = code[..start].rfind('\n').map_or(0, |end| end + 1);
                if code[line..start].trim_start().starts_with("//") {
                    continue;
                }
                // To the end of what is added there: the statement's, or
                // the next thing added in the same one.
                let rest = &code[start..];
                let end = [rest.find(';'), rest.find("add_systems(")].into_iter().flatten().min().unwrap_or(rest.len());
                found += 1;
                assert!(rest[..end].contains("before(ServerSystems::Send)"), "{}: {}", path.display(), &rest[..end]);
            }
        }
        assert!(found >= 4, "{found}");
    }

    use bevy::math::{Quat, Vec3};

    use super::*;

    #[test]
    fn a_channel_is_told_as_who_sits_where_and_who_is_in_their_car() {
        let entity = |n: u32| Entity::from_raw_u32(n).unwrap();
        let member = |id: u64| Member {
            id,
            name: format!("Person {id}"),
            look: "boy".into(),
            ai: false,
        };
        let mut first = Body::person(entity(11), Who(7), Room::Town(0), 0, Some(0), 0, 0.0);
        first.driving = true;
        let second = Body::person(entity(12), Who(8), Room::Town(0), 3, Some(0), 0, 0.0);
        let people = [(entity(1), first, member(7)), (entity(2), second, member(8))];
        let known = |body: Entity| {
            people
                .iter()
                .find(|(entity, ..)| *entity == body)
                .map(|(_, body, member)| (body, member))
        };
        // Everyone as they sit and as they go, and the devices to tell; a
        // body that has gone, its seat not yet given up, is left out.
        let (everyone, devices) = channel_of(&[(0, entity(1)), (2, entity(9)), (3, entity(2))], known);
        assert_eq!(
            everyone,
            [
                Seated {
                    who: 7,
                    seat: 0,
                    driving: true
                },
                Seated {
                    who: 8,
                    seat: 3,
                    driving: false
                }
            ]
        );
        assert_eq!(devices, [entity(11), entity(12)]);
        assert_eq!(channel_of(&[], known), (Vec::new(), Vec::new()));
        // Nobody rests, and nobody is told of.
        assert_eq!(resting_in(&[(0, entity(1)), (2, entity(9)), (3, entity(2))], known), Vec::new());
    }

    #[test]
    fn a_channel_is_told_who_rests_and_how() {
        let entity = |n: u32| Entity::from_raw_u32(n).unwrap();
        let member = |id: u64| Member {
            id,
            name: format!("Person {id}"),
            look: "girl".into(),
            ai: false,
        };
        let body = |client: u32, who: u64, seat: u8, pose: Option<Pose>| {
            let mut body = Body::person(entity(client), Who(who), Room::Town(0), seat, Some(0), 0, 0.0);
            body.pose = pose;
            body
        };
        let people = [
            (entity(1), body(11, 7, 0, Some(Pose::Lie)), member(7)),
            (entity(2), body(12, 8, 3, None), member(8)),
            (entity(3), body(13, 9, 5, Some(Pose::Sit)), member(9)),
        ];
        let known = |body: Entity| {
            people
                .iter()
                .find(|(entity, ..)| *entity == body)
                .map(|(_, body, member)| (body, member))
        };
        // Those who rest, each as they do; one on their feet is left out,
        // and so is a body that has gone.
        let resting = resting_in(&[(0, entity(1)), (2, entity(9)), (3, entity(2)), (5, entity(3))], known);
        assert_eq!(resting, [Posed { who: 7, pose: Pose::Lie }, Posed { who: 9, pose: Pose::Sit }]);
        // Someone the server puts anywhere is on their feet.
        assert_eq!(Body::person(entity(11), Who(7), Room::Town(0), 0, Some(0), 0, 0.0).pose, None);
    }

    #[test]
    fn a_channel_is_told_which_car_each_driver_is_in() {
        let entity = |n: u32| Entity::from_raw_u32(n).unwrap();
        let member = |id: u64| Member {
            id,
            name: format!("Person {id}"),
            look: "boy".into(),
            ai: false,
        };
        let body = |client: u32, who: u64, driving: bool, car: Option<&str>| {
            let mut body = Body::person(entity(client), Who(who), Room::Town(0), 0, Some(0), 0, 0.0);
            body.driving = driving;
            body.car = car.map(str::to_string);
            body
        };
        let people = [
            // In the car it said; in a car, having said none (an app from
            // before); out of the one it said; and on foot.
            (entity(1), body(11, 7, true, Some("yang")), member(7)),
            (entity(2), body(12, 8, true, None), member(8)),
            (entity(3), body(13, 9, false, Some("van")), member(9)),
            (entity(4), body(14, 10, false, None), member(10)),
        ];
        let known = |body: Entity| {
            people
                .iter()
                .find(|(entity, ..)| *entity == body)
                .map(|(_, body, member)| (body, member))
        };
        let seated = [(0, entity(1)), (1, entity(2)), (2, entity(3)), (3, entity(4)), (4, entity(99))];
        assert_eq!(
            cars_in(&seated, known),
            [Driver { who: 7, car: "yang".into() }, Driver { who: 8, car: bag::CAR.into() }]
        );
        // Someone the server makes says no car until their device does.
        assert_eq!(Body::person(entity(11), Who(7), Room::Town(0), 0, Some(0), 0, 0.0).car, None);
    }

    /// A bare world with the town in it, to seat people in and gather
    /// their groups; and someone seated in it, in the channel asked for:
    /// their body and their device.
    fn town() -> World {
        let mut world = World::new();
        world.init_resource::<Messages<ToClients<Tell>>>();
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Ranks>();
        world.init_resource::<Time>();
        world.insert_resource(Social::new(crate::accounts::Snapshot::default()));
        world
    }

    fn seated(world: &mut World, id: u64, rather: Option<u16>) -> (Entity, Entity) {
        use roundtown_net::social::Presence;
        let (client, body) = (world.spawn_empty().id(), world.spawn_empty().id());
        let (channel, plot) = world.resource_mut::<Towns>().sit(body, id, rather);
        let member = Member {
            id,
            name: format!("Person {id}"),
            look: "boy".into(),
            ai: false,
        };
        world.entity_mut(body).insert((
            Body::person(client, Who(id), Room::Town(channel), plot, Some(channel), 0, 0.0),
            Spot::default(),
            Venue::Town,
            member.clone(),
            Account(member),
            crate::bag::Holds::of(&crate::accounts::Record::made_up()),
        ));
        world.resource_mut::<Everyone>().0.insert(Who(id), body);
        let mut social = world.resource_mut::<Social>();
        social.enroll(id, &format!("Person {id}"), None, 0);
        social.saw(id, Presence::Town { channel });
        (body, client)
    }

    /// Has `them` come into `leader`'s group: friends first, then asked,
    /// and their yes.
    fn grouped(world: &mut World, leader: u64, them: u64) {
        use roundtown_net::social::{Act, News, Post};
        let mut social = world.resource_mut::<Social>();
        social.act(leader, Act::Befriend(them), 0.0);
        social.act(them, Act::Befriend(leader), 0.0);
        social.told();
        social.act(leader, Act::Invite(them), 0.0);
        let mail = social
            .told()
            .into_iter()
            .find_map(|(to, news)| match news {
                News::Inbox(mail) if to == them => mail.into_iter().find(|mail| mail.what == Post::Invite).map(|mail| mail.id),
                _ => None,
            })
            .expect("asked into the group");
        social.act(them, Act::Answer { mail, yes: true }, 0.0);
        social.told();
    }

    /// Where the server has told `device` to stand since this was last
    /// asked: each plot of the town it was put on.
    fn put_on(world: &mut World, device: Entity) -> Vec<u8> {
        let mut all = world.resource_mut::<Messages<ToClients<Tell>>>();
        all.drain()
            .filter(|told| matches!(told.targets, SendTargets::Single(ClientId::Client(to)) if to == device))
            .filter_map(|told| match told.message {
                Tell::Arrive {
                    venue: Venue::Town,
                    seat,
                    spot: None,
                    ..
                } => Some(seat),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn someone_who_comes_into_a_group_is_moved_to_its_leader_s_channel_their_land_with_them() {
        use bevy::ecs::system::RunSystemOnce;
        use roundtown_net::social::{News, Outcome};
        let mut world = town();
        let (leader, leaders) = seated(&mut world, 1, None);
        let (them, theirs) = seated(&mut world, 2, Some(1));
        let (other, _) = seated(&mut world, 3, Some(1));
        assert_eq!(world.resource::<Towns>().counts(), vec![1, 2]);
        // In one channel already: nobody is moved.
        grouped(&mut world, 2, 3);
        world.run_system_once(gather).unwrap();
        assert_eq!(world.resource::<Towns>().counts(), vec![1, 2]);
        // Into the leader's group from another channel: moved to the
        // leader's, stood on the plot they have there and told; the leader
        // stays where they are, and whoever is left where they were.
        grouped(&mut world, 1, 2);
        world.run_system_once(gather).unwrap();
        world.flush();
        let towns = world.resource::<Towns>();
        assert_eq!((towns.channel_of(leader), towns.channel_of(them), towns.channel_of(other)), (Some(0), Some(0), Some(1)));
        assert_eq!(towns.counts(), vec![2, 1]);
        let body = world.get::<Body>(them).unwrap();
        assert_eq!((body.room, body.seat, body.town), (Room::Town(0), 1, Some(0)));
        assert_eq!(world.get::<crate::rooms::InRoom>(them).map(|room| room.0), Some(Room::Town(0)));
        assert_eq!(put_on(&mut world, theirs), [1]);
        assert!(put_on(&mut world, leaders).is_empty());
        let said: Vec<(u64, News)> = world.resource_mut::<Social>().told();
        assert!(said.contains(&(2, News::Said(Outcome::Gathered))), "{said:?}");
        assert!(!said.contains(&(1, News::Said(Outcome::Gathered))));
    }

    #[test]
    fn with_no_room_in_its_leader_s_channel_the_whole_group_goes_where_there_is_room_for_it() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = town();
        // The leader in a full channel, and whoever comes into their group
        // in another with a few in it.
        let (leader, leaders) = seated(&mut world, 1, None);
        for id in 10..10 + roundtown_net::TOWN_SEATS as u64 - 1 {
            seated(&mut world, id, None);
        }
        let (them, theirs) = seated(&mut world, 2, None);
        seated(&mut world, 3, None);
        assert_eq!(world.resource::<Towns>().counts(), vec![roundtown_net::TOWN_SEATS, 2]);
        grouped(&mut world, 1, 2);
        world.run_system_once(gather).unwrap();
        world.flush();
        // Both in the other channel now: the leader moved to it, and stood
        // on their plot there; the one already there is as they were.
        let towns = world.resource::<Towns>();
        assert_eq!((towns.channel_of(leader), towns.channel_of(them)), (Some(1), Some(1)));
        assert_eq!(towns.counts(), vec![roundtown_net::TOWN_SEATS - 1, 3]);
        assert_eq!(put_on(&mut world, leaders), [2]);
        assert!(put_on(&mut world, theirs).is_empty());
        // Away in a game, someone is moved without being stood anywhere:
        // their plot is in the channel they come back to.
        let mut world = town();
        let (leader, _) = seated(&mut world, 1, None);
        let (them, theirs) = seated(&mut world, 2, Some(1));
        world.resource_mut::<Towns>().away(them);
        world.get_mut::<Body>(them).unwrap().room = Room::Table(roundtown_net::Minigame::KnockOff, 0);
        grouped(&mut world, 1, 2);
        world.run_system_once(gather).unwrap();
        world.flush();
        let towns = world.resource::<Towns>();
        assert_eq!((towns.channel_of(leader), towns.channel_of(them)), (Some(0), Some(0)));
        assert_eq!(towns.held_in(0), [(0, leader, false), (1, them, true)]);
        assert!(put_on(&mut world, theirs).is_empty());
        assert_eq!(world.get::<Body>(them).unwrap().town, Some(0));
        // Back from the game, they sit down where they are kept.
        assert_eq!(world.resource_mut::<Towns>().sit(them, 2, Some(1)), (0, 1));
    }

    #[test]
    fn a_sign_says_what_its_owner_chooses_and_the_channel_is_told_at_once_but_never_words_of_their_own() {
        use bevy::ecs::system::RunSystemOnce;
        use roundtown_net::land::{self, Place, Sign, Unwritten};
        let mut world = town();
        world.init_resource::<Messages<FromClient<Ask>>>();
        world.insert_resource(Bank::Memory);
        let (mine, asker) = seated(&mut world, 1, None);
        let (_, other) = seated(&mut world, 2, None);
        world.entity_mut(asker).insert((ConnectedClient { max_size: 1_200 }, Plays(mine), Watching));
        world.entity_mut(other).insert(Watching);
        world.run_system_once(tell_channels).unwrap();
        world.resource_mut::<Messages<ToClients<Tell>>>().clear();
        let hear = world.register_system(hear);
        // What the asker is answered, if anything, and what each device of
        // the channel is told the two signs say, if it is told of the plots
        // at all.
        let ask = |world: &mut World, asked: land::Ask| {
            world.resource_mut::<Messages<FromClient<Ask>>>().write(FromClient {
                client_id: ClientId::Client(asker),
                message: Ask::Land(asked.clone()),
            });
            world.run_system(hear).expect("the ask is heard");
            world.run_system_once(tell_channels).unwrap();
            let told: Vec<ToClients<Tell>> = world.resource_mut::<Messages<ToClients<Tell>>>().drain().collect();
            let to = |device: Entity| move |told: &&ToClients<Tell>| matches!(told.targets, SendTargets::Single(ClientId::Client(target)) if target == device);
            let answers: Vec<Result<Sign, Unwritten>> = told
                .iter()
                .filter(to(asker))
                .filter_map(|told| match &told.message {
                    Tell::Land(land::Tell::Signed(answer)) => Some(answer.clone()),
                    _ => None,
                })
                .collect();
            assert!(answers.len() <= 1, "answered once at most, and the asker alone: {asked:?}");
            assert!(!told.iter().filter(to(other)).any(|told| matches!(told.message, Tell::Land(_))));
            let plots = |device: Entity| {
                told.iter().filter(to(device)).find_map(|told| match &told.message {
                    Tell::Plots(deeds) => Some(deeds.iter().map(|deed| (deed.who, deed.sign.clone())).collect::<Vec<_>>()),
                    _ => None,
                })
            };
            (answers.first().cloned(), plots(asker), plots(other))
        };
        // Chosen: kept, and both devices told of it at once, on the asker's
        // own deed and no other.
        let shop = Sign::Says(Place::Shop);
        let said = |sign: &Sign| Some(vec![(1, sign.clone()), (2, Sign::default())]);
        assert_eq!(ask(&mut world, land::Ask::Place(Place::Shop)), (Some(Ok(shop.clone())), said(&shop), said(&shop)));
        assert_eq!(world.resource::<Towns>().sign_of(1), shop);
        // The same again: answered, and nobody told anything, nothing
        // having changed.
        assert_eq!(ask(&mut world, land::Ask::Place(Place::Shop)), (Some(Ok(shop.clone())), None, None));
        // Words of their own (Hajun, later on 2026-12-06: "i actually dont
        // want free text cuz thats a bit risky"): nothing done and nothing
        // answered, whatever they are, as with a line of chat typed
        // (`land::WORDS`, off).
        assert!(!land::WORDS);
        for words in ["Hajun Shop", " \n ", "Hajun's\nshitty shop"] {
            assert_eq!(ask(&mut world, land::Ask::Sign(words.into())), (None, None, None), "{words:?}");
            assert_eq!(world.resource::<Towns>().sign_of(1), shop);
        }
        // Land again (a second on, [`SIGN_AGAIN`]): as every sign begins.
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f64(SIGN_AGAIN));
        let plain = said(&Sign::default());
        assert_eq!(ask(&mut world, land::Ask::Place(Place::Land)), (Some(Ok(Sign::default())), plain.clone(), plain));
        assert_eq!(world.resource::<Towns>().sign_of(1), Sign::default());
        // The other's sign was never the asker's to change.
        assert_eq!(world.resource::<Towns>().sign_of(2), Sign::default());
    }

    #[test]
    fn a_sign_changed_again_within_a_second_of_the_last_change_is_let_be_and_answered_with_what_it_says() {
        use bevy::ecs::system::RunSystemOnce;
        use roundtown_net::land::{self, Place, Sign, Unwritten};
        let mut world = town();
        world.init_resource::<Messages<FromClient<Ask>>>();
        world.insert_resource(Bank::Memory);
        let (mine, asker) = seated(&mut world, 1, None);
        world.entity_mut(asker).insert((ConnectedClient { max_size: 1_200 }, Plays(mine), Watching));
        world.run_system_once(tell_channels).unwrap();
        world.resource_mut::<Messages<ToClients<Tell>>>().clear();
        let hear = world.register_system(hear);
        // The answer, and whether the channel was told of the plots again,
        // `after` seconds on.
        let ask = |world: &mut World, after: f64, place: Place| {
            world.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f64(after));
            world.resource_mut::<Messages<FromClient<Ask>>>().write(FromClient {
                client_id: ClientId::Client(asker),
                message: Ask::Land(land::Ask::Place(place)),
            });
            world.run_system(hear).expect("the ask is heard");
            world.run_system_once(tell_channels).unwrap();
            let told: Vec<ToClients<Tell>> = world.resource_mut::<Messages<ToClients<Tell>>>().drain().collect();
            let answers: Vec<Result<Sign, Unwritten>> = (told.iter())
                .filter_map(|told| match &told.message {
                    Tell::Land(land::Tell::Signed(answer)) => Some(answer.clone()),
                    _ => None,
                })
                .collect();
            assert_eq!(answers.len(), 1, "answered once: {place:?}");
            let stirred = told.iter().any(|told| matches!(told.message, Tell::Plots(_)));
            (answers[0].clone(), stirred, world.resource::<Towns>().sign_of(1))
        };
        let says = Sign::Says;
        assert_eq!(ask(&mut world, 5.0, Place::Shop), (Ok(says(Place::Shop)), true, says(Place::Shop)));
        // Half a second on: let be, answered with what the sign says, and
        // nobody told anything.
        assert_eq!(ask(&mut world, 0.5, Place::Lounge), (Ok(says(Place::Shop)), false, says(Place::Shop)));
        // A second after the change, not after what was let be: kept.
        assert_eq!(ask(&mut world, 0.5, Place::Lounge), (Ok(says(Place::Lounge)), true, says(Place::Lounge)));
        assert_eq!(ask(&mut world, 0.9, Place::Island), (Ok(says(Place::Lounge)), false, says(Place::Lounge)));
        assert_eq!(ask(&mut world, 0.1, Place::Island), (Ok(says(Place::Island)), true, says(Place::Island)));
        // The same again soon after: nothing changes either way.
        assert_eq!(ask(&mut world, 0.1, Place::Island), (Ok(says(Place::Island)), false, says(Place::Island)));
    }

    #[test]
    fn a_body_that_is_gone_leaves_its_plot_kept_as_it_was_and_everyone_is_told_whose_each_is() {
        use bevy::ecs::system::RunSystemOnce;
        use roundtown_net::land::Holder;
        let mut world = town();
        world.add_observer(body_gone);
        let (_, first) = seated(&mut world, 1, None);
        let (them, _) = seated(&mut world, 2, None);
        world.entity_mut(first).insert(Watching);
        // Everyone in the town who asked is told whose every plot is, by
        // the names their accounts go by.
        world.run_system_once(tell_channels).unwrap();
        let plots = |world: &mut World| {
            let mut all = world.resource_mut::<Messages<ToClients<Tell>>>();
            all.drain()
                .filter_map(|told| match told.message {
                    Tell::Plots(deeds) => Some(deeds),
                    _ => None,
                })
                .last()
        };
        let deeds = plots(&mut world).expect("told of the plots");
        // The two of them; every other plot bare, nobody's, no made-up
        // land filling it (`premade::FILLS`).
        assert_eq!(deeds.len(), 2);
        assert_eq!((deeds[1].who, deeds[1].name.as_str(), deeds[1].holder), (2, "Person 2", Holder::Here));
        // Their body despawned, however: the plot is theirs still, with
        // nobody on it, and the channel is told so.
        world.entity_mut(them).despawn();
        world.run_system_once(tell_channels).unwrap();
        let deeds = plots(&mut world).expect("told again");
        assert_eq!((deeds[1].who, deeds[1].name.as_str(), deeds[1].holder), (2, "Person 2", Holder::Away));
        assert_eq!(world.resource::<Towns>().counts(), vec![2]);
        // Nothing is told while nothing changes.
        world.run_system_once(tell_channels).unwrap();
        assert!(plots(&mut world).is_none());
    }

    #[test]
    fn a_device_is_left_where_it_says_it_stands_only_by_the_plot_it_was_stood_by_kept_for_it() {
        let seating = |plot: u8, kept: bool| Seating { channel: 0, plot, kept };
        // By the plot the server last stood it by, kept for it: left.
        assert!(stays(Venue::Town, Some(4), seating(4, true)));
        // Seated afresh, on whichever plot: stood where it arrives.
        assert!(!stays(Venue::Town, Some(4), seating(4, false)));
        assert!(!stays(Venue::Town, Some(4), seating(9, false)));
        // Its plot another now than it was stood by (moved to its group's
        // channel, and never heard so): stood where that one arrives.
        assert!(!stays(Venue::Town, Some(4), seating(9, true)));
        // Its app only just opened: it stands where it guessed, and is
        // stood by its plot, kept for it or not.
        assert!(!stays(Venue::Town, None, seating(4, true)));
        assert!(!stays(Venue::Town, None, seating(4, false)));
        // Brought to the town from a game it played offline.
        for said in [Venue::Arena(roundtown_net::ArenaMap::Town), Venue::Arena(roundtown_net::ArenaMap::Mars), Venue::Lobby, Venue::Plot(2), Venue::KnockOff, Venue::BlendIn, Venue::BridgeRace, Venue::LastStand] {
            assert!(!stays(said, Some(4), seating(4, true)), "{said:?}");
        }
    }

    #[test]
    fn whoever_is_let_in_is_stood_by_their_own_plot_unless_they_stand_where_they_were_left() {
        let entity = |n: u32| Entity::from_raw_u32(n).unwrap();
        let lot = |who: u64| land::Lot {
            who,
            name: format!("Person {who}"),
            look: "boy".into(),
            stands: Vec::new(),
            paints: Vec::new(),
        };
        let mut towns = Towns::default();
        let town = |plot: u8, stays: bool| (Room::Town(0), Venue::Town, plot, stays);
        // The app opened: it says where it guessed, and no plot. Stood by
        // the plot it is given.
        assert_eq!(room_for((Venue::Town, None), 7, entity(1), None, &mut towns), town(0, false));
        assert_eq!(room_for((Venue::Town, None), 8, entity(2), None, &mut towns), town(1, false));
        // Its connection gone and back before the server knew, its body
        // still here: by its plot still, and left where it has walked to.
        assert_eq!(room_for((Venue::Town, Some(1)), 8, entity(2), Some(0), &mut towns), town(1, true));
        // The app closed and opened again in that moment: it guessed
        // again, and is stood by its plot.
        assert_eq!(room_for((Venue::Town, None), 8, entity(2), Some(0), &mut towns), town(1, false));
        // Its body gone with its connection, the app only put away: back
        // within the while in a body made anew, its plot kept, it is left
        // where it stands; opened again instead, stood by its plot; and
        // saying another plot than it has, stood by the one it has.
        towns.tick(10.0);
        towns.leave(entity(2), Some(lot(8)));
        assert_eq!(room_for((Venue::Town, Some(1)), 8, entity(3), None, &mut towns), town(1, true));
        towns.leave(entity(3), Some(lot(8)));
        assert_eq!(room_for((Venue::Town, None), 8, entity(4), None, &mut towns), town(1, false));
        towns.leave(entity(4), Some(lot(8)));
        assert_eq!(room_for((Venue::Town, Some(5)), 8, entity(5), None, &mut towns), town(1, false));
        // Back after the while, the plot let go of: seated afresh, and
        // stood where the plot arrives, the same one or not, wherever it
        // says it is.
        towns.leave(entity(5), Some(lot(8)));
        towns.tick(11.0 + land::GRACE);
        let (_, _, plot, stays) = room_for((Venue::Town, Some(1)), 8, entity(6), None, &mut towns);
        assert!(!stays, "plot {plot}");
        // And so with everyone gone and the channel shut and opened again,
        // though the plot's number is the one it had, the order of a
        // test's channels being the numbers'.
        towns.leave(entity(6), Some(lot(8)));
        towns.leave(entity(1), Some(lot(7)));
        towns.tick(12.0 + 2.0 * land::GRACE);
        assert_eq!(towns.counts(), vec![0]);
        assert_eq!(room_for((Venue::Town, Some(0)), 7, entity(7), None, &mut towns), town(0, false));
        // From a game it was playing offline: to the town, by its plot.
        assert_eq!(room_for((Venue::KnockOff, Some(0)), 7, entity(7), None, &mut towns), town(0, false));
        // Home is where it already is.
        assert_eq!(room_for((Venue::Home, None), 7, entity(7), None, &mut towns), (Room::Home(7), Venue::Home, 0, true));
    }

    fn spot(x: f32, y: f32, z: f32) -> Spot {
        Spot::of(Vec3::new(x, y, z), Quat::IDENTITY)
    }

    #[test]
    fn a_seat_in_a_car_is_for_someone_on_their_feet_near_it_while_there_is_one() {
        let entity = |n: u32| Entity::from_raw_u32(n).unwrap();
        let person = |room: Room| Body::person(entity(11), Who(7), room, 0, Some(0), 0, 0.0);
        let at = |x: f32| spot(x, 0.0, 0.0);
        let on_foot = person(Room::Town(0));
        // Beside the car, and as far off as the server lets it be, the car
        // having gone on since the device asked; with a seat left.
        assert!(may_ride(&on_foot, &at(0.0), &at(6.0), 0));
        assert!(may_ride(&on_foot, &at(0.0), &at(cars::BOARD_REACH - 0.1), cars::PASSENGERS - 1));
        assert!(!may_ride(&on_foot, &at(0.0), &at(cars::BOARD_REACH + 0.5), 0), "across the town from it");
        assert!(!may_ride(&on_foot, &at(0.0), &at(6.0), cars::PASSENGERS), "every seat taken");
        // Not from a car of its own, nor from a chair, nor on a bus, nor
        // into a car on one.
        let mut driving = person(Room::Town(0));
        driving.driving = true;
        assert!(!may_ride(&driving, &at(0.0), &at(6.0), 0));
        let mut sat = person(Room::Town(0));
        sat.pose = Some(Pose::Sit);
        assert!(!may_ride(&sat, &at(0.0), &at(6.0), 0));
        assert!(!may_ride(&on_foot, &at(0.0).aboard(Some(1)), &at(6.0), 0));
        assert!(!may_ride(&on_foot, &at(0.0), &at(6.0).aboard(Some(1)), 0));

        // In it for as long as its driver drives it and the two are in one
        // channel of the town.
        let mut driver = person(Room::Town(2));
        driver.driving = true;
        let rider = person(Room::Town(2));
        assert!(still_rides(&rider, Some(&driver)));
        assert!(!still_rides(&rider, None), "the driver gone altogether");
        assert!(!still_rides(&person(Room::Town(3)), Some(&driver)), "in another channel");
        assert!(!still_rides(&person(Room::Arena(0)), Some(&driver)), "gone into a game");
        let mut parked = person(Room::Town(2));
        parked.driving = false;
        assert!(!still_rides(&rider, Some(&parked)), "the driver out of the car");
        let mut away = person(Room::Arena(0));
        away.driving = true;
        assert!(!still_rides(&rider, Some(&away)));
        assert!(!still_rides(&driving, Some(&driver)), "into a car of its own");
        let mut sat = person(Room::Town(2));
        sat.pose = Some(Pose::Lie);
        assert!(!still_rides(&sat, Some(&driver)));

        // Out of it, the one step onto the road beside it is taken though
        // no walk could make it: 7 m, beside a car that had gone on 3 m
        // since its device last said where it was. A walk has 4 m in hand.
        let mut pace = Pace::new(100.0);
        assert!(!pace.take(&at(0.0), &at(7.0), 100.0));
        assert!(steps_out(Some(100.0), 100.0, &at(0.0), &at(7.0)));
        assert!(steps_out(Some(100.0), 100.0 + OUT_GRACE, &at(0.0), &at(OUT_REACH - 0.1)));
        // Not across the town, not long after, not by someone who was in
        // no car, and not onto a bus or off one.
        assert!(!steps_out(Some(100.0), 100.0, &at(0.0), &at(OUT_REACH + 0.5)));
        assert!(!steps_out(Some(100.0), 100.5 + OUT_GRACE, &at(0.0), &at(7.0)));
        assert!(!steps_out(None, 100.0, &at(0.0), &at(7.0)));
        assert!(!steps_out(Some(100.0), 100.0, &at(0.0), &at(7.0).aboard(Some(1))));
        assert!(!steps_out(Some(100.0), 100.0, &at(0.0).aboard(Some(1)), &at(7.0)));

        // Where a passenger's device says it is is taken about where the
        // car is, and not across the town from it.
        assert!(rides_near(&at(0.0), &at(cars::RIDE_SLACK - 1.0)));
        assert!(!rides_near(&at(0.0), &at(cars::RIDE_SLACK + 1.0)));
        assert!(rides_near(&at(0.0).aboard(Some(0)), &at(500.0)));
    }

    /// Since 2026-12-16 (the game's `slide`): whoever rides a water slide is
    /// told of to the devices of their channel that asked, and nobody else.
    #[test]
    fn whoever_rides_a_water_slide_is_told_of_to_the_channel_s_devices_that_asked() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = town();
        let (rider, riding) = seated(&mut world, 1, None);
        let (_, sees) = seated(&mut world, 2, None);
        let (_, old) = seated(&mut world, 3, None);
        // Two whose apps draw it, and one from before, which is never told.
        for device in [riding, sees] {
            world.entity_mut(device).insert(SeesSlides);
        }
        let told = |world: &mut World, device: Entity| {
            let mut all = world.resource_mut::<Messages<ToClients<Tell>>>();
            all.drain()
                .filter(|told| matches!(told.targets, SendTargets::Single(ClientId::Client(to)) if to == device))
                .filter_map(|told| match told.message {
                    Tell::Sliding(sliding) => Some(sliding),
                    _ => None,
                })
                .last()
        };
        // Nobody rides: the channel is told so as it is told of itself, the
        // app from before nothing.
        world.run_system_once(tell_channels).unwrap();
        assert_eq!(told(&mut world, sees), Some(Vec::new()));
        world.run_system_once(tell_channels).unwrap();
        assert_eq!(told(&mut world, old), None);
        // On the third, and the channel is told; then nothing while nothing
        // changes.
        world.get_mut::<Body>(rider).unwrap().slide = Some(2);
        world.resource_mut::<Towns>().stir(0);
        world.run_system_once(tell_channels).unwrap();
        let who = world.get::<Member>(rider).unwrap().id;
        {
            let mut all = world.resource_mut::<Messages<ToClients<Tell>>>();
            let heard: Vec<(Entity, Vec<Slider>)> = all
                .drain()
                .filter_map(|told| match (told.targets, told.message) {
                    (SendTargets::Single(ClientId::Client(to)), Tell::Sliding(sliding)) => Some((to, sliding)),
                    _ => None,
                })
                .collect();
            let sliding = vec![Slider { who, slide: 2 }];
            assert_eq!(heard, [(riding, sliding.clone()), (sees, sliding)]);
        }
        world.run_system_once(tell_channels).unwrap();
        assert_eq!(told(&mut world, sees), None);
        // Off it again, and the channel is told nobody rides.
        world.get_mut::<Body>(rider).unwrap().slide = None;
        world.resource_mut::<Towns>().stir(0);
        world.run_system_once(tell_channels).unwrap();
        assert_eq!(told(&mut world, sees), Some(Vec::new()));
        // Someone the server puts anywhere is on their feet, on no slide.
        assert_eq!(Body::person(rider, Who(7), Room::Town(0), 0, Some(0), 0, 0.0).slide, None);
    }

    #[test]
    fn whoever_rides_in_a_car_is_told_of_to_the_channel_in_the_order_they_got_in_and_is_out_as_its_driver_is() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = town();
        let (driver, driving) = seated(&mut world, 1, None);
        let (early, first) = seated(&mut world, 2, None);
        let (late, second) = seated(&mut world, 3, None);
        let (_, old) = seated(&mut world, 4, None);
        // Three whose apps draw it, and one from before, which is never told.
        for device in [driving, first, second] {
            world.entity_mut(device).insert(Carpooling);
        }
        let told = |world: &mut World, device: Entity| {
            let mut all = world.resource_mut::<Messages<ToClients<Tell>>>();
            all.drain()
                .filter(|told| matches!(told.targets, SendTargets::Single(ClientId::Client(to)) if to == device))
                .filter_map(|told| match told.message {
                    Tell::Passengers(riding) => Some(riding),
                    _ => None,
                })
                .last()
        };
        let tick = |world: &mut World| {
            world.run_system_once(mind_passengers).unwrap();
            world.run_system_once(tell_channels).unwrap();
        };
        // Nobody rides: the channel is told so as it is told of itself.
        tick(&mut world);
        assert_eq!(told(&mut world, first), Some(Vec::new()));
        // Two get into the first one's car, the later one first by its plot.
        world.get_mut::<Body>(driver).unwrap().driving = true;
        world.get_mut::<Body>(late).unwrap().rides = Some(Ride { car: driver, since: 9.0 });
        world.get_mut::<Body>(early).unwrap().rides = Some(Ride { car: driver, since: 5.0 });
        world.resource_mut::<Towns>().stir(0);
        world.run_system_once(mind_passengers).unwrap();
        world.run_system_once(tell_channels).unwrap();
        let riding = vec![Passenger { who: 2, with: 1 }, Passenger { who: 3, with: 1 }];
        {
            let mut all = world.resource_mut::<Messages<ToClients<Tell>>>();
            let heard: Vec<(Entity, Vec<Passenger>)> = all
                .drain()
                .filter_map(|told| match (told.targets, told.message) {
                    (SendTargets::Single(ClientId::Client(to)), Tell::Passengers(riding)) => Some((to, riding)),
                    _ => None,
                })
                .collect();
            assert_eq!(heard, [(driving, riding.clone()), (first, riding.clone()), (second, riding)]);
            assert!(heard.iter().all(|(to, _)| *to != old));
        }
        // Nothing is said while nothing changes.
        tick(&mut world);
        assert_eq!(told(&mut world, first), None);
        // One of them sits down somewhere: out of the car, by itself.
        world.get_mut::<Body>(late).unwrap().pose = Some(Pose::Sit);
        tick(&mut world);
        assert_eq!(told(&mut world, first), Some(vec![Passenger { who: 2, with: 1 }]));
        assert_eq!(world.get::<Body>(late).unwrap().rides, None);
        // The driver gets out: so is whoever rode with them, and the
        // channel is told with no more than that.
        world.get_mut::<Body>(driver).unwrap().driving = false;
        tick(&mut world);
        assert_eq!(told(&mut world, second), Some(Vec::new()));
        assert_eq!(world.get::<Body>(early).unwrap().rides, None);
        // And as the driver goes altogether, their connection gone.
        world.get_mut::<Body>(driver).unwrap().driving = true;
        world.get_mut::<Body>(early).unwrap().rides = Some(Ride { car: driver, since: 20.0 });
        tick(&mut world);
        world.entity_mut(driver).despawn();
        tick(&mut world);
        assert_eq!(world.get::<Body>(early).unwrap().rides, None);
    }

    #[test]
    fn running_is_a_move_a_body_can_make() {
        let mut pace = Pace::new(0.0);
        let mut at = spot(0.0, 0.0, 0.0);
        // Full speed for ten seconds, an update every fifteenth of a second.
        for step in 1..=150 {
            let next = spot(step as f32 * 7.0 / 15.0, 0.0, 0.0);
            assert!(pace.take(&at, &next, f64::from(step) / 15.0), "step {step}");
            at = next;
        }
    }

    #[test]
    fn updates_bunched_up_still_pass() {
        let mut pace = Pace::new(0.0);
        let mut at = spot(0.0, 0.0, 0.0);
        // Running, then three updates held up and arriving at once.
        for step in 1..=15 {
            let next = spot(step as f32 * 7.0 / 15.0, 0.0, 0.0);
            let when = if (8..=10).contains(&step) {
                10.0 / 15.0
            } else {
                f64::from(step) / 15.0
            };
            assert!(pace.take(&at, &next, when), "step {step}");
            at = next;
        }
    }

    #[test]
    fn a_leap_is_not() {
        let mut pace = Pace::new(0.0);
        assert!(!pace.take(&spot(0.0, 0.0, 0.0), &spot(30.0, 0.0, 0.0), 1.0 / 15.0));
        // The car boosted for ten seconds is a move a body can make.
        let mut pace = Pace::new(0.0);
        let mut at = spot(0.0, 0.0, 0.0);
        for step in 1..=150 {
            let next = spot(step as f32 * cars::DRIVEN_TOP_SPEED / 15.0, 0.0, 0.0);
            assert!(pace.take(&at, &next, f64::from(step) / 15.0), "step {step}");
            at = next;
        }
        // Twice that for a few seconds runs out what is in hand.
        let mut pace = Pace::new(0.0);
        let mut at = spot(0.0, 0.0, 0.0);
        let caught = (1..=60).any(|step| {
            let next = spot(step as f32 * 2.0 * cars::DRIVEN_TOP_SPEED / 15.0, 0.0, 0.0);
            let taken = pace.take(&at, &next, f64::from(step) / 15.0);
            at = next;
            !taken
        });
        assert!(caught);
    }

    #[test]
    fn every_name_a_player_is_given_is_a_name() {
        // With any number after it: nothing the word filter takes for a
        // swear word, which a name may not have in it (`profile::name`).
        for name in NAMES {
            for number in [100, 482, 999] {
                let given = format!("{name} {number}");
                assert_eq!(profile::name(&given).as_deref(), Some(given.as_str()));
            }
        }
        assert!(profile::name(&new_name()).is_some());
        // And a name that has one is not taken from a device.
        assert_eq!(profile::name("asshole"), None);
    }

    #[test]
    fn a_jump_is_a_rise_a_body_can_make_and_a_flight_is_not() {
        let mut pace = Pace::new(0.0);
        // Up 1.64 m over the 0.39 s a jump takes to its top.
        assert!(pace.take(&spot(0.0, 0.0, 0.0), &spot(0.0, 1.64, 0.0), 0.39));
        let mut pace = Pace::new(0.0);
        assert!(!pace.take(&spot(0.0, 0.0, 0.0), &spot(0.0, 20.0, 0.0), 0.5));
        // Off the edge of the world.
        let mut pace = Pace::new(0.0);
        assert!(!pace.take(&spot(580.0, 0.0, 0.0), &spot(582.0, 0.0, 0.0), 0.5));
    }

    #[test]
    fn riding_the_car_is_a_walk_on_it_and_getting_off_is_where_it_went() {
        let on = |x: f32, y: f32, z: f32| spot(x, y, z).aboard(Some(0));
        let mut pace = Pace::new(0.0);
        // Running up to the car, 25 m out on the inner road, and jumping on.
        let road = spot(25.0, -0.2, 3.0);
        assert!(pace.take(&spot(24.6, -0.2, 3.0), &road, 1.0 / 15.0));
        assert!(pace.take(&road, &on(-2.5, 1.0, 0.4), 2.0 / 15.0));
        // Standing on it while it drives, and walking about on it: still,
        // then a walk, in its own space.
        let mut at = on(-2.5, 1.0, 0.4);
        for step in 3..=40 {
            let next = on(-2.5 + (step - 3) as f32 * 0.2, 1.0, 0.4);
            assert!(pace.take(&at, &next, f64::from(step) / 15.0), "step {step}");
            at = next;
        }
        // Thirty seconds on, off it where it has taken you: up to its top
        // speed all that time, and a run, from where you got on.
        let off = spot(25.0 + 30.0 * cars::TOP_SPEED, -0.2, 3.0);
        assert!(pace.take(&at, &off, 30.0 + 40.0 / 15.0));
        // Further than it could have taken you is a leap.
        let mut pace = Pace::new(0.0);
        assert!(pace.take(&road, &on(0.0, 1.0, 0.0), 1.0));
        assert!(!pace.take(&on(0.0, 1.0, 0.0), &spot(-400.0, 0.0, 300.0), 3.0));
        // Nor is anywhere far off the car a place on it.
        let mut pace = Pace::new(0.0);
        assert!(!pace.take(&road, &on(40.0, 1.0, 0.0), 1.0));
        let mut pace = Pace::new(0.0);
        assert!(pace.take(&road, &on(0.0, 1.0, 0.0), 1.0));
        assert!(!pace.take(&on(0.0, 1.0, 0.0), &on(0.0, 1.0, 30.0), 1.1));
    }

    #[test]
    fn the_fountain_throwing_you_up_is_a_rise_a_body_can_make() {
        // The town's fountain throws whoever stands in its top bowl, 1.4 m
        // up, 9 m higher (the game's `fountain::THROW_HEIGHT`): up at the
        // speed that takes them that high under the game's gravity, 22 m/s²,
        // over twice as fast as a jump, and down at one and a half times
        // that. Moves are sent fifteen times a second; the game moves 120.
        let floor = 1.4f32;
        let (mut y, mut rising) = (floor, (2.0f32 * 22.0 * 9.0).sqrt());
        let mut pace = Pace::new(0.0);
        let mut at = spot(0.0, y, 0.0);
        for step in 1..=30 {
            for _ in 0..8 {
                let dt = 1.0 / 120.0;
                rising -= if rising > 0.0 { 22.0 } else { 33.0 } * dt;
                y = (y + rising * dt).max(floor);
            }
            let next = spot(0.0, y, 0.0);
            assert!(pace.take(&at, &next, f64::from(step) / 15.0), "step {step}, {y} m up");
            at = next;
        }
        assert_eq!(y, floor, "back down in the bowl");
    }

    #[test]
    fn a_ground_slam_is_a_move_a_body_can_make() {
        // Bridge Wars' Ground Slam (since 2026-12-13,
        // `bridge_wars::black::slam::Leap`): its device flies the body
        // along the leap and tells it fifteen times a second, as it tells
        // a walk. Every reach, onto ground as high, 2.5 m higher (a slam
        // lays down nobody further over or under) and 5 m higher, and the
        // two a person may hold one after the other, each begun as the
        // last comes down.
        use roundtown_net::bridge_wars::black::slam::{Leap, SLAM_FURTHEST, SLAM_NEAREST};
        for far in [SLAM_NEAREST, 6.0, SLAM_FURTHEST] {
            for climb in [0.0, 2.5, 5.0] {
                let mut pace = Pace::new(0.0);
                let mut feet = Vec3::new(0.0, 0.25, 0.0);
                let mut at = spot(feet.x, feet.y, feet.z);
                let mut now = 0.0f64;
                for _ in 0..2 {
                    let leap = Leap::aimed(feet, 0.4, far, |_| Some(feet.y + climb));
                    let mut age = 0.0f32;
                    while !leap.down(age) {
                        age += 1.0 / 15.0;
                        now += 1.0 / 15.0;
                        let there = leap.at(age);
                        let next = spot(there.x, there.y, there.z);
                        assert!(pace.take(&at, &next, now), "{far} m, {climb} m up, {age} s in, {there}");
                        at = next;
                    }
                    feet = leap.to;
                }
            }
        }
    }

    #[test]
    fn a_ground_slam_from_far_under_where_it_comes_down_is_no_move_a_body_can_make() {
        // Why one is never begun more than `SLAM_CLIMB` under where it
        // would come down (`Leap::climbs_too_far`, the slam checker's
        // finding 1, 2026-12-13): 12 m under the ground it is aimed onto,
        // as someone falling past an island's edge is, its flight is
        // refused here, and the server would lay people down where the
        // slammer never got.
        use roundtown_net::bridge_wars::black::slam::Leap;
        let feet = Vec3::new(0.0, -11.75, 0.0);
        let leap = Leap::aimed(feet, 0.0, 4.0, |_| Some(0.25));
        let mut pace = Pace::new(0.0);
        let mut at = spot(feet.x, feet.y, feet.z);
        let mut age = 0.0f32;
        let mut refused = false;
        while !leap.down(age) && !refused {
            age += 1.0 / 15.0;
            let there = leap.at(age);
            let next = spot(there.x, there.y, there.z);
            refused = !pace.take(&at, &next, f64::from(age));
            at = next;
        }
        assert!(refused, "{leap:?}");
    }

    #[test]
    fn a_jump_on_a_leap_potion_is_a_rise_a_body_can_make() {
        // Bridge Wars' leap potion has a jump go five times as high
        // (`bridge_wars::LEAP`): up at the square root of five times a
        // jump's 8.5 m/s, 19 m/s, which is 8.2 m under the game's gravity,
        // and slower than the fountain throws. Three of them one after
        // another, each begun as the last comes down, as someone on the
        // potion jumps; and a run of 14 m/s across the ground all the
        // while, as someone on a speed potion too goes.
        let floor = 0.25f32;
        let speed = 8.5 * roundtown_net::bridge_wars::leap_speed();
        let (mut x, mut y, mut rising) = (0.0f32, floor, speed);
        let mut highest = floor;
        let mut pace = Pace::new(0.0);
        let mut at = spot(x, y, 0.0);
        let mut jumps = 1;
        for step in 1..=75 {
            for _ in 0..8 {
                let dt = 1.0 / 120.0;
                rising -= if rising > 0.0 { 22.0 } else { 33.0 } * dt;
                y += rising * dt;
                x += 14.0 * dt;
                if y <= floor {
                    // Down, and up again at once.
                    y = floor;
                    rising = speed;
                    jumps += 1;
                }
                highest = highest.max(y);
            }
            let next = spot(x, y, 0.0);
            assert!(pace.take(&at, &next, f64::from(step) / 15.0), "step {step}, {y} m up");
            at = next;
        }
        assert!(jumps >= 3, "{jumps} jumps");
        assert!((highest - floor - 8.2).abs() < 0.2, "{highest}");
    }
}
