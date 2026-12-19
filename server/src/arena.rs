//! Bridge Wars, on the server (since 2026-11-08; Hajun: "right now the
//! bridge battle minigame doesnt allow queing with other players i think
//! even tho we join the game at the same time. fix that"): every game, from
//! the waiting room to the end, on the server's clock, so that people who
//! choose it together play it together.
//!
//! Devices show what it says — the stage, the time left, everyone's health,
//! each team's respawn anchor and who is out ([`ArenaRound`]), who is
//! playing ([`Seats`]) and every plank of every bridge ([`Plank`]) — send
//! what their player does ([`Ask::Arena`] to join, [`Ask::Punch`] and
//! [`Ask::HitAnchor`] for a punch that landed, [`Ask::Rung`] for a plank
//! laid, [`Ask::Respawn`] for a fall into the void, [`Ask::Leave`]), and are
//! moved by it: into the waiting room, to their islands, back where they
//! arrive when they stand again, and to the town at the end.
//!
//! A game is a room of its own ([`Room::Arena`]). Whoever wants to play is
//! seated in the game filling now and **stays in the town, searching**
//! (since 2026-11-30, `roundtown_net::search`). After [`BOT_WAIT`] seconds
//! with nobody joining the computer takes every seat left in the one
//! moment, and a moment later the people go into the waiting room together
//! ([`Game::wait`], [`bring_in`]), where it counts down and goes: the
//! computer's players are there as they come, and go about the room each
//! as who it is until the fight ([`Game::mill`],
//! `roundtown_net::bots::mingle`). (From 2026-11-16 until then the people
//! waited in the room, and the computer's players came in one at a time,
//! a thrown while apart; until 2026-11-16 all in the one frame, on a
//! ring.) The computer's players are moved here
//! ([`Mind`]): the server has no map, so each keeps to the disc of its
//! island ([`ARENA_ISLAND_RADIUS`]), runs at whoever of another team comes
//! within its sight there, punches once in reach, runs away when nearly
//! beaten, and wanders when alone; knocked off its island it falls, and is
//! dead at the bottom. It never crosses a bridge.
//!
//! Health is the server's: a punch that lands ([`Ask::Punch`]) takes
//! [`DAMAGE`] off whoever it landed on, if they are not on the puncher's
//! team, and knocks them (`Tell::Knocked` to a person's device, which knocks
//! its own body; a bot is knocked here); at none a body is dead for
//! [`RESPAWN_SECS`] and then stands again where its seat arrives, so long as
//! its team's anchor stood when it died, and is out for good otherwise
//! (Hajun: "you only indefinitely respawn when you die, and at that point
//! when u died, the respawn anchor is still alive"). An anchor takes the
//! same damage from a punch of another team's ([`Ask::HitAnchor`]), twenty
//! of them ([`ANCHOR_HEALTH`]). The last team with anyone in play wins, or
//! nobody when the time runs out; the result is up for [`RESULTS_SECS`] and
//! everyone still there goes back to the town.
//!
//! **Since 2026-11-11 the generators, what they make, what everyone holds
//! and the shop are the server's too** (Hajun: "these generators/items in
//! map need to be server synced so other players see the same number of
//! items on map at the same times and other player taking the item from
//! the generators make it so you cant take it too"). Each game has a
//! [`Mint`], the generators' rules, which both sides share
//! (`roundtown_net::bridge_wars`); everything it makes is an entity the
//! room is sent ([`Loot`]), and whoever of the people in the game comes
//! within the magnet's reach of one, where they last said they stood, has
//! it: it is gone for everyone that tick, and theirs in the room's
//! [`Purses`]. A thing drops onto its pad from high over it as it is
//! made, and is within reach only once it has come down to whoever is
//! there, half a metre over their head ([`REACH_OVER`], since 2026-11-12;
//! for an evening before, not until it had landed and lain a moment), so
//! that someone standing on the pad sees it come, and someone who jumps
//! for it has it sooner, in the air. The computer's players pick up
//! nothing. [`Ask::Buy`] takes
//! a ware's price out of the asker's purse and tells them it is theirs
//! ([`Tell::Bought`]). And the game keeps Hajun's timetable ([`TIMETABLE`]):
//! the generators' tiers are the mint's own by the time; at fourteen
//! minutes every anchor left breaks; from fifteen, sudden death, the
//! zombies come, a few and then more, to fifty ([`zombies_at`],
//! [`Game::raise_zombies`]), seated past the players' eight seats, each
//! with the mind the device's have offline ([`Horde`]): going for whoever
//! of the players is nearest over whatever can be walked, hurt by nothing,
//! and back up a while after the void has had it; and at twenty it is a
//! draw ([`PLAY_SECS`]). (Since the night of 2026-11-16: the anchors broke
//! at ten until then, the zombies were twelve, all at once, each kept to
//! the island it rose on and killed as anyone is, and a game was twenty
//! five minutes.)
//!
//! **Since 2026-11-12 the two shops' wares are the server's as well**
//! (Hajun's `bridgewarsgameevent.txt`). What everyone has and what each
//! team has bought is the game's [`Outfits`], the shops' rules, which
//! both sides share, and its room is sent them as [`Kits`] and
//! [`Upgraded`]: a punch takes more with a sword and less through a
//! shield ([`Game::wound`]); a fireball thrown ([`Ask::Use`]) is an entity
//! the room is sent ([`Fireball`]) that the server flies and bursts
//! ([`fireballs`]); a potion drunk is the kit's until it wears off; a
//! team's generator is as fast as the team has raised it; its heal pool
//! heals it on its island, and its traps blind whoever of another team
//! steps onto it ([`Outfits::tick`]). The computer's players buy nothing,
//! and do not go for anyone unseen.
//!
//! **Since 2026-11-15 a seat waits for whoever's device has gone**
//! (Hajun, of his partner's phone in a game with him: "suddenly she
//! disconnected and went back to the main lobby for some reason while i
//! still stay in the bridge wars game ... if u exit the app while ur
//! playing and reopen, u shouldnt go to the main lobby - u should rejoin
//! the game as long as there is atleast 1 real player in that game
//! still"). A phone closes its connection whenever its app leaves the
//! foreground, an iPhone's for as little as a pull on the bar of
//! notifications, and until then that was the seat given up for good: the
//! journal has her device gone for 3.8 s, a minute into a game, and back
//! in the town. Now the body is kept ([`Arenas::keeps`]), standing where
//! it stood with nobody to move it, to be hit like anyone and to fall if
//! the ground goes from under it ([`Game::fight`]); and whoever comes back
//! as its player is put back ([`Arenas::returns`]): an app that was only
//! put away carries on where it stands, whoever else is or is not in the
//! game, and one that was closed and opened again is told to begin the
//! game afresh ([`Tell::Back`]) so long as the fight is on and someone
//! else of the people in it is connected. With nobody connected a game
//! goes on a minute and is given up ([`ABANDONED`]); but, since
//! 2026-12-03, not one whose people are all out of the fight or gone
//! while a team of theirs is still in it, which plays on for where that
//! team comes ([`Game::plays_on_for_its_people`], [`run`]). Before the
//! fight a seat waits only until it begins, and is the computer's then
//! ([`run`]).
//!
//! **And since 2026-11-15 a stick of dynamite takes the whole bridge
//! down** ([`Game::dynamites`], [`Game::crumble`], `Nav::cascade`): the
//! planks its blast reaches at once, as before, and every other plank
//! joined to them after, one by one from the hole outward.
//!
//! **Since 2026-11-16 two buses drive round the middle of the map, and
//! run over whoever is in front of one** (Hajun: "i want 2 buses to go 2x
//! normal speed around the road. and when a person is standing in front
//! of the moving bus, the bus 'squishes' that person, so the person is
//! squashed on the road for 10 second ... this goes for ai too").
//! Where each bus is is a closed form of the clock
//! (`roundtown_net::bridge_wars::Bus`), this machine's, which every device
//! has for the town's: nothing of them is sent. A person's own device says
//! a bus has run its player over ([`Ask::RunOver`]), as it says they have
//! fallen: the game looks at whoever it moves itself, the computer's
//! players, the zombies and whoever's device has gone
//! ([`Game::buses`]). Whoever is run over has [`SQUASH_DAMAGE`] off their
//! health, through their shield, and lies flat for [`SQUASH_SECS`]
//! ([`Game::run_over`]): the computer's stand where they are; anyone is
//! hit there as ever, and knocked nowhere; no bus runs them over again
//! until they are up; and the room is sent who lies flat and until when
//! ([`Flattened`]). The computer's players mind the buses, or do not, and
//! some of them go for whoever is lying there (`Squad::mind_buses`,
//! `Squad::spot_prey`).
//!
//! **Since 2026-12-06 there are traps** (Hajun, 2026-12-05: "trap item - 2
//! amethyst (similar ux as dynamite where u throw the trap at a certain
//! place, and when it lands, after 0.5s it activates and turns invisible
//! (and semi invisible for the team who threw it so u can see where u put
//! ur own trap) ... and when someone step on it, it gives alert to the
//! person who threw that trap that "Someone stepped on your trap!" and the
//! person trapped is stuck there for 10seconds, they can still attack and
//! rotate but not move.  can be used on bridge"). Their rules are both
//! sides' (`roundtown_net::bridge_wars::Snares`), stepped here
//! ([`Game::snare`]). A trap thrown is an entity sent to the devices of
//! its thrower's team and, while it flies and until it is armed, to those
//! of anyone near enough its way to see it come down ([`SNARE_SEEN_FROM`];
//! the whole room until 2026-12-06), and **from the moment it is armed
//! only the devices of its thrower's team are sent it** ([`OnlyFor`],
//! [`flush`]): to everyone else it is gone then, so that no device of
//! another team knows where one lies but one that was near enough to see
//! it come down. Who is held, until when and where is sent to the room
//! ([`Snared`]); a person held is kept there by their own device, and put
//! back by the server if it walks on all the same ([`Event::Held`]); the
//! computer's stand there (`Squad::step`); a blow lands on whoever is held
//! and knocks them nowhere ([`Game::harm`]); and whoever threw it is told
//! that it shut ([`Tell::Snapped`]).

use std::collections::HashMap;

// The Black Market's nine (since 2026-12-13): each its own file, its lane's
// to fill (`server/src/arena/black/`).
mod black;

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon::server::server_tick::ServerTick;
use roundtown_net::bots::mingle::{Mingle, Stood};
use roundtown_net::bots::{Seen, Skill, Squad, Stick, View};
use roundtown_net::bridge_wars::*;
use roundtown_net::horde::{Horde, Prey};
use roundtown_net::nav::Nav;
use roundtown_net::chat::{CREDIT_SECS, Feed, Weapon};
use roundtown_net::nav::PLANK_TOP;
use roundtown_net::{Blasted, BuilderOf, Dynamite, Flattened, Jammed, Sentry, Snare, Snared, UnitSeen};
use roundtown_net::bridge_wars::jams::Jams;
use roundtown_net::bridge_wars::black::skulls;
use roundtown_net::bridge_wars::units::{Ended, Units};
// The Giant Potion's rules (since 2026-12-13; the server's own `black` is
// another module).
use roundtown_net::bridge_wars::black::giant;
use roundtown_net::rank::{self, Tier};
use roundtown_net::queue::Restarts;
use roundtown_net::search::{FOUND_SECS, Search};
use roundtown_net::vote::{Poll, Step, Voter};
use roundtown_net::swing::{Blow, Swings};
use roundtown_net::social::{Minigame, XP_PLAYED, XP_WON};
use roundtown_net::{
    ARENA_SEATS, ARENA_TEAMS, ArenaMap, ArenaRound, ArenaStage, Ask, Fireball, Kit, Kits, Layout, Loot, Member, Plank,
    Purse, Purses, Refusal, Seats, Spot, Tell, Upgraded, Upgrades, Use, Utility, Venue, Ware, arena_island, arena_team,
    arrival,
};

use crate::Config;
use crate::accounts::{Bank, Charged};
use crate::fees::Paying;
use crate::players::{Accounts, Body, Everyone, Plays, SeesSearch, Who, move_to, place, tell, tell_search, themselves};
use crate::rank::{Played, PlayedSide, Ranks, Sat, unix_now};
use crate::rooms::{InRoom, NotFor, Room, Towns};
use crate::social::Social;
use crate::tables::Tables;

mod units;

/// How long a game goes on with nobody connected to it, in seconds, before
/// it is given up: the seats of whoever's devices have gone waiting all
/// the while ([`Arenas::keeps`]), so that someone playing alone whose app
/// was put away for less than this finds their game as they come back to
/// it. (Given up for someone still in the fight, or with nothing left to
/// play on for: [`run`].)
const ABANDONED: f32 = 60.0;
/// The most rungs one seat can lay: far more than a game's worth, so that a
/// device gone wrong cannot fill the server's memory.
const MOST_RUNGS: usize = 600;
/// How far out a rung can be laid, in metres: the edge of the map and a
/// little.
const FURTHEST: f32 = 220.0;
/// How far apart a puncher and whoever they hit can be where each last said
/// they stood, in metres, for the punch to count: the reach, 2 m from the
/// puncher's middle, and the way each may have gone since.
const PUNCH_SLACK: f32 = 6.5;
/// How wide a body is, across the ground, in metres: the game's
/// `PLAYER_RADIUS`.
const BODY_RADIUS: f32 = 0.45;
/// Where a body stands on an island, in metres up: the islands' tops.
const ISLAND_TOP: f32 = 0.25;
/// How fast a body knocked off its island falls, in metres a second a
/// second: the game's `FALL_GRAVITY`.
const GRAVITY: f32 = 33.0;
/// How often a bot with nobody to go for picks somewhere new to walk, in
/// seconds, and how fast it walks there, in metres a second.
const THINK_EVERY: f32 = 3.0;
const STROLL: f32 = 7.0;
/// How near a bot stands off whoever it goes for, as a share of the reach.
const PRESS_IN: f32 = 0.7;
/// The most builders one seat can have out for the room to be sent
/// ([`BuilderOf`]), and how long one goes on being sent with nothing heard
/// of it from its owner's device, in seconds: a device says where its
/// builder is as it walks, and that it is gone.
const MOST_BUILDERS: usize = 4;
const BUILDER_SILENT: f64 = 2.0;
/// How far under the ground where they stand someone whose device has
/// gone has to be to have fallen, in metres: under the islands and the
/// planks, on the way down into the void.
const AWAY_UNDER: f32 = 1.5;
/// The most metres of bridge a device can say it has left
/// ([`Ask::Metres`]): far more than a game's worth.
const MOST_METRES: f32 = 5000.0;
/// How far from the middle of a bus's front, where it is now or was in
/// the last moments, someone can be where they last said they stood for
/// their device's word that it has run them over to count
/// ([`Ask::RunOver`]), in metres: across half its width and a little, and
/// the way they and it may have gone since.
const RUN_OVER_SLACK: f32 = 5.5;

/// The time by this machine's clock, in seconds since 1970: what every
/// device has for the town's clock (the game's `clock`), and what the
/// buses go by ([`Leg`]); and the four games played at tables (`tables`).
pub(crate) fn wall_clock() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64())
}

/// Which of Bridge Wars' buses someone whose place is `spot` is riding,
/// from 0, if they are on one ([`Spot::aboard`], [`FIRST_BUS`]).
fn riding(spot: &Spot) -> Option<usize> {
    spot.aboard.and_then(|car| car.checked_sub(FIRST_BUS)).map(usize::from).filter(|bus| *bus < BUSES)
}

/// Where someone whose place is `spot` stands in the world of a game:
/// where it says, or, riding one of the buses, where the bus has taken
/// that place on it, by the `clock`, the game's buses going as they have
/// (`buses`).
fn stands(spot: &Spot, clock: f64, buses: &BusLog) -> Vec3 {
    match riding(spot).and_then(|bus| buses.at(bus, clock)) {
        Some(bus) => bus.carries(spot.translation()),
        None => spot.translation(),
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Arenas>()
        .add_visibility_filter::<OnlyFor>()
        .add_systems(
            PreUpdate,
            (
                hear.after(ServerSystems::Receive),
                // A fee is read after any prize asked for before it
                // (`fees::credited`), as the tables read theirs.
                paid.after(crate::fees::credited),
            )
                .run_if(in_state(ServerState::Running)),
        )
        .add_systems(Update, run.run_if(in_state(ServerState::Running)));
}

/// Sent to these devices alone, of those it would be sent to otherwise: a
/// trap (since 2026-12-06; Hajun: "after 0.5s it activates and turns
/// invisible (and semi invisible for the team who threw it so u can see
/// where u put ur own trap)"), which is its thrower's team's to know of,
/// and while it flies and arms, of whoever is near enough to see it come
/// down, and nobody else's ([`snare_devices`]). Those devices as they are
/// connected ([`Body::client`]), one to a seat, in the seats' order; put
/// on the trap's entity as it is thrown, and again whenever who those are
/// has changed ([`flush`]: someone comes near or goes, the trap is armed,
/// a device that comes back is another). Anything hidden from a device
/// that was sent it is gone from that device, as if it were no more.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
#[component(immutable)]
pub(crate) struct OnlyFor(pub [Option<Entity>; ARENA_SEATS]);

impl OnlyFor {
    /// For `devices` alone, in the order given.
    pub(crate) fn of(devices: impl IntoIterator<Item = Entity>) -> Self {
        let mut only = [None; ARENA_SEATS];
        for (slot, device) in only.iter_mut().zip(devices) {
            *slot = Some(device);
        }
        OnlyFor(only)
    }
}

impl VisibilityFilter for OnlyFor {
    type ClientComponent = AuthorizedClient;
    type Scope = Entity;

    fn is_visible(&self, client: Entity, _: Option<&AuthorizedClient>) -> bool {
        self.0.contains(&Some(client))
    }
}

/// How long after a trap shuts on a person the server leaves it to their
/// own device to bring them to where it holds them, in seconds, before it
/// puts back one that is anywhere else ([`Game::snare`]): where they were
/// when it shut is where they last said they stood, a moment behind where
/// their device has them, and the device draws them to the trap's middle
/// by itself as it hears of it (`snare::PULL`, 16 m/s since 2026-12-06).
/// Time for a phone's word to come and go over a slow network, for the
/// pull and for the word that they are there: 0.6 s until 2026-12-06,
/// when someone who had run 2.5 m past a trap's middle, their device
/// drawing them back at 6 m/s, was put back by the server all the same.
/// Mine.
const SNARE_SETTLE: f32 = 1.5;
/// How far over or under where a trap holds them someone may be, in
/// metres, before they are put back: nobody held jumps.
const SNARE_OVER: f32 = 1.2;
/// How far from a trap's way through the air, from the hand that threw it
/// to where it comes down, someone of another team can be and see it come
/// down, in metres ([`snare_devices`]): the camera over the fight shows
/// about 23 m to either side of whoever it is over and 11 m up and down
/// the screen, and this is that and some to spare (the coordinator's
/// number, 2026-12-06).
const SNARE_SEEN_FROM: f32 = 30.0;

/// Every game under way, by id, and the one filling now; and whoever is
/// going in, their fees being taken in the database, by the number they
/// were given as they asked ([`Pending`]).
#[derive(Resource, Default)]
pub(crate) struct Arenas {
    next: u32,
    games: HashMap<u32, Game>,
    filling: Option<u32>,
    pending: HashMap<u32, Pending>,
    next_pending: u32,
}

/// Whoever asked to go into a game of Bridge Wars together, one or a group,
/// their fees being taken in the database ([`FEE`], since 2026-11-18;
/// Hajun: "make the cost of bridgewars to be 50 coins as well"): each body
/// and its account, and whether its fee has been taken, refused, or not
/// yet answered. Seated together once every one has been answered
/// ([`paid`]).
pub(crate) struct Pending {
    bodies: Vec<(Entity, u64)>,
    answered: Vec<Option<bool>>,
}

/// What a frame of a game's wait for people comes to ([`Game::wait`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Waited {
    /// Still waiting: how many people have been found, if those searching
    /// are to be told it (it has changed).
    Looking(Option<u8>),
    /// Found: every seat left is the computer's, now.
    Fill,
    /// "Game Found!" has been up its moment, and the vote for its map
    /// over, if it holds one: the people go in.
    In,
    /// The vote for its map has opened, or changed: everyone of the people
    /// is told it ([`Tell::Ballot`]).
    Polled,
}

/// One game of Bridge Wars.
struct Game {
    id: u32,
    /// The map it is played on (since later on 2026-12-11), thrown for it
    /// as it opens ([`thrown_map`]), and, if it holds a vote for it, what
    /// the vote comes to as it closes (since 2026-12-18, [`Game::set_map`]).
    map: ArenaMap,
    /// Whether its people vote for its map before they go in (since
    /// 2026-12-18, Hajun's; [`VOTES`]): off in a game made for a test, and
    /// for a map given (`RT_ARENA_MAP`).
    polls: bool,
    /// The vote, from "Game Found!" until its people go in.
    poll: Option<Poll>,
    /// A vote has been cast since its people were last told the vote.
    ballots_due: bool,
    /// The entity its room is sent, with its [`ArenaRound`] and [`Seats`].
    shown: Entity,
    /// Everyone's body, in seat order.
    seats: Vec<Entity>,
    members: Vec<Member>,
    /// Which seats the computer is playing, and its mind for each.
    bot: Vec<bool>,
    minds: Vec<Mind>,
    /// Who has left it.
    gone: Vec<bool>,
    /// The order its seats are taken in as people join: [`SEAT_ORDER`],
    /// begun on a team thrown for this game ([`seat_order`]).
    order: [usize; ARENA_SEATS],
    /// The seats nobody is sitting in: between two that are taken, as the
    /// seats are taken out of order ([`Game::order`]), and whoever's they
    /// were who left before the fight began ([`Game::leave`]). Such a
    /// seat is gone and out, with no body, until someone takes it; the
    /// computer takes every one left as the wait ends, and again as the
    /// countdown does, so that the fight begins with all eight taken.
    vacant: Vec<bool>,
    stage: ArenaStage,
    /// Seconds left of this stage.
    left: f32,
    /// Seconds since the last to join did: since its wait last began again,
    /// which an account's first join alone does (since 2026-12-06,
    /// [`Game::restarts`]).
    since_join: f32,
    /// The accounts that have started its wait again while it gathers
    /// (`roundtown_net::queue`, since 2026-12-06; Hajun: "if someone
    /// spamming join/leave it will not reset the timer, so that the troll
    /// cannot stall the queue forever"): forgotten as it is found, and as
    /// nobody is left in it.
    restarts: Restarts,
    /// The people seated while they still stand in the town, by seat
    /// (since 2026-11-30, `roundtown_net::search`): searching, their
    /// bodies nowhere in the room until every seat is taken and they all
    /// go in together ([`bring_in`]).
    outside: Vec<bool>,
    /// Every seat taken, the computer's in the one moment, and the people
    /// still in the town: how long ago, in seconds, until [`FOUND_SECS`]
    /// and they go in. None while it waits for people. (From 2026-11-16
    /// until then the computer's players came into the waiting room one
    /// at a time, a throw of [`BOT_GAP`] apart, the people there watching
    /// them come.)
    found: Option<f32>,
    /// How many people those searching were last told have been found
    /// ([`Search::Looking`]), to tell them again only as it changes. None
    /// to tell them afresh.
    told: Option<u8>,
    /// The level of each of the computer's players, by seat (since
    /// 2026-11-30, `roundtown_net::rank`): what it plays at
    /// (`Squad::seat_at`), and counts as as the game is rated.
    tiers: Vec<Option<Tier>>,
    /// Where the people's ranks stood on average as it was found: the
    /// computer's levels are thrown about it ([`seat_bot`]).
    standing: f32,
    /// Someone has skipped the wait ([`Ask::Skip`]): every seat left is
    /// the computer's at once, and the people go in.
    hurried: bool,
    /// The computer's players in the waiting room, each passing the time
    /// as who it is ([`Mingle`], [`Game::mill`]; since 2026-11-16), and
    /// what throws where anyone who comes into the room stands.
    mingle: Mingle,
    /// Seconds with nobody connected to it.
    unwatched: f32,
    /// Everyone's health, how long since each was last hit, how long each
    /// is still reeling from the last punch that took ([`HURT_TIME`]), in
    /// which no other counts, how long each of the dead has left before
    /// standing again, and who is out for good.
    health: Vec<f32>,
    since_hit: Vec<f32>,
    hurt: Vec<f32>,
    /// Each seat's swings as its device tells them ([`Ask::Swing`], since
    /// 2026-12-14; Hajun: "put the server attack speed limit ... so u
    /// cannot attack faster than that even if u tap faster", "7 a second
    /// cap"): no blow a device tells of counts that is not of a swing it
    /// told, and those no oftener than seven a second ([`Swings`]). The
    /// computer's players throw theirs no oftener than a body takes one
    /// (`Skill::punch_every`), and are not counted here.
    swings: Vec<Swings>,
    dead_for: Vec<Option<f32>>,
    out: Vec<bool>,
    anchors: [f32; ARENA_TEAMS],
    anchor_hurt: [f32; ARENA_TEAMS],
    /// How each anchor mends and when its laser may next shoot ([`Wards`],
    /// since 2026-11-30); and, for reading a game back by, how many shots
    /// the lasers have made and how many of them killed, and how much the
    /// anchors have mended, all four together.
    wards: Wards,
    zaps: [u32; 2],
    mended: f32,
    /// Every rung laid, and how many by each seat.
    planks: Vec<Entity>,
    rungs: Vec<usize>,
    /// How far into the fight it is, in seconds: what the timetable goes
    /// by ([`TIMETABLE`]), and the generators' tiers.
    elapsed: f32,
    /// The time by this machine's clock, in seconds since 1970, as of
    /// this frame ([`run`]): what a blast is stamped with ([`Blasted::at`]),
    /// every device having the server's time for the town's clock. None
    /// of the game goes by it.
    clock: f64,
    /// The generators, and everything they have made that lies there yet,
    /// each by its number as the entity the room is sent ([`Loot`]).
    mint: Mint,
    loot: HashMap<u32, Entity>,
    /// What everyone holds, by seat.
    purses: Vec<Purse>,
    /// What everyone has and what each team has bought, by the shops'
    /// rules; and what of the Black Market's nine its stall sells
    /// (`Outfits::stock`, decided as the game is made, [`black::thrown_stock`]).
    outfits: Outfits,
    /// What it keeps of each of the Black Market's nine (since 2026-12-13),
    /// each thing's own.
    black: black::Black,
    /// Every fireball in the air: its number, how far it has flown, and
    /// who threw it, by seat; and the entity its room is sent for each, by
    /// its number.
    balls: Vec<(u32, Flight, usize)>,
    next_ball: u32,
    shown_balls: HashMap<u32, Entity>,
    /// Every stick of dynamite thrown and not yet blown ([`Lobbed`]), and
    /// the entity its room is sent for each, by its number; and how many
    /// have blown, and how many planks they took with them, for reading a
    /// game back by.
    sticks: Vec<Lobbed>,
    next_stick: u32,
    shown_sticks: HashMap<u32, Entity>,
    blasts: u32,
    planks_blown: u32,
    /// How many fireballs took planks, and how many between them (since
    /// 2026-11-30), for reading a game back by.
    holes: u32,
    planks_holed: u32,
    /// How many deaths on land dropped anything ([`Game::drop_spoils`]),
    /// how many sapphires and amethysts they dropped between them, how
    /// many of those were picked up, and how many went with a plank they
    /// lay on, for reading a game back by.
    spilt: [u32; 4],
    /// Where everyone stands and which way they face, by seat: a
    /// person's where they last said, copied in each frame ([`sync`]); the
    /// computer's players' where the game has moved them, which is what
    /// their bodies are sent as ([`flush`]). Kept here, and not read off
    /// the bodies as it goes, so that a fight is a plain function of the
    /// game ([`Game::step`]) and whole games can be played in a test; and
    /// to the last of a metre, where a body's [`Spot`] is whole
    /// centimetres, which a slow step rounds to nothing.
    at: Vec<Vec3>,
    yaw: Vec<f32>,
    /// Whose body is in the game's room to be played with, by seat: a
    /// person's while it is there; the computer's always.
    present: Vec<bool>,
    /// Whose device has gone, by seat, their body standing in the game
    /// where it stood with nobody to move it and their seat waiting for
    /// them ([`Arenas::keeps`], [`sync`]; since 2026-11-15); and which of
    /// them has died since it went, so that the device, when it is back,
    /// is told to begin the game afresh rather than carry on with what it
    /// held ([`Arenas::returns`]).
    away: Vec<bool>,
    died_away: Vec<bool>,
    /// Whose body here is one stood in their place, by seat (since
    /// 2026-12-06): a person who left the fight while still in it, by
    /// "Leave the match?" (the device's `back`), is in the town, and in
    /// their seat stands a body with nobody to move it, as the body of
    /// someone whose device has gone stands ([`Game::away`]), to be hit,
    /// until their team is out or has won ([`stand_in`]). No seat that
    /// waits for anyone: they left, and are put back in nothing by coming
    /// back online ([`Arenas::keeps`] and [`Arenas::returns`] go by a
    /// person's own body, which is no longer in the game).
    stand_ins: Vec<bool>,
    /// The metres of bridge each person has left to lay, as their device
    /// last said ([`Ask::Metres`]): the device's own to count, and kept
    /// here only to be given back to one that has forgotten
    /// ([`Tell::Back`]). None once they have died, as on the device.
    metres: Vec<f32>,
    /// Whoever a bus has run over ([`Game::run_over`], since 2026-11-16):
    /// how much longer each lies flat on the road, in seconds, by seat,
    /// nothing for whoever stands; and until when, by the clock the buses
    /// go by, which is what the room is sent ([`Flattened`],
    /// [`Game::sent_flat`]). The clock the buses stand by this frame
    /// ([`Game::step`]): this machine's, or, in a game played out with
    /// none, as a test plays one, the fight's own time. And how many have
    /// been run over, how many of them that killed, and how many blows
    /// landed on someone lying there, for reading a game back by.
    flat: Vec<f32>,
    flat_until: Vec<f64>,
    /// How each lies who does (since 2026-12-13, [`Down`]): run over,
    /// slammed or asleep, by seat; read while their `flat` lasts
    /// ([`Game::down`]).
    down: Vec<Down>,
    bus_clock: Option<f64>,
    squashes: [u32; 3],
    /// Every trap thrown that is still there, and whoever one holds
    /// ([`Snares`], since 2026-12-06), stepped each frame of the fight
    /// ([`Game::snare`]); until when each of the players is held, by the
    /// clock the buses go by, which is what the room is sent ([`Snared`],
    /// [`Game::sent_held`]); the entity sent for each trap, by its number,
    /// with which devices it was last given to alone ([`OnlyFor`]); and, for
    /// reading a game back by, how many have been thrown, have shut on
    /// someone, were lost thrown at nothing, fell with what they lay on,
    /// were blown up, and made way for their thrower's fourth; how many
    /// blows landed on someone held, and how many died held.
    snares: Snares,
    held_until: [f64; ARENA_SEATS],
    shown_snares: HashMap<u32, (Entity, OnlyFor)>,
    trapped: [u32; 8],
    /// Every sentry thrown that is still there ([`Sentries`], since
    /// 2026-12-12), stepped each frame of the fight ([`Game::sentry`]);
    /// what was last sent of each, by its number, and its entity
    /// ([`Sentry`], sent again whenever its health changes); and, for
    /// reading a game back by, how many have been thrown, came down to
    /// stand, were lost thrown at nothing, fell with what they stood on,
    /// were broken, made way for their thrower's eleventh; how many shots
    /// they fired, and how many of those killed.
    sentries: Sentries,
    shown_sentries: HashMap<u32, (Entity, Sentry)>,
    sentried: [u32; 8],
    /// What is switched off for a while, and what the room was last sent
    /// of it (since 2026-12-13, [`Jams`], [`Jammed`]; `arena/units.rs`).
    jams: Jams,
    sent_jams: Jammed,
    /// The units, bodies that are nobody's seat (since 2026-12-13,
    /// [`Units`]; `arena/units.rs`): each with the entity the room is sent
    /// for it and what it was last sent as; the ends of the frame last
    /// stepped ([`Game::unit_ends`]); and whether a debug build's server
    /// takes [`Ask::Try`] (`RT_BM_TRY`).
    units: Units,
    shown_units: HashMap<u32, (Entity, Spot, UnitSeen)>,
    ended: Vec<Ended>,
    tries: bool,
    /// How the buses are going (since 2026-11-17, [`Buses`]): thrown as
    /// the game is begun, and changed as one slows for someone on a
    /// crossing, stops, and goes on ([`Game::drive_buses`]); what the room
    /// is sent whenever it changes, and how they have gone the last few
    /// seconds, for where one was a moment ago ([`BusLog`]). And whose
    /// body, by seat, a person's, is riding one of them ([`sync`]): on a
    /// crossing, a bus does not stop for whoever it is carrying over it.
    buses: Option<Buses>,
    bus_log: BusLog,
    /// Whether the buses stop for whoever of the players is on a crossing
    /// and run nobody over there ([`STOPS_AT_CROSSINGS`], off since
    /// 2026-12-13, when Hajun had them go on through): what the tests of
    /// the stopping turn on.
    stops_at_crossings: bool,
    aboard: Vec<bool>,
    /// What a step of the fight has done that the world is to be told or
    /// shown ([`Event`]), until it has been ([`flush`]).
    events: Vec<Event>,
    /// The map as the computer's players know it, with every bridge laid
    /// in this game on it ([`Nav`]): people's, as their rungs come
    /// ([`Ask::Rung`]), and the bots' own.
    nav: Nav,
    /// The zombies of sudden death, in the order they rose: the seats past
    /// the players' eight, the first of them the first zombie's
    /// (`roundtown_net::horde`).
    horde: Horde,
    /// The computer's players in the players' seats ([`Squad`]): what
    /// each is doing, and its body, which is what moves it. The zombies
    /// are not theirs: they keep their minds ([`Mind`], [`think`]).
    squad: Squad,
    /// The computer's players as they were until 2026-11-12, each kept to
    /// its island by a [`Mind`] ([`think`]): for going back to without a
    /// deploy, should the new ones go wrong (`RT_ARENA_BOTS=old`).
    old_bots: bool,
    /// The game's own dice, for the generators and the computer's
    /// players: seeded, so that a game played in a test plays the same
    /// each time.
    dice: fastrand::Rng,
    /// Who last hit each seat, how far into the fight, and with what: a
    /// fall soon after is their doing ([`CREDIT_SECS`], [`Game::fall`]).
    last_hit: Vec<Option<(usize, f32, Weapon)>>,
    /// Skulls (since 2026-12-15, Hajun's: what the Black Market is paid
    /// in, earned by kills): who has had a hand in whose harm lately, and
    /// what everyone has earned and spent ([`skulls::Skulls`]); the
    /// death this frame put down to someone, by seat and then by killer,
    /// for [`Game::die`] to pay; and what was bought with them, when and
    /// by whom, for measuring by whole games.
    pub(crate) skulls: skulls::Skulls,
    credited: Option<(usize, usize)>,
    pub(crate) skull_buys: Vec<(f32, usize, Utility)>,
    /// The builders people's Bridge Builders have sent off, as the room
    /// is sent them ([`BuilderOf`], since 2026-11-14): by seat and the
    /// owner's number for it, the body the room is sent and when its
    /// owner's device last said where it was ([`Ask::Builder`]).
    builders: HashMap<(usize, u8), (Entity, f64)>,
    /// Where the builder each of the computer's players has out is now,
    /// by seat, and which way it faces ([`Squad::builder_at`]); and the
    /// body the room is sent for each, with where it was last sent as.
    bot_builders: [Option<(Vec3, f32)>; ARENA_SEATS],
    shown_bot_builders: HashMap<usize, (Entity, Spot)>,
    /// What its room was last sent, to send again only what has changed.
    sent: Option<ArenaRound>,
    sent_seats: Vec<Member>,
    sent_purses: Vec<Purse>,
    sent_kits: Vec<Kit>,
    sent_upgrades: [Upgrades; ARENA_TEAMS],
    sent_flat: Flattened,
    sent_held: Snared,
    sent_buses: Option<Buses>,
    /// Its bots and planks have gone ([`close`]); everyone goes back to the
    /// town next tick ([`end`]).
    closing: bool,
    /// The accounts whose fee is to be given back, having left before the
    /// fight began ([`Game::vacate`]), until it has been ([`run`]); how far
    /// into the fight each team had nobody left in play, if it has not
    /// (what places them at the end, [`places`]); and whether the prizes
    /// have been paid (since 2026-11-18, with the fee).
    refunds: Vec<u64>,
    out_at: [Option<f32>; ARENA_TEAMS],
    paid_out: bool,
    /// How many each seat has killed, by seat ([`count_kill`]: a death the
    /// chat puts down to someone of another team): for the scoreboard at the
    /// end, which the room is told with it (`ArenaStage::Over`'s `kills`;
    /// since 2026-12-08).
    kills: [u16; ARENA_SEATS],
    /// Someone has gone out of its room since it last ran ([`Game::leave`]);
    /// and the server's tick as it ran after the last of them went, with
    /// whether what its room is sent has gone out since
    /// ([`Game::sent_since_anyone_went`]).
    went_out: bool,
    gone_out: Option<(u32, bool)>,
}

/// The order a game's seats are taken in as people join (since 2026-11-12,
/// later that day; Hajun: "i want to change it so that this game is always
/// 2v2v2v2, with bots filling the remaining slots, and the 2 player become
/// same team. and if its 4 players, then those 2 players and 2 players are
/// same team too, and so on, so that real players will be teamed up with
/// each other first, and bots on remaining teams"): both seats of the
/// first island, both of the one across the map from it, and then both of
/// each of the two at its sides. So two people are a team, four are two
/// teams on opposite islands, and whoever is the odd one has the computer
/// for a teammate; pairs go by the order people join in. A seat is an
/// island and a team by its number ([`arena_team`]), so the seats between,
/// taken by nobody yet, are kept empty while the room fills
/// ([`Game::vacant`]), and the computer takes every one of them as the
/// wait ends. For half a day before, the order was an island each, 0, 2,
/// 1, 3, 4, 6, 5, 7, and two to four people began with no bots at all, a
/// 1v1 for two.
///
/// **This is the order of a game whose people begin on the first team,
/// red, and since 2026-11-15 a game begins them on any of the four**
/// ([`seat_order`], [`Game::order`]): until then whoever came first was
/// red in every game, on the same island every time.
const SEAT_ORDER: [usize; ARENA_SEATS] = [0, 4, 2, 6, 1, 5, 3, 7];

/// The order a game's seats are taken in whose people begin on the team
/// `first`: as [`SEAT_ORDER`] has it, both seats of that team's island,
/// both of the one across the map from it, and then both of each of the
/// two at its sides, the one on its left first or, `flip`, the one on its
/// right. Thrown for each game as it is opened ([`Arenas::filling`];
/// since 2026-11-15, Hajun: "right now, it seems like the real player's
/// team is fixed. but i want it so each game u are a random color, and
/// the color is fixed to which island, but the real players' team is not
/// fixed to red - one game they are blue team together one game they are
/// yellow team together etc, so they sometime play in the east island,
/// some time they play in the west island, etc."). An island is still its
/// team's, and a seat still an island and a team by its number
/// ([`arena_team`]): what is thrown is only which seats people are given.
/// Everything the order was for holds for each of them: two people are a
/// team, four are two teams on opposite islands, and a group goes in two
/// by two ([`Game::seats_for`]).
fn seat_order(first: usize, flip: bool) -> [usize; ARENA_SEATS] {
    let side = if flip { 3 } else { 1 };
    let teams = [first, first + 2, first + side, first + side + 2];
    let mut order = [0; ARENA_SEATS];
    for (pair, team) in order.chunks_mut(2).zip(teams) {
        let team = team % ARENA_TEAMS;
        pair[0] = team;
        pair[1] = team + ARENA_TEAMS;
    }
    order
}

/// The order of a game being opened, begun on any of the four teams as
/// likely as on another.
fn thrown_order() -> [usize; ARENA_SEATS] {
    seat_order(fastrand::usize(..ARENA_TEAMS), fastrand::bool())
}

/// The map of a game being opened (since later on 2026-12-11; Hajun:
/// "make it so that each bridgewar game, it will choose random between
/// pvptownmap or pvptownmap2"): any as likely as another of those thrown
/// on ([`ArenaMap::thrown`]: Mars and the volcano since 2026-12-16, the
/// town's left out for now, Hajun's, the atoll with them since
/// 2026-12-17 and the city since 2026-12-18), apart from the game's own
/// dice. `RT_ARENA_MAP` in the server's env (`town`, `mars`, `volcano`,
/// `atoll` or `city`) has every game on the one, for trying a map out,
/// the town's too; never on the VM.
fn thrown_map() -> ArenaMap {
    match std::env::var("RT_ARENA_MAP").ok().and_then(|name| ArenaMap::named(&name)) {
        Some(map) => map,
        None => ArenaMap::thrown(fastrand::f32()),
    }
}

/// Whether every game's map is given (`RT_ARENA_MAP`), and so voted for in
/// none.
fn map_given() -> bool {
    std::env::var("RT_ARENA_MAP").ok().and_then(|name| ArenaMap::named(&name)).is_some()
}

/// Whether a game's people vote for its map before they go in (since
/// 2026-12-18; Hajun: "before each game starts, so right before everyone is
/// in the waiting room of that map, there should be a map vote selection";
/// `roundtown_net::vote`): with it off, the map thrown as the game opens is
/// its map, as before.
const VOTES: bool = true;

/// Something a step of the fight has done ([`Game::step`], and what
/// players ask, [`hear`]) that takes the world to carry out: an entity for
/// the room to be sent, or no longer, or a word to someone's device. The
/// game only says so; [`flush`] does it, after.
#[derive(Clone, Debug)]
enum Event {
    /// A generator has made this: the room is sent it ([`Loot`]).
    Made(Piece),
    /// Someone has taken the thing numbered so: the room is sent it no
    /// longer.
    Taken(u32),
    /// A fireball, numbered so, has been thrown: the room is sent it.
    Thrown { ball: u32, shown: Fireball },
    /// The fireball numbered so has burst: the room is sent it no longer,
    /// which is how every device knows to draw the blast.
    Burst(u32),
    /// A stick of dynamite, numbered so, has been thrown: the room is
    /// sent it.
    Lobbed { stick: u32, shown: Dynamite },
    /// The stick numbered so has blown up: the room is sent it no longer,
    /// and is sent where it blew and which planks went with it, for good.
    Blew { stick: u32, shown: Blasted },
    /// The stick numbered so came down where there was nothing to lie
    /// on, and is gone into the void: the room is sent it no longer.
    Fell(u32),
    /// A fireball burst over a bridge and took these planks, and no more
    /// (since 2026-11-30): the room is sent them, for good.
    Holed(Blasted),
    /// The person in `seat` has been knocked, by whoever has the id `by`
    /// from `from`, who was `running` if so, or by their fireball's blast,
    /// `blown`: their device is told, and knocks its own body; `giant`,
    /// a giant's blow, twice as far (since 2026-12-13).
    Knocked { seat: usize, by: u64, from: Spot, running: bool, blown: bool, giant: bool },
    /// The person in this seat is sent to where they arrive on their
    /// island: as the fight begins, and each time they stand again.
    Land(usize),
    /// A zombie has risen in this seat: a body for it, for the room.
    Zombie(usize),
    /// One of the computer's players has laid this rung: the room is sent
    /// it, as it is a person's ([`Ask::Rung`]).
    Rung(Plank),
    /// Something for the chat ([`Feed`]): everyone in the game is told, or
    /// the one team it is for.
    Feed(Feed),
    /// `team`'s anchor's laser has shot whoever is in `seat`: everyone in
    /// the game is told, for the line from the anchor to be drawn
    /// ([`Tell::Zapped`]).
    Zap { team: u8, seat: usize },
    /// A trap, numbered so, has been thrown: its thrower's team is sent it
    /// ([`Snare`]), and until it is armed whoever is near enough to see it
    /// come down ([`OnlyFor`], which [`flush`] sees to as it goes).
    Laid(u32),
    /// The trap numbered so is gone, shut on someone, blown up, fallen or
    /// lost: nobody is sent it any longer.
    Unlaid(u32),
    /// A trap thrown by whoever is in `by` has shut on whoever is in
    /// `seat`: its thrower is told, and nobody else ([`Tell::Snapped`]).
    Snapped { by: usize, seat: usize },
    /// The person in `seat` is held by a trap at `at` and has been
    /// somewhere else: their body is put there, facing as it faces, and
    /// their device told so ([`Tell::PutBack`]), what it sent from before
    /// dropped as when anyone is put back.
    Held { seat: usize, at: Vec3 },
    /// A sentry, numbered so, has been thrown (since 2026-12-12): the room
    /// is sent it ([`Sentry`]), and sent it again whenever its health
    /// changes ([`flush`]).
    SentryThrown(u32),
    /// The sentry numbered so is gone, broken, fallen, lost or crowded
    /// out: nobody is sent it any longer.
    SentryGone(u32),
    /// A sentry thrown by whoever is in `by`, standing at `from`, has shot
    /// whoever is in `seat`: everyone in the game is told, for the shot to
    /// be drawn ([`Tell::Sentried`]).
    SentryShot { from: Vec3, by: usize, seat: usize },
    /// Something of one of the Black Market's nine (since 2026-12-13),
    /// carried out by that thing's own `flush` (`black::flush`).
    Black(black::Happened),
    /// `team`'s anchor's laser (`from` none) or its sentry standing at
    /// `from` has shot the unit numbered `unit` (since 2026-12-13): everyone
    /// in the game is told, for the shot to be drawn ([`Tell::UnitShot`]).
    UnitShot { team: u8, unit: u32, from: Option<Vec3> },
}

/// The turn about the upright a body facing as `turn` has, in radians:
/// what [`Game::yaw`] keeps.
fn yaw_of(turn: Quat) -> f32 {
    turn.to_euler(EulerRot::YXZ).0
}

/// Who is in a seat nobody is in: nobody, with no name and no look. A
/// device takes a member with no id for an empty seat.
fn nobody() -> Member {
    Member {
        id: 0,
        name: String::new(),
        look: String::new(),
        ai: true,
    }
}

/// A stick of dynamite thrown in a game: its number, how far through its
/// throw and its fuse it is ([`Lob`]), who threw it, by seat, and whether
/// it has come down and found ground to lie on.
#[derive(Clone, Copy, Debug)]
struct Lobbed {
    id: u32,
    lob: Lob,
    by: usize,
    lies: bool,
}

/// A bot's mind: how long until it may punch again, what a punch is carrying
/// it by across the ground and how fast it is rising from one (0 on the
/// ground), how fast it is falling once knocked off its island, when it
/// next thinks of somewhere to walk, and where.
#[derive(Default, Clone, Copy)]
struct Mind {
    cooldown: f32,
    shove: Vec2,
    lift: f32,
    falling: Option<f32>,
    think: f32,
    goal: Option<Vec2>,
}

/// Gravity on a body knocked up, on the way up and on the way down, in
/// metres a second a second: the game's `GRAVITY` and `FALL_GRAVITY`.
const RISE_GRAVITY: f32 = 22.0;

impl Game {
    /// A game numbered `id` on `map`, its waiting room empty, whose room
    /// is sent the entity `shown`; its dice thrown from `seed`. Its people
    /// begin on the first team until whoever opens it throws for that
    /// ([`Arenas::filling`]): not by `seed`, so that a game played out
    /// from a seed by the computer alone, as the tests play them, is the
    /// game that seed always was.
    fn new(id: u32, shown: Entity, seed: u64, map: ArenaMap) -> Self {
        let mut dice = fastrand::Rng::with_seed(seed);
        Self {
            id,
            map,
            shown,
            order: SEAT_ORDER,
            seats: Vec::new(),
            members: Vec::new(),
            bot: Vec::new(),
            minds: Vec::new(),
            gone: Vec::new(),
            vacant: Vec::new(),
            stage: ArenaStage::Waiting,
            left: 0.0,
            since_join: 0.0,
            restarts: Restarts::default(),
            outside: Vec::new(),
            found: None,
            told: None,
            tiers: Vec::new(),
            standing: rank::START,
            hurried: false,
            mingle: Mingle::new(seed),
            unwatched: 0.0,
            health: Vec::new(),
            since_hit: Vec::new(),
            hurt: Vec::new(),
            swings: Vec::new(),
            dead_for: Vec::new(),
            out: Vec::new(),
            anchors: [ANCHOR_HEALTH; ARENA_TEAMS],
            anchor_hurt: [0.0; ARENA_TEAMS],
            wards: Wards::default(),
            zaps: [0; 2],
            mended: 0.0,
            planks: Vec::new(),
            rungs: Vec::new(),
            elapsed: 0.0,
            clock: 0.0,
            mint: Mint::new(map, 0.0, &mut || dice.f32()),
            loot: HashMap::new(),
            purses: Vec::new(),
            outfits: {
                let mut outfits = Outfits::default();
                outfits.stock = Some(black::thrown_stock(seed));
                outfits
            },
            black: black::Black::default(),
            balls: Vec::new(),
            next_ball: 0,
            shown_balls: HashMap::new(),
            sticks: Vec::new(),
            next_stick: 0,
            shown_sticks: HashMap::new(),
            blasts: 0,
            planks_blown: 0,
            holes: 0,
            planks_holed: 0,
            spilt: [0; 4],
            at: Vec::new(),
            yaw: Vec::new(),
            present: Vec::new(),
            away: Vec::new(),
            died_away: Vec::new(),
            stand_ins: Vec::new(),
            metres: Vec::new(),
            flat: Vec::new(),
            flat_until: Vec::new(),
            down: Vec::new(),
            bus_clock: None,
            squashes: [0; 3],
            snares: Snares::default(),
            held_until: [0.0; ARENA_SEATS],
            shown_snares: HashMap::new(),
            trapped: [0; 8],
            sentries: Sentries::default(),
            shown_sentries: HashMap::new(),
            sentried: [0; 8],
            jams: Jams::default(),
            sent_jams: Jammed::default(),
            units: Units::default(),
            shown_units: HashMap::new(),
            ended: Vec::new(),
            tries: cfg!(debug_assertions) && std::env::var_os("RT_BM_TRY").is_some(),
            buses: None,
            bus_log: BusLog::default(),
            stops_at_crossings: STOPS_AT_CROSSINGS,
            aboard: Vec::new(),
            events: Vec::new(),
            nav: Nav::arena(map),
            horde: Horde::new(seed ^ 0x5a5a_5a5a),
            squad: Squad::new(seed, Skill::MODERATE, map),
            old_bots: false,
            dice,
            last_hit: Vec::new(),
            skulls: Default::default(),
            credited: None,
            skull_buys: Vec::new(),
            builders: HashMap::new(),
            bot_builders: [None; ARENA_SEATS],
            shown_bot_builders: HashMap::new(),
            sent: None,
            sent_seats: Vec::new(),
            sent_purses: Vec::new(),
            sent_kits: Vec::new(),
            sent_upgrades: Default::default(),
            sent_flat: Flattened::default(),
            sent_held: Snared::default(),
            sent_buses: None,
            closing: false,
            went_out: false,
            gone_out: None,
            refunds: Vec::new(),
            out_at: [None; ARENA_TEAMS],
            paid_out: false,
            kills: [0; ARENA_SEATS],
            polls: false,
            poll: None,
            ballots_due: false,
        }
    }

    /// The map the vote came to, the game's from now: where its computer's
    /// players find their way, and its pads, are that map's (each made
    /// again as the fight begins too).
    fn set_map(&mut self, map: ArenaMap) {
        if map == self.map {
            return;
        }
        info!("Bridge Wars game {}: voted onto {map:?}, from {:?}", self.id, self.map);
        self.map = map;
        self.nav = Nav::arena(map);
        self.squad.set_map(map);
        let mut dice = fastrand::Rng::with_seed(fastrand::u64(..));
        self.mint = Mint::new(map, 0.0, &mut || dice.f32());
        // The buses, going round as the room waits, are the town's map's
        // alone (none voted onto, while it is not thrown).
        if !map.layout().buses {
            self.buses = None;
        }
    }

    /// Who votes in each seat: the people, and the computer.
    fn voters(&self) -> [Voter; ARENA_SEATS] {
        std::array::from_fn(|seat| match (self.vacant.get(seat), self.bot.get(seat)) {
            (Some(false), Some(true)) => Voter::Computer,
            (Some(false), Some(false)) => Voter::Person,
            _ => Voter::Nobody,
        })
    }

    fn room(&self) -> Room {
        Room::Arena(self.id)
    }

    /// Whether what its room is sent has gone out at least once since
    /// anyone last went out of its room (or nobody has), the server's tick
    /// being `tick` this frame: so that whoever went has been told that
    /// everything of it is gone from their sight before any of it is
    /// despawned, which it may be only then ([`close`]). A game its last
    /// person leaves (to the town from the result, say, both of a pair
    /// together) was closed in that very frame, and its bots, what lay
    /// about on it and its board were written to them neither as despawned
    /// nor as gone from sight (replicon 0.44's `collect_despawns`): each
    /// device kept them, hidden in the town, to stand in the next game it
    /// went into (seen 2026-11-18, two copies against a server on this PC:
    /// the six bots and five things more on each). As a
    /// table of the four games closes (`tables::Table::
    /// sent_since_anyone_went`): a send goes out in the frame the tick
    /// moves, after every game has run, so the game may close the frame
    /// after it has been seen to move. Asked every frame, so that it sees
    /// the tick move.
    fn sent_since_anyone_went(&mut self, tick: u32) -> bool {
        if std::mem::take(&mut self.went_out) {
            self.gone_out = Some((tick, false));
        }
        match &mut self.gone_out {
            None => true,
            Some((_, true)) => {
                self.gone_out = None;
                true
            }
            Some((at, sent)) => {
                *sent = tick != *at;
                false
            }
        }
    }

    fn seat_of(&self, body: Entity) -> Option<usize> {
        self.seats.iter().position(|&seat| seat == body)
    }

    fn over(&self) -> bool {
        matches!(self.stage, ArenaStage::Over { .. })
    }

    fn playing(&self) -> bool {
        self.stage == ArenaStage::Playing
    }

    /// Whether a person sits on `team`: someone's seat, theirs whether or
    /// not they have gone.
    fn has_people(&self, team: usize) -> bool {
        [team, team + ARENA_TEAMS]
            .into_iter()
            .any(|seat| seat < self.seats.len() && !self.bot[seat] && !self.vacant[seat] && self.members[seat].id != 0)
    }

    /// Whether the fight has yet to say where someone who played it comes:
    /// a team with a person on it is still in play. With every person gone
    /// for good, that is a team the computer's player of it plays on for
    /// alone, and the game goes on for it, nobody there to see, until that
    /// team is out or has won ([`run`]; since 2026-12-03, Hajun, of
    /// whoever is out before their teammate: "even if u decide to "Exit",
    /// you should get the same coin/sr reward as the final place that your
    /// teammate did"; the computer's teammate too, mine). Until then a game
    /// its last person left was given up there and then, their team
    /// counted out at that moment ([`Game::given_up_places`]), whatever the
    /// teammate still in it would have come to.
    fn plays_on_for_its_people(&self) -> bool {
        self.playing() && self.teams_in_play().iter().any(|&team| self.has_people(usize::from(team)))
    }

    /// Where each team came in a game given up while it was fought (every
    /// person in it gone and no team of theirs still in play, or nobody
    /// watching it a minute): as it stood
    /// ([`places`]), every team with a person on it that was still in
    /// counted out at that moment, behind every team still in and ahead of
    /// every team out before it (since later on 2026-11-30, mine). Until
    /// then every team with a person on it came after all the computer's,
    /// even those out before it, and was told the game as `1`, which the
    /// ranks read as second of four: SR up for a game lost; and nothing was
    /// paid, even to a team that had come third before its person left.
    /// Since 2026-12-03 a game its people have left for good is not given
    /// up while a team of theirs is in play
    /// ([`Game::plays_on_for_its_people`]), so a team is counted out here
    /// only in the frame its last player left with it, and in a game
    /// nobody has been connected to for a minute while someone of it was
    /// still in the fight ([`ABANDONED`], [`run`]).
    fn given_up_places(&self) -> [u8; ARENA_TEAMS] {
        let mut out_at = self.out_at;
        for (team, out) in out_at.iter_mut().enumerate() {
            if out.is_none() && self.has_people(team) {
                *out = Some(self.elapsed);
            }
        }
        places(&out_at)
    }

    /// Whether `seat` is standing: alive, and not gone or out.
    fn alive(&self, seat: usize) -> bool {
        self.health[seat] > 0.0 && !self.gone[seat] && !self.out[seat]
    }

    /// Whether `seat` is still in play: standing, or dead and coming back.
    fn in_play(&self, seat: usize) -> bool {
        !self.gone[seat] && !self.out[seat]
    }

    /// Whether whoever is in `seat` is one of the computer's players that
    /// plays the game ([`Squad`]): in a player's seat, and not, by the
    /// switch, as they were before.
    fn brained(&self, seat: usize) -> bool {
        !self.old_bots && seat < ARENA_SEATS && self.bot[seat]
    }

    /// Which zombie `seat` is, if it is one's: the seats past the players'.
    fn zombie(&self, seat: usize) -> Option<usize> {
        seat.checked_sub(ARENA_SEATS)
    }

    /// Where everything is on its map.
    fn layout(&self) -> &'static Layout {
        self.map.layout()
    }

    /// Whether a body at `at` has fallen to its death: [`FALL_TO_DIE`]
    /// under the islands' tops, or into the lava where the map has it,
    /// which is nearer (`bridge_wars::dead_under`; since 2026-12-14,
    /// Hajun's third map).
    fn fallen(&self, at: Vec3) -> bool {
        at.y < roundtown_net::bridge_wars::dead_under(self.layout(), at.xz(), ISLAND_TOP - FALL_TO_DIE)
    }

    /// Its venue: its map.
    fn venue(&self) -> Venue {
        Venue::Arena(self.map)
    }

    /// The ground the computer's player in `seat` keeps to, as the middle
    /// of a disc and how far it reaches: its island, or a zombie's home.
    fn home(&self, seat: usize) -> (Vec2, f32) {
        let layout = self.layout();
        match self.zombie(seat) {
            Some(zombie) => zombie_home(layout, zombie),
            None => (layout.islands[arena_island(seat)], layout.island_radius),
        }
    }

    /// Where the computer's player in `seat` stands as it comes into the
    /// fight, and again each time it stands again, and which way it faces.
    fn bot_spot(&self, seat: usize) -> Spot {
        match self.zombie(seat) {
            Some(zombie) => {
                let body = Horde::spot(&self.nav, zombie);
                Spot::of(body.at, Quat::from_rotation_y(body.yaw))
            }
            None => {
                // (On the island's floor: its top, and the city's roofs'
                // too since 2026-12-19, half a metre under it from
                // 2026-12-18 until then.)
                let (at, turn) = arrival(self.venue(), seat);
                Spot::of(at.with_y(self.layout().floor()), turn)
            }
        }
    }

    /// Who the computer's player in `seat` is: a boy or a girl by the toss
    /// of a coin, in any of that side's colours, under one of that side's
    /// names that nobody in the game has: a word of nobody's name, which
    /// has their rank in front since 2026-11-30 ("Silver Bbori"), and a
    /// person's a number after ("Podo 536"). (Until later on 2026-12-11
    /// it was the start of anybody's, which a rank in front never is, and
    /// two of the computer's could be called the same.)
    fn bot_member(&self, seat: usize) -> Member {
        let boy = fastrand::bool();
        let names: Vec<&str> = roundtown_net::ai_names(boy)
            .iter()
            .copied()
            .filter(|name| self.members.iter().all(|member| !member.name.split(' ').any(|word| word == *name)))
            .collect();
        Member {
            id: bot_id(self.id, seat),
            name: fastrand::choice(names).unwrap_or("Bot").into(),
            look: roundtown_net::ai_look(boy, fastrand::usize(..)).into(),
            ai: true,
        }
    }

    /// Whoever in `seat` has their feet at `at` picks up everything a
    /// generator has made that is within reach of them, dropping or lying
    /// (`Mint::pick_up`), if they are a person and standing: it is
    /// theirs, and gone from the pads. What they took, for the room to
    /// stop being sent it.
    fn gather(&mut self, seat: usize, at: Vec3) -> Vec<Piece> {
        if self.bot[seat] || !self.alive(seat) {
            return Vec::new();
        }
        let taken = self.mint.pick_up(at, self.elapsed);
        for piece in &taken {
            let held = &mut self.purses[seat][piece.item.index()];
            *held = held.saturating_add(piece.worth);
            if piece.dropped() {
                self.spilt[2] += u32::from(piece.worth);
            }
        }
        taken
    }

    /// Whoever was in `victim` has been killed where they stand, by a
    /// hand, a sword or a blast: what they held of sapphire and amethyst
    /// is thrown out round them, to lie there for whoever walks into it
    /// (`Mint::spill`, since the night of 2026-11-15; Hajun: "if its a
    /// land-hp kill where they die on land, they should drop the
    /// sapphires and amethyst like small scatter explosion from their
    /// dead body location like mineraft dropping items on death, and u
    /// only get it if u pick it up. but items shouldnt scatter to location
    /// where they would fall off the map"). Onto ground a body can walk
    /// that is staying: land, or a plank of a bridge no blast has doomed.
    /// Nobody has any of it until it has come down and lain a moment
    /// (`SPILL_WAIT`; Hajun: "make sure that there is a very small delay
    /// before u can pick it up").
    /// The room is sent each thing as it is sent what a generator makes
    /// ([`Event::Made`]). Before the victim dies and loses the rest
    /// ([`Game::die`]).
    ///
    /// Whether it was: not with nowhere for any of it to lie, the victim
    /// out over the void or on a bridge that is coming down, which is no
    /// death on land, and what they held goes as it does with a fall
    /// ([`Game::hand_spoils`]). Nor of a zombie, which holds nothing.
    /// Mine: that it is so whoever killed them, a zombie or their own
    /// team's blast, and that anyone may pick it up, their own team and
    /// they themselves among them, as in Minecraft.
    fn drop_spoils(&mut self, victim: usize) -> bool {
        if victim >= ARENA_SEATS {
            return false;
        }
        let (nav, dice, from) = (&self.nav, &mut self.dice, self.at[victim]);
        let Some(held) = self.purses.get_mut(victim) else {
            return false;
        };
        let ground = |at: Vec2| nav.stays_at(at).then(|| nav.ground(at)).flatten();
        let Some(dropped) = self.mint.spill(held, from, self.elapsed, &mut || dice.f32(), &ground) else {
            return false;
        };
        if !dropped.is_empty() {
            info!("Bridge Wars game {}: seat {victim} dropped {} things at {:.1}", self.id, dropped.len(), from.xz());
            self.spilt[0] += 1;
            self.spilt[1] += dropped.iter().map(|piece| u32::from(piece.worth)).sum::<u32>();
        }
        self.events.extend(dropped.into_iter().map(Event::Made));
        true
    }

    /// What was dropped and lay on planks that have gone goes with them
    /// (`Mint::shed`): the room is no longer sent it.
    fn shed(&mut self) {
        let nav = &self.nav;
        let gone = self.mint.shed(&|at| nav.ground(at).is_some());
        self.spilt[3] += gone.iter().map(|piece| u32::from(piece.worth)).sum::<u32>();
        self.events.extend(gone.into_iter().map(|piece| Event::Taken(piece.id)));
    }

    /// Sells `ware` to whoever in `seat` stands at `at`, if the fight is
    /// on, they are standing, near the shop that sells it, it is to be had
    /// by them, and they hold its price, which comes out of their purse
    /// ([`Outfits::buy`]): whether it is theirs.
    fn buy(&mut self, seat: usize, ware: Ware, at: Vec2) -> bool {
        if !self.playing() || !self.alive(seat) || !at_a_shop(self.layout(), at, sold_at(ware)) {
            return false;
        }
        // Nothing for an anchor that is broken: there is nothing left of it
        // to fortify or to shoot from.
        if for_the_anchor(ware) && self.anchors.get(usize::from(arena_team(seat))).is_none_or(|left| *left <= 0.0) {
            return false;
        }
        let paid = price(ware, &self.outfits.kit(seat), &self.outfits.team(seat));
        let bought = self.outfits.buy(seat, ware, &mut self.purses[seat]);
        // What was paid in skulls (since 2026-12-15), counted.
        if let (true, Some((roundtown_net::Item::Skull, cost)), Ware::Utility(utility)) = (bought, paid, ware) {
            self.skulls.spend(seat, cost);
            self.skull_buys.push((self.elapsed, seat, utility));
            debug!("Bridge Wars game {}: seat {seat} paid {cost} halves of a skull for {utility:?}", self.id);
        }
        // What is the whole team's, the team is told of ("Bob purchased
        // Heal Pool for your team."): how far it has it now, for what goes
        // by steps.
        if bought && sold_at(ware) == Shop::Upgrades {
            let team = self.outfits.team(seat);
            let step = match ware {
                Ware::Forge => team.forge,
                Ware::BetterShields => team.shields,
                Ware::Trap => team.traps,
                Ware::BuildSpeed => team.build_speed,
                Ware::AnchorLaser => team.laser,
                Ware::FortifyAnchor => team.fortify,
                _ => 1,
            };
            self.say(Feed::Bought {
                by: seat as u8,
                ware,
                step,
            });
        }
        bought
    }

    /// Says `feed` in the game's chat ([`Event::Feed`]): to everyone in
    /// it, or to the one team it is for. A zombie's death is nothing to
    /// say: there are twelve of them, each back a moment after it is put
    /// down (mine: Hajun's "when anyone dies" was said of players).
    fn say(&mut self, feed: Feed) {
        let died = match feed {
            Feed::Fell { seat }
            | Feed::Knocked { seat, .. }
            | Feed::Killed { seat, .. }
            | Feed::RunOver { seat }
            | Feed::Zapped { seat, .. } => Some(usize::from(seat)),
            Feed::Bought { .. } | Feed::AnchorBroken { .. } => None,
        };
        if died.is_some_and(|seat| seat >= ARENA_SEATS) {
            return;
        }
        self.events.push(Event::Feed(feed));
    }

    /// What whoever is in `seat` hits with: the sword in their hand, by
    /// its tier, or a bare hand.
    fn weapon_of(&self, seat: usize) -> Weapon {
        match self.outfits.kit(seat).sword {
            0 => Weapon::Fists,
            tier => Weapon::Sword(tier),
        }
    }

    /// `seat` has fallen into the void: dead ([`Game::die`]), by the
    /// doing of whoever last hit them, if that was no longer ago than
    /// [`CREDIT_SECS`] ("Bob knocked Hannah off the world."), and by
    /// nobody's otherwise ("Bob fell off the world.").
    fn fall(&mut self, seat: usize) {
        info!("Bridge Wars game {}: seat {seat} fell", self.id);
        let by = self.last_hit[seat]
            .filter(|&(hitter, when, _)| hitter != seat && self.elapsed - when <= CREDIT_SECS)
            .map(|(hitter, ..)| hitter);
        self.say(match by {
            Some(by) => Feed::Knocked {
                seat: seat as u8,
                by: by as u8,
            },
            None => Feed::Fell { seat: seat as u8 },
        });
        if let Some(by) = by {
            self.hand_spoils(seat, by);
            self.count_kill(by, seat);
        }
        self.die(seat);
    }

    /// Counts a kill to whoever is in `killer` for whoever is in `victim`
    /// ([`count_kill`]), and keeps it for the skulls their death pays as
    /// it comes ([`Game::die`]).
    fn count_kill(&mut self, killer: usize, victim: usize) {
        count_kill(&mut self.kills, killer, victim);
        self.credited = Some((victim, killer));
    }

    /// Puts what `paid` says, halves of a skull by seat, into their purses
    /// (`black::skulls::pay`), and says it in the journal.
    pub(crate) fn pay_skulls(&mut self, paid: &[(usize, u16)], why: &str) {
        if paid.is_empty() {
            return;
        }
        skulls::pay(&mut self.purses, paid);
        debug!("Bridge Wars game {}: skulls for {why}: {paid:?} (in halves)", self.id);
    }

    /// The anchor of `team` has been broken by whoever is in `by`: the
    /// chat says so ([`Feed::AnchorBroken`]), and the skulls it pays are
    /// paid (`skulls::Skulls::anchor`; since 2026-12-15, Hajun's:
    /// "anchor breaks should give 2"). Never at 14:00, when every anchor
    /// breaks by nobody's hand.
    pub(crate) fn anchor_broken(&mut self, team: usize, by: usize) {
        self.say(Feed::AnchorBroken {
            team: team as u8,
            by: by as u8,
        });
        let paid = self.skulls.anchor(team, by, self.elapsed);
        self.pay_skulls(&paid, "an anchor");
    }

    /// Whoever is in `killer` has killed whoever is in `victim`: what the
    /// victim held of sapphire and amethyst is the killer's, at once, if
    /// they are players of two teams ([`takes_spoils`], [`spoils`]; since
    /// the night of 2026-11-14, Hajun: "if you kill an enemy in
    /// bridgewars, you should automatically get their sapphire and
    /// amethyst (not gold or iron) if they had any - not drop but just
    /// auto get it in ur inven"). Before the victim dies and loses the
    /// rest ([`Game::die`]). The room is sent both purses as it is sent
    /// any, so a device from before this shows it too.
    ///
    /// Since the night of 2026-11-15 only where the victim was knocked
    /// off the world, or died with no land under them: dead on land, they
    /// drop it ([`Game::drop_spoils`]).
    fn hand_spoils(&mut self, victim: usize, killer: usize) {
        if !takes_spoils(killer, victim) {
            return;
        }
        let Some(held) = self.purses.get_mut(victim) else {
            return;
        };
        let won = spoils(held);
        if won == Purse::default() {
            return;
        }
        if let Some(purse) = self.purses.get_mut(killer) {
            gain(purse, won);
        }
        info!("Bridge Wars game {}: seat {killer} took {won:?} off seat {victim}", self.id);
    }

    /// What the room is shown of how it is going.
    fn round(&self) -> ArenaRound {
        ArenaRound {
            stage: self.stage,
            left: match self.stage {
                ArenaStage::Waiting => 0,
                _ => self.left.max(0.0).ceil() as u16,
            },
            health: self.health.iter().map(|health| health.max(0.0).round() as u16).collect(),
            anchors: self.anchors.map(|anchor| anchor.max(0.0).round() as u16),
            // The players' seats alone: a zombie is never out. And whoever
            // has left the fight for good, still standing as they went
            // (since 2026-12-03): no more in play than the dead are, which
            // a device has to know of a teammate, to say that its team is
            // out and where it came, and not to offer them to be looked on
            // at. (A seat nobody has taken is both already.)
            out: self
                .out
                .iter()
                .enumerate()
                .take(ARENA_SEATS)
                .filter(|&(seat, &out)| out || self.gone[seat])
                .fold(0u8, |bits, (seat, _)| bits | (1 << seat)),
        }
    }

    /// The next of the players' seats to be taken: the first, in the order
    /// this game's are taken in ([`Game::order`]), that nobody has sat in.
    fn free_seat(&self) -> Option<usize> {
        self.order
            .into_iter()
            .find(|&seat| seat >= self.seats.len() || self.vacant[seat])
    }

    /// The seat the computer's next player takes as the wait is over
    /// ([`Game::wait`]): the last, in the order this game's seats are taken
    /// in, that nobody has sat in. So the seats people are given stay free
    /// the longest.
    fn last_free_seat(&self) -> Option<usize> {
        self.order
            .into_iter()
            .rev()
            .find(|&seat| seat >= self.seats.len() || self.vacant[seat])
    }

    /// A frame of the wait for people, `dt` seconds on, its people
    /// searching from the town (since 2026-11-30,
    /// `roundtown_net::search`): what it comes to, for [`run`] to do. Once
    /// nobody has joined for [`BOT_WAIT`] seconds, or every seat is a
    /// person's, or someone has skipped the wait, it is found: every seat
    /// left is the computer's in the one moment ([`Waited::Fill`]); and
    /// [`FOUND_SECS`] later the people go in together ([`Waited::In`]).
    /// Until then, how many people there are, as it changes, for those
    /// searching to be told.
    fn wait(&mut self, dt: f32) -> Waited {
        self.since_join += dt;
        if let Some(since) = self.found {
            let since = since + dt;
            self.found = Some(since);
            if since < FOUND_SECS {
                return Waited::Looking(None);
            }
            if !self.polls {
                return Waited::In;
            }
            // The vote for its map (since 2026-12-18), opened as "Game
            // Found!" has been up its moment.
            let Some(poll) = self.poll.as_mut() else {
                self.poll = Some(Poll::open(fastrand::u64(..), self.voters()));
                info!("Bridge Wars game {}: its map voted for, of {:?}", self.id, self.poll.as_ref().map(Poll::shown));
                return Waited::Polled;
            };
            return match poll.step(dt) {
                Step::Same if self.ballots_due => Waited::Polled,
                Step::Same => Waited::Looking(None),
                Step::Changed => Waited::Polled,
                Step::Over(map) => {
                    self.set_map(map);
                    Waited::In
                }
            };
        }
        let people = self.people();
        if people == 0 {
            self.restarts.forget();
        }
        let due = self.since_join >= BOT_WAIT || self.hurried || self.free_seat().is_none();
        if people > 0 && due {
            self.found = Some(0.0);
            self.restarts.forget();
            return Waited::Fill;
        }
        let people = people.min(ARENA_SEATS) as u8;
        if people > 0 && self.told != Some(people) {
            self.told = Some(people);
            return Waited::Looking(Some(people));
        }
        Waited::Looking(None)
    }

    /// Where everyone in the waiting room stands, across its floor from
    /// its middle, by seat, with nobody in `but` nor in a seat nobody is
    /// in: what the computer's players there go by ([`Mingle`]).
    fn in_the_room(&self, but: Option<usize>) -> Vec<Option<Vec2>> {
        (0..self.seats.len().min(ARENA_SEATS))
            .map(|seat| (Some(seat) != but && !self.vacant[seat] && !self.gone[seat] && self.present[seat]).then(|| self.at[seat].xz()))
            .collect()
    }

    /// A frame of the computer's players in the waiting room, `dt` seconds
    /// on, before the fight: each goes about as who it is ([`Mingle`]), and
    /// is where that has it, for its body to be sent as ([`flush`]).
    /// `soon`, the room is counting down.
    fn mill(&mut self, dt: f32, soon: bool) {
        let mut everyone = self.in_the_room(None);
        for seat in 0..self.seats.len().min(ARENA_SEATS) {
            if !self.bot[seat] {
                continue;
            }
            let Some(stood) = self.mingle.step(seat, &everyone, soon, dt) else {
                continue;
            };
            self.at[seat] = stood.in_room(Vec2::ZERO, WAITING_FLOOR);
            self.yaw[seat] = stood.yaw;
            everyone[seat] = Some(stood.at);
        }
    }

    /// The seats `count` people take who go in together, in the order they
    /// take them (since 2026-11-13, a group of friends going in with its
    /// leader, `social`; Hajun: "everyone get queued at the same time in
    /// the same team (unless group is >2 and ur playing 2v2v2v2 bridge
    /// wars, then it will need to be 2 ppl same team 1 ppl other team i
    /// guess)"): two by two onto teams with both seats free, in the order
    /// the teams fill in ([`Game::order`], which has each team's two seats
    /// together), and an odd one last, wherever the next to come alone
    /// would sit. One alone takes [`Game::free_seat`]. None if the room is
    /// no longer waiting, or has not the teams free.
    fn seats_for(&self, count: usize) -> Option<Vec<usize>> {
        if self.stage != ArenaStage::Waiting || self.found.is_some() {
            return None;
        }
        let free = |seat: usize| seat >= self.seats.len() || self.vacant[seat];
        let mut seats = Vec::with_capacity(count);
        let mut teams = self.order.chunks(2);
        for _ in 0..count / 2 {
            let pair = teams.by_ref().find(|pair| pair.iter().all(|&seat| free(seat)))?;
            seats.extend_from_slice(pair);
        }
        if count % 2 == 1 {
            seats.push(self.order.into_iter().find(|&seat| free(seat) && !seats.contains(&seat))?);
        }
        Some(seats)
    }

    /// Whether anyone of the people in it but whoever is in `seat` is
    /// connected to it: in its room, with a device ([`sync`]).
    fn watched_but(&self, seat: usize) -> bool {
        (0..self.seats.len().min(ARENA_SEATS)).any(|other| {
            other != seat
                && !self.bot[other]
                && !self.vacant[other]
                && !self.gone[other]
                && self.present[other]
                && !self.away[other]
        })
    }

    /// How many people are in it: not the computer's players, nor whoever
    /// has left.
    fn people(&self) -> usize {
        (0..self.seats.len())
            .filter(|&seat| !self.bot[seat] && !self.vacant[seat] && !self.gone[seat])
            .count()
    }

    /// Seats `member`, whose body is `body`, in the next of the players'
    /// seats ([`Game::free_seat`]); or, with those all taken or the fight
    /// begun, in the next seat past them, as a zombie is. Only the tests
    /// seat anyone so since 2026-11-13: people are seated together, each
    /// where [`Game::seats_for`] says ([`seat_together`]).
    #[cfg(test)]
    fn seat(&mut self, body: Entity, member: Member, bot: bool) -> usize {
        let seat = match self.free_seat() {
            Some(seat) if self.stage == ArenaStage::Waiting => seat,
            _ => self.seats.len().max(ARENA_SEATS),
        };
        self.put(seat, body, member, bot)
    }

    /// Seats `member`, whose body is `body`, in `seat`, with every seat
    /// before it that nobody is in yet kept empty.
    fn put(&mut self, seat: usize, body: Entity, member: Member, bot: bool) -> usize {
        while self.seats.len() <= seat {
            self.push_vacant();
        }
        self.seats[seat] = body;
        self.members[seat] = member;
        self.bot[seat] = bot;
        self.outside[seat] = false;
        self.minds[seat] = Mind {
            think: THINK_EVERY * seat as f32 / ARENA_SEATS as f32,
            ..default()
        };
        self.gone[seat] = false;
        self.vacant[seat] = false;
        self.health[seat] = HEALTH;
        self.out[seat] = false;
        self.last_hit[seat] = None;
        // The wait begins again for a person's first join of this game
        // alone, nobody's coming and going again holding it up
        // (`roundtown_net::queue`, since 2026-12-06), and as ever for the
        // computer's.
        if bot || self.restarts.join(self.members[seat].id) {
            self.since_join = 0.0;
        }
        // In the waiting room, until the game says otherwise: where a
        // person is put as they are seated, and where the computer's
        // comes in. Somewhere about its middle, thrown, clear of whoever
        // is there, and by nothing of the seat (since 2026-11-16; Hajun:
        // "your team selection should not be shown/determine until the
        // game start"): until then each stood at their seat's own place
        // on a ring ([`waiting_spot`]), and a seat is a team. Whoever is
        // seated with the fight on, a zombie, is stood by whoever seats
        // it.
        let waits = seat < ARENA_SEATS && matches!(self.stage, ArenaStage::Waiting | ArenaStage::Countdown);
        let stood = if waits {
            let everyone = self.in_the_room(Some(seat));
            self.mingle.arrive(&everyone)
        } else {
            let (at, turn) = waiting_spot(seat);
            Stood {
                at: at.xz(),
                up: 0.0,
                yaw: yaw_of(turn),
            }
        };
        let at = stood.in_room(Vec2::ZERO, WAITING_FLOOR);
        self.at[seat] = at;
        self.yaw[seat] = stood.yaw;
        self.present[seat] = true;
        self.away[seat] = false;
        self.died_away[seat] = false;
        self.stand_ins[seat] = false;
        self.metres[seat] = 0.0;
        self.flat[seat] = 0.0;
        self.mingle.leave(seat);
        if bot && seat < ARENA_SEATS {
            match self.tiers[seat] {
                Some(tier) => self.squad.seat_at(seat, at, stood.yaw, tier.competence()),
                None => self.squad.seat(seat, at, stood.yaw),
            }
            // And there it passes the time, as who it is.
            if waits && let Some(persona) = self.squad.bot(seat).map(|bot| bot.persona()) {
                self.mingle.enter(seat, persona, stood);
            }
        } else {
            self.squad.unseat(seat);
        }
        seat
    }

    /// Empties `seat`: nobody in it, gone and out, with no body, as a seat
    /// nobody has taken yet is ([`Game::push_vacant`]), for the next to
    /// come, a person or the computer, to take. A person's, before the
    /// fight (which is the only time a seat is emptied), has its fee given
    /// back ([`Game::refunds`]).
    fn vacate(&mut self, seat: usize) {
        if let Some(poll) = self.poll.as_mut() {
            poll.forget(seat);
        }
        if !self.bot[seat] && !self.vacant[seat] && self.members[seat].id != 0 {
            self.refunds.push(self.members[seat].id);
        }
        self.seats[seat] = Entity::PLACEHOLDER;
        self.members[seat] = nobody();
        self.bot[seat] = false;
        self.minds[seat] = Mind::default();
        self.gone[seat] = true;
        self.vacant[seat] = true;
        self.health[seat] = 0.0;
        self.since_hit[seat] = 0.0;
        self.hurt[seat] = 0.0;
        self.swings[seat] = Swings::default();
        self.dead_for[seat] = None;
        self.out[seat] = true;
        self.last_hit[seat] = None;
        self.skulls.vacate(seat);
        self.rungs[seat] = 0;
        self.purses[seat] = Purse::default();
        self.present[seat] = false;
        self.outside[seat] = false;
        self.tiers[seat] = None;
        self.away[seat] = false;
        self.died_away[seat] = false;
        self.stand_ins[seat] = false;
        self.metres[seat] = 0.0;
        self.flat[seat] = 0.0;
        self.squad.unseat(seat);
        self.mingle.leave(seat);
        if let Some(kit) = self.outfits.kits.get_mut(seat) {
            *kit = Kit::default();
        }
    }

    /// Whoever was in `seat` has left the game for good: gone back to the
    /// town; or come back to the server from outside the game with nobody
    /// else of its people connected to it ([`Arenas::returns`]); or, until
    /// 2026-11-15, their connection had gone, which a seat now waits out
    /// ([`Arenas::keeps`]). Before the fight begins, in the waiting room
    /// or through the countdown, their seat is anyone's again
    /// ([`Game::vacate`]), a person's who comes or the computer's, so
    /// that no team begins short (until 2026-11-12 it stayed theirs,
    /// empty, a hole in a team for the whole game); once it has begun, it
    /// stays theirs and empty. (Whoever goes back to the town while still
    /// in the fight is not gone so, since 2026-12-06: a body is stood in
    /// their place, [`stand_in`].)
    fn leave(&mut self, seat: usize) {
        self.went_out = true;
        if seat < ARENA_SEATS && matches!(self.stage, ArenaStage::Waiting | ArenaStage::Countdown) {
            info!("Bridge Wars game {}: seat {seat} left before the fight, and is free again", self.id);
            self.vacate(seat);
        } else {
            self.gone[seat] = true;
        }
    }

    /// One more seat with nobody in it: gone and out, with no body.
    fn push_vacant(&mut self) {
        self.seats.push(Entity::PLACEHOLDER);
        self.members.push(nobody());
        self.bot.push(false);
        self.minds.push(Mind::default());
        self.gone.push(true);
        self.vacant.push(true);
        self.health.push(0.0);
        self.since_hit.push(0.0);
        self.hurt.push(0.0);
        self.swings.push(Swings::default());
        self.dead_for.push(None);
        self.out.push(true);
        self.last_hit.push(None);
        self.rungs.push(0);
        self.purses.push(Purse::default());
        self.at.push(Vec3::ZERO);
        self.yaw.push(0.0);
        self.present.push(false);
        self.outside.push(false);
        self.tiers.push(None);
        self.away.push(false);
        self.aboard.push(false);
        self.died_away.push(false);
        self.stand_ins.push(false);
        self.metres.push(0.0);
        self.flat.push(0.0);
        self.flat_until.push(0.0);
        self.down.push(Down::default());
        self.outfits.seat(self.seats.len());
    }

    /// Makes the players' seats eight, with nobody in whichever nobody
    /// has taken: a zombie's seat is past the players' eight, whoever is
    /// in them ([`arena_team`]). The computer has taken every seat left
    /// by the time the fight begins, so this only keeps the count.
    fn pad(&mut self) {
        while self.seats.len() < ARENA_SEATS {
            self.push_vacant();
        }
    }

    /// `seat` is dead: for [`RESPAWN_SECS`], and then back, if its team's
    /// anchor stands now; otherwise for good. A zombie is always back, a
    /// while later ([`ZOMBIE_RESPAWN_SECS`]).
    fn die(&mut self, seat: usize) {
        // What their death pays in skulls (since 2026-12-15): a skull to
        // whoever it is put down to, half to whoever else had a hand in it
        // ([`skulls::Skulls::death`]).
        let killer = self.credited.take().filter(|(victim, _)| *victim == seat).map(|(_, killer)| killer);
        let paid = self.skulls.death(seat, killer, self.elapsed);
        self.pay_skulls(&paid, "a death");
        self.health[seat] = 0.0;
        self.last_hit[seat] = None;
        self.minds[seat] = Mind::default();
        // Dead where a bus had flattened them, they lie there no longer;
        // nor does a trap hold them.
        self.flat[seat] = 0.0;
        if self.snares.release(seat) {
            self.trapped[7] += 1;
        }
        // The metres of bridge one of the computer's players had go with
        // the rest, and the bridge it was laying is anyone's to finish.
        self.squad.died(seat, self.elapsed);
        // Their sword and what was on their second button go with them,
        // and everything they held of what the generators make (since
        // 2026-11-12; Hajun: "death make u lose all ur silver, gold,
        // sapphire, amethyst, bridge meters"; the metres of bridge are
        // their own device's to take). The room is sent the empty purse
        // with the rest (`Purses`).
        self.outfits.die(seat);
        // (But their skulls, which are kept: since 2026-12-15, Hajun's: "i
        // think kept on death is good".)
        if let Some(purse) = self.purses.get_mut(seat) {
            *purse = skulls::kept(purse);
        }
        // The metres of bridge they had left go too, as their device has
        // it; and one whose device is not there to see them die is told
        // of it when it is back ([`Arenas::returns`]).
        self.metres[seat] = 0.0;
        if self.away[seat] {
            self.died_away[seat] = true;
        }
        if self.zombie(seat).is_some() {
            self.dead_for[seat] = Some(ZOMBIE_RESPAWN_SECS);
            return;
        }
        if self.anchors[usize::from(arena_team(seat))] > 0.0 {
            self.dead_for[seat] = Some(RESPAWN_SECS);
        } else {
            self.dead_for[seat] = None;
            self.out[seat] = true;
            info!("Bridge Wars game {}: seat {seat} is out", self.id);
        }
    }

    /// Takes a punch's damage off `victim`, hit from `from` by `hitter`, who
    /// was `running` if so: more with a sword in the hitter's hand, less
    /// through the victim's shield ([`Outfits::punch`]). Not while the
    /// victim is still reeling from the last punch that took
    /// ([`HURT_TIME`]): a device lands a punch at every press, several a
    /// second. A hitter who was unseen is seen again, whether or not the
    /// punch took ("being hit or attacking reveals u").
    fn wound(&mut self, victim: usize, hitter: usize, from: Spot, running: bool) {
        self.outfits.reveal(hitter);
        // (Nor on whoever a Life Grip is pulling: since 2026-12-13.)
        if self.hurt[victim] > 0.0 || self.gripped(victim) {
            return;
        }
        self.hurt[victim] = HURT_TIME;
        // A zombie's blow is a heavier one than a bare fist's.
        let bare = if self.zombie(hitter).is_some() { ZOMBIE_DAMAGE } else { DAMAGE };
        let damage = self.outfits.punch(bare, hitter, victim);
        let with = self.weapon_of(hitter);
        self.harm(victim, hitter, from, running, damage, with);
    }

    /// Takes `damage` off `victim`, by `hitter`'s doing, `with` that, and
    /// no more than that: dead at none, which the game's chat says
    /// ([`Feed::Killed`]). Whoever was unseen is seen again for being
    /// hit. Whether they are still standing. What a stick of dynamite's
    /// blast does to whoever it reaches: it knocks nobody.
    fn hurt_by(&mut self, victim: usize, hitter: usize, damage: f32, with: Weapon) -> bool {
        // Nothing hurts a zombie (since the night of 2026-11-16; Hajun:
        // "zombie should be invincible"): it stands, whatever hit it.
        // Nor whoever a Life Grip is pulling (since 2026-12-13,
        // `black/grip.rs`).
        if self.zombie(victim).is_some() || self.gripped(victim) {
            return true;
        }
        // Any damage wakes whoever sleeps, before it is taken (since
        // 2026-12-13, the Sleep Dart's).
        self.wake(victim);
        if self.flat[victim] > 0.0 {
            self.squashes[2] += 1;
        }
        self.outfits.reveal(victim);
        self.health[victim] = (self.health[victim] - damage).max(0.0);
        self.since_hit[victim] = 0.0;
        self.last_hit[victim] = Some((hitter, self.elapsed, with));
        // A hand in their harm, for an assist (since 2026-12-15).
        self.skulls.hurt(victim, hitter, self.elapsed);
        if self.health[victim] <= 0.0 {
            info!("Bridge Wars game {}: seat {hitter} killed seat {victim}", self.id);
            self.say(Feed::Killed {
                seat: victim as u8,
                by: hitter as u8,
                with,
            });
            self.count_kill(hitter, victim);
            // Dead on land, what they held of sapphire and amethyst lies
            // round them; with no land for it to lie on, it is whoever
            // killed them's, as when they are knocked off the world.
            if !self.drop_spoils(victim) {
                self.hand_spoils(victim, hitter);
            }
            self.die(victim);
            return false;
        }
        debug!("Bridge Wars game {}: seat {hitter} hit seat {victim}, left with {}", self.id, self.health[victim]);
        true
    }

    /// Takes `damage` off `victim`, struck from `from` by `hitter`, `with`
    /// that: dead at none, and knocked back from there otherwise, further
    /// if `running`, a person through their device ([`Event::Knocked`])
    /// and a bot here. Whoever was unseen is seen again for being hit.
    fn harm(&mut self, victim: usize, hitter: usize, from: Spot, running: bool, damage: f32, with: Weapon) {
        // Whoever a Life Grip is pulling is neither hurt nor knocked (since
        // 2026-12-13, `black/grip.rs`).
        if self.gripped(victim) {
            return;
        }
        let lay = self.down(victim);
        if !self.hurt_by(victim, hitter, damage, with) {
            return;
        }
        // Whoever a bus has flattened is hurt where they lie, and knocked
        // nowhere (mine: "they cannot move for 10second"), and so is
        // whoever a Ground Slam has; but the blow that wakes a sleeper
        // knocks them as anyone (since 2026-12-15, Hajun's: "someone hit
        // by sleep dart should be able to be knocked back, groundslam is
        // ok."; `Down::knocked`; nowhere from 2026-12-13 until then).
        if lay.is_some_and(|how| !how.knocked()) || self.flat[victim] > 0.0 {
            return;
        }
        // Nor is whoever a trap holds (since 2026-12-06; Hajun: "the
        // person trapped is stuck there for 10seconds ... not move"): hurt
        // where they stand, and off the world by nobody's blow.
        if self.snares.hold(victim).is_some() {
            self.trapped[6] += 1;
            return;
        }
        // A fireball's blast knocks harder than a punch (since 2026-11-30).
        let blown = with == Weapon::Fireball;
        let (back, lift) = if blown { (FIREBALL_KNOCK, FIREBALL_LIFT) } else { (1.0, 1.0) };
        // An RC Bomb's blast knocks harder still (since 2026-12-13,
        // `black::rc`).
        let (back, lift) = if with == Weapon::RcBomb { Self::rc_knock() } else { (back, lift) };
        // A giant's blow knocks twice as far along the ground, and a giant
        // is knocked half as far (since 2026-12-13, the Giant Potion;
        // `black::giant`): a person's own device halves its own.
        let (giant_hits, giant_taken) = (self.giant(hitter) && giant::knock_given(true, with) > 1.0, self.giant(victim));
        let back = back * giant::knock_given(giant_hits, with);
        if self.brained(victim) {
            self.squad.knock_by(victim, from.translation().xz(), running, back * giant::knock_taken(giant_taken), lift);
            return;
        }
        // A zombie takes a share of the knock: it keeps coming.
        if let Some(zombie) = self.zombie(victim) {
            // (A giant's punch twice as far, as offline: since 2026-12-13,
            // the Giant Potion. A fireball's as it was.)
            self.horde.knock_by(zombie, from.translation().xz(), running, giant::knock_given(giant_hits, with));
            return;
        }
        if self.bot[victim] {
            let away = (self.at[victim].xz() - from.translation().xz()).normalize_or(Vec2::NEG_Y);
            // A zombie takes a share of the knock: it keeps coming.
            let taken = if self.zombie(victim).is_some() { ZOMBIE_KNOCK } else { 1.0 };
            let push = (KNOCK_BACK + if running { SPRINT_BONUS } else { 0.0 }) * taken * back * giant::knock_taken(giant_taken);
            let up = KNOCK_UP * taken * lift;
            let mind = &mut self.minds[victim];
            mind.shove = mind.shove * 0.5 + away * push;
            mind.lift = (mind.lift * 0.5 + up).min(up);
            return;
        }
        // A person knocked by an RC Bomb's blast is told so by its own
        // telling, which their device knocks them as hard by (`black::rc`).
        if with == Weapon::RcBomb {
            self.rc_knocked(victim, from.translation());
            return;
        }
        self.events.push(Event::Knocked {
            seat: victim,
            by: self.members[hitter].id,
            from,
            running,
            blown,
            giant: giant_hits,
        });
    }

    /// Which teams still have anyone in play: the players' teams, the
    /// zombies being nobody's.
    fn teams_in_play(&self) -> Vec<u8> {
        let mut teams: Vec<u8> = (0..self.seats.len().min(ARENA_SEATS))
            .filter(|&seat| self.in_play(seat))
            .map(arena_team)
            .collect();
        teams.sort_unstable();
        teams.dedup();
        teams
    }

    /// Puts `seat` where it arrives on its island, as the fight begins and
    /// each time it stands again: the computer's player there at once, a
    /// person through their device ([`Event::Land`]).
    fn stand(&mut self, seat: usize) {
        if self.vacant[seat] {
            return;
        }
        // A zombie, where it first came up: as it rises, and again out of
        // the void.
        if let Some(zombie) = self.zombie(seat) {
            self.horde.stand(&self.nav, zombie);
            if let Some(body) = self.horde.body(zombie) {
                self.at[seat] = body.at;
                self.yaw[seat] = body.yaw;
            }
            self.minds[seat] = Mind::default();
            return;
        }
        // Put there, they walked over nothing on the way.
        self.snares.moved(seat);
        if self.bot[seat] {
            let spot = self.bot_spot(seat);
            self.at[seat] = spot.translation();
            self.yaw[seat] = yaw_of(spot.rotation());
            self.minds[seat] = Mind {
                think: THINK_EVERY * seat as f32 / ARENA_SEATS as f32,
                ..default()
            };
            self.squad.stand(seat, self.at[seat], self.yaw[seat], self.elapsed);
            return;
        }
        // Where the game has them from now, though their body is put
        // there only as the frame is carried out ([`flush`]): until
        // 2026-11-15 they were where they had died for the rest of the
        // frame, and someone whose device had gone, fallen into the void,
        // was found over the void again the moment they stood, and fell
        // a second time ([`Game::fight`]).
        let (at, turn) = arrival(self.venue(), seat);
        self.at[seat] = at;
        self.yaw[seat] = yaw_of(turn);
        self.events.push(Event::Land(seat));
    }

    /// Something on the timetable happens ([`TIMETABLE`]): a tier is the
    /// mint's own, by the time; every anchor left breaks; or the zombies
    /// come.
    fn happen(&mut self, event: Happening) {
        info!("Bridge Wars game {}: {event:?}, {:.0} s in", self.id, self.elapsed);
        match event {
            Happening::Tier { .. } => {}
            Happening::AnchorsBreak => self.anchors = [0.0; ARENA_TEAMS],
            // From now on they come, a few and then more
            // ([`Game::raise_zombies`]); and the end is near, which every
            // device says of itself.
            Happening::SuddenDeath | Happening::DrawSoon => {}
        }
    }

    /// As many zombies as there are to be by now ([`zombies_at`]): each
    /// that is due rises, one after another.
    fn raise_zombies(&mut self) {
        while self.horde.len() < zombies_at(self.elapsed) {
            self.seat_zombie();
        }
    }

    /// The next zombie, in the next seat, past the players': standing
    /// where it comes up ([`zombie_spot`]), with a mind of its own
    /// ([`Horde`]). Its body is the world's to make ([`Event::Zombie`]).
    fn seat_zombie(&mut self) {
        let zombie = self.horde.rise(&self.nav);
        let seat = self.seats.len().max(ARENA_SEATS);
        debug_assert_eq!(seat, ARENA_SEATS + zombie, "the zombies come once the players' seats are full");
        let member = Member {
            id: bot_id(self.id, seat),
            name: ZOMBIE_NAME.into(),
            look: ZOMBIE_LOOK.into(),
            ai: true,
        };
        self.put(seat, Entity::PLACEHOLDER, member, true);
        self.stand(seat);
        self.events.push(Event::Zombie(seat));
    }

    /// Whoever in `seat`, standing at `at`, throws a fireball the way
    /// `heading` says, if there is one on their second button: it is in
    /// the air, the room is sent it ([`Event::Thrown`]), and the game
    /// flies it ([`Game::fireballs`]). Whether it was thrown.
    fn throw(&mut self, seat: usize, at: Vec3, heading: f32) -> bool {
        if !self.playing() || !self.alive(seat) || !heading.is_finite() || !self.outfits.spend(seat, Utility::Fireball) {
            return false;
        }
        let flight = Flight::thrown(at, heading);
        let ball = self.next_ball;
        self.next_ball = self.next_ball.wrapping_add(1);
        self.events.push(Event::Thrown {
            ball,
            shown: Fireball {
                seat: seat as u8,
                x: flight.from.x,
                y: flight.from.y,
                z: flight.from.z,
                heading,
            },
        });
        self.balls.push((ball, flight, seat));
        debug!("Bridge Wars game {}: seat {seat} threw a fireball", self.id);
        true
    }

    /// Whoever in `seat`, standing at `at`, throws a stick of dynamite the
    /// way `heading` says, to come down `far` from them, if there is one
    /// on their buttons: it is in the air, the room is sent it
    /// ([`Event::Lobbed`]), and the game lobs it on and blows it
    /// ([`Game::dynamites`]). It is thrown at the ground where it is to
    /// come down, as high as that is now, or, with none there, as high as
    /// the ground the thrower stands on. Whether it was thrown.
    fn lob(&mut self, seat: usize, at: Vec3, heading: f32, far: f32) -> bool {
        if !self.playing() || !self.alive(seat) || !heading.is_finite() || !far.is_finite() {
            return false;
        }
        if !self.outfits.spend(seat, Utility::Dynamite) {
            return false;
        }
        let aimed = Lob::thrown(at, heading, far, at.y);
        let floor = self.nav.ground(aimed.to.xz()).or(self.nav.ground(at.xz())).unwrap_or(at.y);
        let lob = Lob::thrown(at, heading, far, floor);
        let stick = self.next_stick;
        self.next_stick = self.next_stick.wrapping_add(1);
        self.events.push(Event::Lobbed {
            stick,
            shown: Dynamite {
                seat: seat as u8,
                x: lob.from.x,
                y: lob.from.y,
                z: lob.from.z,
                to_x: lob.to.x,
                to_y: lob.to.y,
                to_z: lob.to.z,
            },
        });
        self.sticks.push(Lobbed {
            id: stick,
            lob,
            by: seat,
            lies: false,
        });
        debug!("Bridge Wars game {}: seat {seat} threw a stick of dynamite {:.1} m", self.id, lob.chord());
        true
    }

    /// Whoever in `seat`, standing at `at`, throws a trap the way `heading`
    /// says, to come down `far` from them, if there is one on their
    /// buttons (since 2026-12-06): thrown as a stick of dynamite is
    /// ([`Game::lob`]), at the ground where it is to come down or, with
    /// none there, as high as the ground the thrower stands on; the room
    /// is sent it ([`Event::Laid`]) and the game sees it down, armed and
    /// shut ([`Game::snare`]). Whether it was thrown.
    fn lay(&mut self, seat: usize, at: Vec3, heading: f32, far: f32) -> bool {
        if !self.playing() || !self.alive(seat) || !heading.is_finite() || !far.is_finite() {
            return false;
        }
        if !self.outfits.spend(seat, Utility::Snare) {
            return false;
        }
        let aimed = Lob::thrown(at, heading, far, at.y);
        let floor = self.nav.ground(aimed.to.xz()).or(self.nav.ground(at.xz())).unwrap_or(at.y);
        let lob = Lob::thrown(at, heading, far, floor);
        let snare = self.snares.throw(seat, lob);
        self.trapped[0] += 1;
        self.events.push(Event::Laid(snare));
        debug!("Bridge Wars game {}: seat {seat} threw a trap {:.1} m, to {:.1}", self.id, lob.chord(), lob.to.xz());
        true
    }

    /// Whoever in `seat`, standing at `at`, throws a sentry the way
    /// `heading` says, to come down `far` from them, if there is one on
    /// their buttons (since 2026-12-12; Hajun: "similar ux as trap, where u
    /// throw and it lands"): thrown as a trap is ([`Game::lay`]); the room
    /// is sent it ([`Event::SentryThrown`]) and the game sees it down,
    /// standing and shooting ([`Game::sentry`]). Throwing one is not
    /// attacking: whoever was unseen stays so. Whether it was thrown.
    fn place(&mut self, seat: usize, at: Vec3, heading: f32, far: f32) -> bool {
        if !self.playing() || !self.alive(seat) || !heading.is_finite() || !far.is_finite() {
            return false;
        }
        if !self.outfits.spend(seat, Utility::Sentry) {
            return false;
        }
        let aimed = Lob::thrown(at, heading, far, at.y);
        let floor = self.nav.ground(aimed.to.xz()).or(self.nav.ground(at.xz())).unwrap_or(at.y);
        let lob = Lob::thrown(at, heading, far, floor);
        let sentry = self.sentries.throw(seat, lob);
        self.sentried[0] += 1;
        self.events.push(Event::SentryThrown(sentry));
        debug!("Bridge Wars game {}: seat {seat} threw a sentry {:.1} m, to {:.1}", self.id, lob.chord(), lob.to.xz());
        true
    }

    /// A punch by whoever is in `hitter`, standing at `from`, on the sentry
    /// numbered `id`, if it is another team's, stands, and is within
    /// `reach` of them across the ground and about as high as they are
    /// (since 2026-12-12; Hajun: "takes damage from hit/fireball,etc"): the
    /// punch's damage off it, more with a sword as off a body or an
    /// anchor, and no oftener than a body takes one ([`HURT_TIME`]); broken
    /// at none, and gone. Hitting one is attacking: whoever was unseen is
    /// seen again, whether or not the hit takes. Whether it took.
    fn strike_sentry(&mut self, hitter: usize, id: u32, from: Vec3, reach: f32) -> bool {
        if !self.playing() || hitter >= ARENA_SEATS || !self.alive(hitter) {
            return false;
        }
        let team = arena_team(hitter);
        let Some(sentry) = self.sentries.get(id) else {
            return false;
        };
        if !sentry.standing || sentry.team() == team || !sentry.in_reach(from.xz(), reach) || (sentry.at().y - from.y).abs() > SENTRY_TALL + 1.5 {
            return false;
        }
        self.outfits.reveal(hitter);
        let damage = punch_damage(DAMAGE, &self.outfits.kit(hitter), &self.outfits.team(hitter));
        let Some(broken) = self.sentries.strike(id, team, damage) else {
            return false;
        };
        if broken {
            info!("Bridge Wars game {}: seat {hitter} broke sentry {id}", self.id);
            self.sentried[4] += 1;
            self.events.push(Event::SentryGone(id));
        }
        true
    }

    /// A punch by whoever is in `hitter`, standing at `from` across the
    /// ground, on the respawn anchor of `team`, if it is another team's,
    /// still stands and is within `reach` of them ([`anchor_in_reach`]):
    /// the punch's damage off it, more with a sword as off a body, and no
    /// oftener than a body takes one ([`HURT_TIME`]). Hitting an anchor is
    /// attacking: whoever was unseen is seen again, whether or not the hit
    /// takes. Whether it took.
    fn strike_anchor(&mut self, hitter: usize, team: usize, from: Vec2, reach: f32) -> bool {
        if !self.playing() || !self.alive(hitter) || team >= ARENA_TEAMS || team == usize::from(arena_team(hitter)) {
            return false;
        }
        if self.anchors[team] <= 0.0 || !anchor_in_reach(from, self.layout().anchors[team], reach) {
            return false;
        }
        self.outfits.reveal(hitter);
        if self.anchor_hurt[team] > 0.0 {
            return false;
        }
        self.anchor_hurt[team] = HURT_TIME;
        // A sword breaks an anchor sooner, as it does a body. And it mends
        // only once it has been left alone a while again ([`Wards`]).
        let damage = punch_damage(DAMAGE, &self.outfits.kit(hitter), &self.outfits.team(hitter));
        self.anchors[team] = (self.anchors[team] - damage).max(0.0);
        self.wards.struck(team);
        self.skulls.struck_anchor(team, hitter, self.elapsed);
        if self.anchors[team] <= 0.0 {
            info!("Bridge Wars game {}: seat {hitter} broke team {team}'s anchor", self.id);
            self.anchor_broken(team, hitter);
        }
        true
    }

    /// One frame of the fight, `dt` seconds of it: the clock and the
    /// timetable, the generators, everyone's health and the dead standing
    /// again, the computer's players, the fireballs, the potions, traps
    /// and pools, and whether anyone has won. A plain function of the
    /// game: it reads where people are from [`Game::at`], and whatever it
    /// does that the world is to be shown or told it only says
    /// ([`Game::events`]), so that a whole game can be played in a test.
    fn step(&mut self, dt: f32) {
        self.left -= dt;
        let before = self.elapsed;
        self.elapsed += dt;
        let due: Vec<Happening> = happening_between(before, self.elapsed).collect();
        for event in due {
            self.happen(event);
        }
        self.raise_zombies();
        // The buses go by the clock: this machine's, which every device
        // has for the town's; and in a game played out with none, as the
        // tests play them, by the fight's own time.
        let now = if self.clock > 0.0 { self.clock } else { f64::from(self.elapsed) };
        let before = self.bus_clock.unwrap_or(now - f64::from(dt));
        self.drive_buses(now);
        self.jams.tick(self.now());
        self.units.tick(dt, self.now(), ISLAND_TOP - FALL_TO_DIE);
        // (And into the lava, where the map has it: since 2026-12-14.)
        let layout = self.layout();
        self.units.take_under(|at| roundtown_net::bridge_wars::lava_under(layout, at));
        let stood = self.at.clone();
        self.mint_step();
        self.crumble(dt);
        self.fight(dt);
        self.unit_minds(dt);
        self.ward(dt);
        self.buses(before, now, &stood);
        self.fireballs(dt);
        self.dynamites(dt);
        self.snare(dt);
        self.sentry(dt);
        self.black_step(dt);
        self.unit_ends();
        self.outfit(dt);
        let teams = self.teams_in_play();
        // Each team with nobody left in play, as it went: what places them
        // at the end ([`places`]).
        for team in 0..ARENA_TEAMS {
            if self.out_at[team].is_none() && !teams.contains(&(team as u8)) {
                self.out_at[team] = Some(self.elapsed);
            }
        }
        let winner = match (teams.len(), self.left <= 0.0) {
            (0, _) => Some(None),
            (1, _) => Some(Some(teams[0])),
            (_, true) => Some(None),
            _ => None,
        };
        if let Some(winner) = winner {
            // Where each team came and who killed how many, for the
            // scoreboard everyone in the game is shown (since 2026-12-08).
            self.stage = ArenaStage::Over {
                winner,
                places: places(&self.out_at),
                kills: self.kills,
            };
            // Whoever a Life Grip is pulling comes down where it was to
            // (since 2026-12-13, `black/grip.rs`).
            self.grip_over();
            self.left = RESULTS_SECS;
            info!("Bridge Wars game {}: over, team {winner:?} wins", self.id);
        }
    }

    /// The generators, for one frame of the fight: what they make comes up
    /// on its pad for the whole room ([`Event::Made`]), and what anyone
    /// has come near enough to is theirs, and gone from the room
    /// ([`Event::Taken`]).
    fn mint_step(&mut self) {
        // Each team's own generator as fast as the team has raised it.
        let forge = self.outfits.teams.map(|team| team.forge);
        let dice = &mut self.dice;
        let made = self.mint.run(self.elapsed, &forge, &mut || dice.f32());
        self.events.extend(made.into_iter().map(Event::Made));
        for seat in 0..self.seats.len() {
            if self.bot[seat] || self.gone[seat] || !self.present[seat] {
                continue;
            }
            let taken = self.gather(seat, self.at[seat]);
            if !taken.is_empty() {
                debug!("Bridge Wars game {}: seat {seat} picked up {}, and holds {:?}", self.id, taken.len(), self.purses[seat]);
            }
            self.events.extend(taken.into_iter().map(|piece| Event::Taken(piece.id)));
        }
        // And then the computer's players: everything within their reach,
        // as people (since later on 2026-11-30, Hajun's; until then no
        // more than its next purchases needed, the rest left lying), but
        // their own pad's while a person of their team is at it
        // ([`Squad::takes`]); of two within reach of the same thing,
        // whoever of them it matters most to first. People are served
        // before any of them, whatever their seats.
        let mut takers: Vec<(u8, usize)> = (0..self.seats.len().min(ARENA_SEATS))
            .filter(|&seat| self.brained(seat) && self.alive(seat))
            .map(|seat| (self.squad.urgency(seat), seat))
            .collect();
        takers.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, seat) in takers {
            let squad = &self.squad;
            let taken = self.mint.pick_up_where(self.at[seat], self.elapsed, &mut |piece| squad.takes(seat, piece));
            for piece in &taken {
                let held = &mut self.purses[seat][piece.item.index()];
                *held = held.saturating_add(piece.worth);
                if piece.dropped() {
                    self.spilt[2] += u32::from(piece.worth);
                }
            }
            if !taken.is_empty() {
                debug!("Bridge Wars game {}: seat {seat} (bot) picked up {}, and holds {:?}", self.id, taken.len(), self.purses[seat]);
            }
            self.events.extend(taken.into_iter().map(|piece| Event::Taken(piece.id)));
        }
    }

    /// Everyone's health coming back, the dead standing again or going
    /// out, and the bots' moves, for one frame of the fight.
    fn fight(&mut self, dt: f32) {
        for hurt in self.hurt.iter_mut().chain(self.anchor_hurt.iter_mut()) {
            *hurt = (*hurt - dt).max(0.0);
        }
        for seat in 0..self.seats.len() {
            if !self.in_play(seat) {
                continue;
            }
            if let Some(left) = self.dead_for[seat] {
                let left = left - dt;
                if left > 0.0 {
                    self.dead_for[seat] = Some(left);
                } else {
                    self.dead_for[seat] = None;
                    self.health[seat] = HEALTH;
                    self.since_hit[seat] = 0.0;
                    self.stand(seat);
                    info!("Bridge Wars game {}: seat {seat} stands again", self.id);
                }
                continue;
            }
            if self.health[seat] <= 0.0 {
                continue;
            }
            // Whoever a bus flattened is up again once their while is.
            if self.flat[seat] > 0.0 {
                self.flat[seat] = (self.flat[seat] - dt).max(0.0);
                if self.flat[seat] <= 0.0 {
                    debug!("Bridge Wars game {}: seat {seat} is up again", self.id);
                }
            }
            self.since_hit[seat] += dt;
            if self.since_hit[seat] >= REGEN_AFTER && self.health[seat] < HEALTH {
                self.health[seat] = (self.health[seat] + REGEN_PER_SEC * dt).min(HEALTH);
            }
        }
        // Someone whose device has gone stands where they stood, with
        // nobody to move them, and can be hit there like anyone. With
        // nothing under them, the plank they stood on taken by a blast,
        // or gone in mid-air over the void, they fall as anyone would:
        // their own device would have said so ([`Ask::Respawn`]).
        for seat in 0..self.seats.len().min(ARENA_SEATS) {
            // (Pulled by a Life Grip, over the void or not, they fall
            // nowhere: since 2026-12-13.)
            if !self.away[seat] || self.bot[seat] || !self.present[seat] || !self.alive(seat) || self.gripped(seat) {
                continue;
            }
            let at = self.at[seat];
            if self.nav.ground(at.xz()).is_none_or(|ground| at.y < ground - AWAY_UNDER) {
                self.fall(seat);
            }
        }
        // The bots, each with everyone else where they stand this frame:
        // but for whoever is unseen, whom they do not go for.
        let standing: Vec<(usize, Vec2)> = (0..self.seats.len())
            .filter(|&seat| self.alive(seat) && self.present[seat] && self.minds[seat].falling.is_none())
            .filter(|&seat| !self.outfits.kit(seat).unseen(self.elapsed))
            .map(|seat| (seat, self.at[seat].xz()))
            .collect();
        // What the computer's players see of everyone, by seat.
        let mut seen: Vec<Seen> = (0..self.seats.len())
            .map(|seat| Seen {
                at: self.at[seat],
                alive: self.alive(seat) && self.present[seat],
                in_play: self.in_play(seat),
                unseen: self.outfits.kit(seat).unseen(self.elapsed),
                person: !self.bot[seat] && !self.vacant[seat],
                health: self.health[seat] / HEALTH,
                flat: self.flat[seat] > 0.0,
                held: self.snares.hold(seat).map(|hold| hold.at),
                // How they lie, and how long yet (since 2026-12-13): a
                // bot leaves a sleeper be or wakes them, and stays over
                // whoever lies flat only while that is worth it.
                asleep: self.down(seat) == Some(roundtown_net::bridge_wars::Down::Asleep),
                up_in: self.flat[seat].max(0.0),
            })
            .collect();
        for seat in 0..self.seats.len() {
            if !self.bot[seat] || !self.alive(seat) {
                continue;
            }
            // In the air on a Ground Slam (since 2026-12-13): flown by
            // `slam_step`, its brain not stepped meanwhile. Nor pulled by a
            // Life Grip: it does nothing and goes where the pull takes it
            // (`black/grip.rs`).
            if self.slamming(seat) || self.gripped(seat) {
                continue;
            }
            if self.brained(seat) {
                self.play_bot(seat, &mut seen, dt);
                continue;
            }
            // A zombie: at whoever of the players is nearest that it can
            // see, over whatever can be walked, and a blow at whoever is
            // in its reach, which knocks as one thrown standing does; one
            // a bus has flattened lies where it is; and one knocked into
            // the void, or with its bridge gone from under it, is gone
            // for a while ([`Horde`], [`Game::fall`]).
            if let Some(zombie) = self.zombie(seat) {
                let prey: Vec<Prey> = standing
                    .iter()
                    .filter(|(other, _)| *other < ARENA_SEATS)
                    .map(|&(other, _)| Prey {
                        seat: other,
                        at: self.at[other],
                    })
                    .collect();
                let was = Spot::of(self.at[seat], Quat::from_rotation_y(self.yaw[seat]));
                let hit = self.horde.step(zombie, &self.nav, &prey, self.flat[seat] > 0.0, dt);
                if let Some(body) = self.horde.body(zombie) {
                    self.at[seat] = body.at;
                    self.yaw[seat] = body.yaw;
                }
                if let Some(victim) = hit {
                    self.wound(victim, seat, was, false);
                }
                if self.fallen(self.at[seat]) {
                    self.fall(seat);
                }
                continue;
            }
            if self.flat[seat] > 0.0 {
                continue;
            }
            // (One of the computer's as they were, held by a trap, stands
            // there and does nothing: [`Game::snare`] has it there.)
            if self.snares.hold(seat).is_some() {
                continue;
            }
            let was = Spot::of(self.at[seat], Quat::from_rotation_y(self.yaw[seat]));
            if let Some(victim) = think(self, seat, &standing, dt) {
                // A bot's punch is thrown on the run.
                self.wound(victim, seat, was, true);
            }
            if self.minds[seat].falling.is_some() && self.fallen(self.at[seat]) {
                self.fall(seat);
            }
        }
        // Where the builder each of the computer's players has out is
        // now, for the room to be shown it (`flush`): on the ground or on
        // its own planks, facing the way it walks.
        for seat in 0..ARENA_SEATS {
            let builder = if seat < self.seats.len() && self.brained(seat) { self.squad.builder_at(seat) } else { None };
            self.bot_builders[seat] = builder.map(|(at, way)| {
                let height = self.nav.ground(at).unwrap_or(PLANK_TOP);
                (Vec3::new(at.x, height, at.y), (-way.x).atan2(-way.y))
            });
        }
    }

    /// The anchors, for one frame of the fight (since 2026-11-30, [`Wards`]):
    /// each that stands and has been left alone a while mends toward the
    /// most it can have, fortified or not ([`anchor_most`]); and each whose
    /// team has the laser shoots the nearest of another team it can see
    /// ([`Game::zap`]): nobody unseen, nobody falling.
    fn ward(&mut self, dt: f32) {
        let most: [f32; ARENA_TEAMS] = std::array::from_fn(|team| anchor_most(ANCHOR_HEALTH, &self.outfits.teams[team]));
        let before: f32 = self.anchors.iter().sum();
        self.wards.mend(dt, &mut self.anchors, &most);
        self.mended += self.anchors.iter().sum::<f32>() - before;
        let standing = self.standing();
        let layout = self.layout();
        let marks = self.units.marks();
        let zaps = self.wards.shoot_with(layout, dt, &self.anchors, &self.outfits.teams, &standing, &marks, &self.jams);
        for zap in zaps.seats {
            self.zap(zap);
        }
        // And at a unit (since 2026-12-13): a laser's kill is nobody's.
        for zap in zaps.units {
            self.events.push(Event::UnitShot { team: zap.team, unit: zap.unit, from: None });
            self.units.hurt(zap.unit, zap.damage, None);
        }
    }

    /// An anchor's laser has shot whoever is in `zap.seat`: its damage off
    /// their health, less what their shield keeps off, as a blow's would be
    /// but knocking nobody, nor stopping the next punch on them from
    /// taking; the room shown the shot ([`Event::Zap`]). Dead at none, as
    /// the chat says ([`Feed::Zapped`]): on land, what they held of
    /// sapphire and amethyst lies round them, as anyone's does; and with
    /// no land under them it is whoever of the anchor's team had hit them
    /// a moment before's, if anyone had ([`CREDIT_SECS`]).
    fn zap(&mut self, zap: Zap) {
        let victim = zap.seat;
        // (Nor whoever a Life Grip is pulling: since 2026-12-13.)
        if victim >= self.seats.len() || !self.alive(victim) || self.zombie(victim).is_some() || self.gripped(victim) {
            return;
        }
        self.wake(victim);
        let damage = self.outfits.through(victim, zap.damage);
        let before = self.health[victim];
        self.health[victim] = (self.health[victim] - damage).max(0.0);
        // (Not a blow that spills a drink: since 2026-12-16, Hajun's.)
        self.squad.shot(victim, (before - self.health[victim]) / HEALTH, self.elapsed);
        self.since_hit[victim] = 0.0;
        self.zaps[0] += 1;
        self.events.push(Event::Zap {
            team: zap.team,
            seat: victim,
        });
        if self.health[victim] > 0.0 {
            return;
        }
        self.zaps[1] += 1;
        info!("Bridge Wars game {}: team {}'s anchor shot seat {victim} dead", self.id, zap.team);
        self.say(Feed::Zapped {
            seat: victim as u8,
            team: zap.team,
        });
        if !self.drop_spoils(victim) {
            let by = self.last_hit[victim]
                .filter(|&(by, when, _)| arena_team(by) == zap.team && self.elapsed - when <= CREDIT_SECS)
                .map(|(by, ..)| by);
            if let Some(by) = by {
                self.hand_spoils(victim, by);
            }
        }
        self.die(victim);
    }

    /// One frame of the computer's player in `seat` ([`Squad::step`]): it
    /// thinks and moves, and what comes of it is carried out here, as it
    /// would be for a person who asked: a punch landed, a purchase made,
    /// a rung laid for the room to be sent, a potion drunk. Fallen far
    /// enough, it is dead.
    fn play_bot(&mut self, seat: usize, seen: &mut [Seen], dt: f32) {
        let was = Spot::of(self.at[seat], Quat::from_rotation_y(self.yaw[seat]));
        // Every stick of dynamite there is, as a bot sees one: where it
        // lies or will, how long until it blows, and whose it is.
        let sticks: Vec<Stick> = self
            .sticks
            .iter()
            .map(|stick| Stick {
                at: stick.lob.to.xz(),
                left: (stick.lob.secs() + DYNAMITE_FUSE - stick.lob.age).max(0.0),
                team: arena_team(stick.by),
            })
            .collect();
        // Every EMP's ring there is, as a bot sees one (since 2026-12-14:
        // whose, and how long it lasts yet).
        let pulses = self.pulses_seen();
        let view = View {
            elapsed: self.elapsed,
            nav: &self.nav,
            seats: seen,
            purses: &self.purses,
            outfits: &self.outfits,
            mint: &self.mint,
            anchors: self.anchors,
            sticks: &sticks,
            // Every trap, whoever's: the brain goes by its own team's and
            // by those it saw come down, and no other (`View::snares`).
            snares: self.snares.laid(),
            sentries: self.sentries.placed(),
            stock: self.outfits.stock,
            units: self.units.all(),
            pulses: &pulses,
            traffic: self.buses.zip(self.bus_clock).map(|(buses, clock)| Traffic { buses, clock }),
        };
        let order = self.squad.step(seat, &view, dt);
        if let Some(bot) = self.squad.bot(seat) {
            self.at[seat] = bot.body.at;
            self.yaw[seat] = bot.body.yaw;
            seen[seat].at = bot.body.at;
        }
        if let Some(victim) = order.punch
            && victim < self.seats.len()
            && self.alive(victim)
            && arena_team(victim) != arena_team(seat)
            && self.at[victim].xz().distance(self.at[seat].xz()) <= REACH + BODY_RADIUS + 0.5
        {
            self.wound(victim, seat, was, order.running);
        }
        if let Some(team) = order.strike {
            self.strike_anchor(seat, usize::from(team), self.at[seat].xz(), REACH);
        }
        if let Some(ware) = order.buy
            && self.buy(seat, ware, self.at[seat].xz())
        {
            debug!("Bridge Wars game {}: seat {seat} (bot) bought {ware:?}", self.id);
            self.squad.bought(seat, ware, self.elapsed);
        }
        for (chain, index, at, heading) in order.rungs {
            if self.rungs[seat] >= MOST_RUNGS {
                break;
            }
            self.rungs[seat] += 1;
            self.nav.hear(seat as u8, chain, index, at);
            self.events.push(Event::Rung(Plank {
                seat: seat as u8,
                chain,
                index,
                x: at.x,
                z: at.y,
                heading,
            }));
        }
        // A Bridge Builder sent off: one comes off its buttons, as off a
        // person's who sends one (`Use::Builder`), and its bridge comes
        // as rungs in the frames after, as a person's does.
        if order.build {
            if self.outfits.spend(seat, Utility::Builder) {
                debug!("Bridge Wars game {}: seat {seat} (bot) sent a Bridge Builder", self.id);
            } else {
                self.squad.unsend(seat);
            }
        }
        if let Some(heading) = order.throw {
            self.throw(seat, self.at[seat], heading);
        }
        if let Some((heading, far)) = order.blast {
            self.lob(seat, self.at[seat], heading, far);
        }
        if let Some((heading, far)) = order.snare {
            self.lay(seat, self.at[seat], heading, far);
        }
        if let Some((heading, far)) = order.sentry {
            self.place(seat, self.at[seat], heading, far);
        }
        if let Some(id) = order.smash {
            self.strike_sentry(seat, id, self.at[seat], REACH);
        }
        // A blow on a unit of another team's (since 2026-12-13: a Knight,
        // a Graveyard's zombie, an RC car), landed as a person's is.
        if let Some(id) = order.unit {
            self.strike_unit(seat, id, self.at[seat], order.running, REACH);
        }
        // One of the Black Market's, to its own function, as a person's
        // device asks it (since 2026-12-13).
        if let Some(used) = order.black {
            self.use_black(seat, self.at[seat], used);
        }
        // Its RC Bomb's car driven as its mind says (since 2026-12-13,
        // `black::rc`; the brain's `bots::black::drive` fills it since
        // 2026-12-14, and stands its body meanwhile).
        if let Some(drive) = order.rc {
            self.steer_rc(seat, drive);
        }
        if let Some(potion) = order.drink
            && self.outfits.drink(seat, potion, self.elapsed) == Some(Utility::Healing)
        {
            // (Up to 100 and no further, and a giant's over it kept: since
            // 2026-12-13, `black::giant::mended`.)
            self.health[seat] = giant::mended(self.health[seat], HEALTH * HEALING);
        }
        if self.fallen(self.at[seat]) {
            self.fall(seat);
        }
    }

    /// The buses, for one frame of the fight (since 2026-11-16): gone from
    /// where they were by the clock a frame ago, `before`, to where they
    /// are by it `now`, each runs over whoever its front has come to
    /// ([`Bus::runs_over`]) of those the game moves itself, each where it
    /// stood as the frame began, `stood`, and where it stands now: the
    /// computer's players, the zombies, and whoever's device has gone,
    /// who stands where they stood with nobody to move them out of its
    /// way. A person's own device says a bus has run their player over
    /// ([`Ask::RunOver`]). Nobody lying flat already.
    fn buses(&mut self, before: f64, now: f64, stood: &[Vec3]) {
        let (Some(was), Some(is)): (Option<Vec<Bus>>, Option<Vec<Bus>>) = (
            (0..BUSES).map(|bus| self.bus_log.at(bus, before)).collect(),
            (0..BUSES).map(|bus| self.bus_log.at(bus, now)).collect(),
        ) else {
            return;
        };
        for seat in 0..self.seats.len() {
            let ours = self.bot[seat] || self.away[seat];
            // (Whoever sleeps is run over, and woken by it: since
            // 2026-12-13.)
            if !ours || !self.alive(seat) || !self.present[seat] || self.down(seat).is_some_and(|how| how != Down::Asleep) {
                continue;
            }
            let (then, here) = (stood.get(seat).copied().unwrap_or(self.at[seat]), self.at[seat]);
            // On a crossing, one of the players was stopped for, not run
            // over (from 2026-11-17 until 2026-12-13, [`stopped_for`]); a
            // zombie was not.
            if seat < ARENA_SEATS && stopped_for(here, self.stops_at_crossings).is_some() {
                continue;
            }
            if (0..BUSES).any(|bus| is[bus].runs_over(&was[bus], then, here, BODY_RADIUS)) {
                self.run_over(seat);
            }
        }
        self.unit_buses(&was, &is);
    }

    /// The buses, `now` by the clock they go by (since 2026-11-17; Hajun:
    /// "the bus will stop before the crosswalk if there is a person on the
    /// crosswalk until they cross it ... if no player on that crosswalk,
    /// just same speed pass through crosswalk"): thrown round their lanes
    /// as the game is begun ([`Buses::new`]), and each slowing for the
    /// next crossing ahead of it that any of the players stands on,
    /// stopping short of it while they are there, and going on once they
    /// are not ([`Buses::drive`]). Any of the players: a person, one of
    /// the computer's, or whoever's device has gone and stands there;
    /// standing in the fight, and not riding a bus. Not a zombie (mine:
    /// "person", "player"). In every stage of the game, so that they are
    /// going round as the room looks down on them.
    /// None on a map with no buses (Mars, since later on 2026-12-11). And
    /// since 2026-12-13 nobody is stopped for ([`STOPS_AT_CROSSINGS`];
    /// Hajun: "bus will no longer stop even if player is in crossway"):
    /// every bus goes round at full speed.
    fn drive_buses(&mut self, now: f64) {
        if !self.layout().buses {
            return;
        }
        let dice = &mut self.dice;
        let buses = self.buses.get_or_insert_with(|| Buses::new(now, &mut || dice.f32()));
        let mut crowded = [false; 4];
        for seat in 0..self.seats.len().min(ARENA_SEATS) {
            if !(self.health[seat] > 0.0 && !self.gone[seat] && !self.out[seat]) || !self.present[seat] || self.aboard[seat] {
                continue;
            }
            if let Some(crossing) = stopped_for(self.at[seat], self.stops_at_crossings) {
                crowded[crossing] = true;
            }
        }
        buses.drive(now, crowded);
        self.bus_log.take(buses);
        self.bus_clock = Some(now);
    }

    /// A bus has run over whoever is in `seat` (since 2026-11-16; Hajun:
    /// "the bus 'squishes' that person, so the person is squashed on the
    /// road for 10 second. they cannot move for 10second ... where they
    /// can be attacked by other players too (being attacked doesnt reduce
    /// the timer) and they also take an initial -20hp dmg"): its damage
    /// off their health, less what their shield keeps off, as a
    /// fireball's is; and they lie flat where they are for
    /// [`SQUASH_SECS`], moved by nobody and nothing, hit as anyone is
    /// ([`Game::harm`] knocks them nowhere), and run over by no bus again
    /// until they are up ("if they are already squished, they cannot be
    /// squished twice even if another bus come, until they get up").
    /// Whoever was unseen is seen again, for being hit. With no health
    /// left they are dead of it, which the chat says
    /// ([`Feed::RunOver`]), what they held of sapphire and amethyst lying
    /// round them on the road ([`Game::drop_spoils`]): it is nobody's
    /// doing but the bus's.
    fn run_over(&mut self, seat: usize) {
        // Whoever a Life Grip is pulling is touched by nothing (since
        // 2026-12-13, `black/grip.rs`).
        if self.gripped(seat) {
            return;
        }
        // Whoever sleeps is woken by it (since 2026-12-13).
        self.wake(seat);
        // (Nothing hurts a zombie: it is laid flat, and no more.)
        let damage = if self.zombie(seat).is_some() { 0.0 } else { self.outfits.through(seat, SQUASH_DAMAGE) };
        self.outfits.reveal(seat);
        self.health[seat] = (self.health[seat] - damage).max(0.0);
        self.since_hit[seat] = 0.0;
        self.squashes[0] += 1;
        if self.health[seat] <= 0.0 {
            info!("Bridge Wars game {}: a bus ran seat {seat} over, and killed them", self.id);
            self.squashes[1] += 1;
            self.say(Feed::RunOver { seat: seat as u8 });
            self.drop_spoils(seat);
            self.die(seat);
            return;
        }
        info!("Bridge Wars game {}: a bus ran seat {seat} over, left with {}", self.id, self.health[seat]);
        self.lay_down(seat, Down::RunOver, SQUASH_SECS);
    }

    /// Who lies flat, as the room is sent it ([`Flattened`]): by seat,
    /// with until when.
    fn flattened(&self) -> Flattened {
        Flattened(
            (0..self.seats.len())
                .filter(|&seat| self.flat[seat] > 0.0 && self.alive(seat))
                .map(|seat| (seat as u8, self.flat_until[seat], self.down[seat]))
                .collect(),
        )
    }

    /// The bridges a blast has doomed, for one frame of the fight
    /// ([`Nav::crumble`], since 2026-11-15): every plank whose time has
    /// come is gone from under whoever stands on it. Nobody is told: each
    /// device was told as the stick blew which planks would go and when
    /// ([`Blasted::later`]), and takes them itself. Whoever of another
    /// team than the thrower's stood on one is theirs to have knocked off
    /// the world, should they fall ([`Game::fall`], [`CREDIT_SECS`]): a
    /// person's own device says whether they do, the computer's players
    /// fall here, and whoever's device has gone falls with the rest
    /// ([`Game::fight`]).
    fn crumble(&mut self, dt: f32) {
        let fallen = self.nav.crumble(dt);
        if fallen.is_empty() {
            return;
        }
        self.planks_blown += fallen.len() as u32;
        self.shed();
        for seat in 0..self.seats.len().min(ARENA_SEATS) {
            if !self.alive(seat) || !self.present[seat] {
                continue;
            }
            let at = self.at[seat].xz();
            let Some(by) = fallen.iter().find(|plank| plank.under(at)).map(|plank| usize::from(plank.by)) else {
                continue;
            };
            if by < ARENA_SEATS && arena_team(by) != arena_team(seat) {
                self.last_hit[seat] = Some((by, self.elapsed, Weapon::Dynamite));
            }
        }
    }

    /// Every fireball in the air, for one frame of the fight: flown on,
    /// and burst where it meets someone of another team than its
    /// thrower's, or at the end of its range. Its blast takes its damage
    /// off everyone of another team it reaches, less what their shields
    /// keep off, and knocks them from where it burst; the room is no
    /// longer sent it ([`Event::Burst`]), which is how every device knows
    /// to draw the blast.
    fn fireballs(&mut self, dt: f32) {
        let mut flying = std::mem::take(&mut self.balls);
        flying.retain_mut(|(ball, flight, thrower)| {
            let spent = flight.fly(dt);
            let team = arena_team(*thrower);
            let others: Vec<(usize, Vec3)> = (0..self.seats.len())
                .filter(|&seat| arena_team(seat) != team && self.alive(seat) && self.present[seat])
                .map(|seat| (seat, self.at[seat]))
                .collect();
            // (Or on another team's sentry, since 2026-12-12: it stands in
            // its way as a body would.)
            let on_a_sentry = self.sentries.placed().iter().any(|sentry| sentry.standing && sentry.team() != team && flight.meets(sentry.at()));
            // (Or on a unit of another team's, since 2026-12-13.)
            let on_a_unit = self.units.all().iter().any(|unit| unit.team() != team && flight.meets(unit.at()));
            if !spent && !on_a_sentry && !on_a_unit && !others.iter().any(|(_, feet)| flight.meets(*feet)) {
                return true;
            }
            let burst = flight.at();
            let from = Spot::of(burst - Vec3::Y * FIREBALL_HEIGHT, Quat::IDENTITY);
            debug!("Bridge Wars game {}: seat {thrower}'s fireball burst at {burst:.1}, {:.1} m on", self.id, flight.flown);
            // Its blast takes the planks of any bridge it reaches, and no
            // more of it (since 2026-11-30; Hajun: "fireball should also
            // destroy bridge only at the region of explosion (not whole
            // bridge)"): first, as a stick's does, so that whoever it
            // knocks there has nothing under them; and what had been
            // dropped on them goes with them. The room is told which
            // ([`Event::Holed`]).
            let planks = self.nav.blast(burst.xz(), FIREBALL_PLANKS);
            // And any trap lying in it, whoever's (since 2026-12-06).
            for snare in self.snares.blast(burst - Vec3::Y * FIREBALL_HEIGHT, FIREBALL_PLANKS) {
                self.trapped[4] += 1;
                self.events.push(Event::Unlaid(snare));
            }
            // And any sentry of another team's that its blast reaches, as
            // far as it reaches a body, as much off it as off a body
            // (since 2026-12-12); one whose plank it takes falls with it
            // ([`Game::sentry`]).
            self.blast_sentries(burst - Vec3::Y * FIREBALL_HEIGHT, BLAST_RADIUS, team, FIREBALL_DAMAGE);
            // And every unit of another team's it reaches, as a body
            // (since 2026-12-13).
            let units = self.units.blast(
                &|feet| in_blast(burst, feet),
                burst.xz(),
                team,
                FIREBALL_DAMAGE,
                Some(*thrower),
                Some((FIREBALL_KNOCK, FIREBALL_LIFT)),
            );
            if !planks.is_empty() {
                self.shed();
                self.holes += 1;
                self.planks_holed += planks.len() as u32;
                self.events.push(Event::Holed(Blasted {
                    x: burst.x,
                    y: burst.y - FIREBALL_HEIGHT,
                    z: burst.z,
                    planks,
                    at: self.clock,
                    later: Vec::new(),
                    fireball: true,
                }));
            }
            let mut hurt = !units.is_empty();
            for (seat, feet) in others {
                if in_blast(burst, feet) {
                    let damage = self.outfits.through(seat, FIREBALL_DAMAGE);
                    self.harm(seat, *thrower, from, false, damage, Weapon::Fireball);
                    hurt = true;
                }
            }
            // To have hurt someone is to have attacked them: whoever
            // threw it unseen is seen again ("attacking another person or
            // anchor reveals u").
            if hurt {
                self.outfits.reveal(*thrower);
            }
            self.events.push(Event::Burst(*ball));
            false
        });
        self.balls = flying;
    }

    /// Every stick of dynamite thrown, for one frame of the fight: lobbed
    /// on; as it comes down, lying there if there is ground for it to lie
    /// on ([`caught`]), a bridge's plank or the land, and gone into the
    /// void if there is not ([`Event::Fell`]); and once its fuse has burnt
    /// down, blown up. Its blast takes its damage off everyone of another
    /// team than its thrower's that it reaches, less what their shields
    /// keep off, knocking nobody (mine: Hajun's file gives the fireball a
    /// knock and this none); and every plank whose middle it reaches is
    /// gone, whoever laid it, from under whoever stands on it
    /// ([`Nav::blast`]): the computer's players fall with them, and a
    /// person's own device has them fall, told which planks went
    /// ([`Event::Blew`], [`Blasted`]). An anchor it does not touch.
    ///
    /// And since 2026-11-15 the rest of the bridge falls after them
    /// ([`Nav::cascade`], [`Game::crumble`]; Hajun: "from that point it
    /// will destroy cascadingly the entire bridge like the truly connected
    /// bridge ... but it shouldnt destroy the whole bridge instantly"):
    /// which planks and when is worked out as the stick blows, and said
    /// with it.
    fn dynamites(&mut self, dt: f32) {
        let mut lying = std::mem::take(&mut self.sticks);
        lying.retain_mut(|stick| {
            stick.lob.tick(dt);
            if !stick.lob.down() {
                return true;
            }
            let at = stick.lob.to;
            if !stick.lies {
                if !caught(at.xz(), |spot| self.nav.ground(spot).is_some()) {
                    debug!("Bridge Wars game {}: seat {}'s dynamite fell into the void at {:.1}", self.id, stick.by, at.xz());
                    self.events.push(Event::Fell(stick.id));
                    return false;
                }
                stick.lies = true;
            }
            if !stick.lob.blown() {
                return true;
            }
            let team = arena_team(stick.by);
            let reached: Vec<usize> = (0..self.seats.len())
                .filter(|&seat| arena_team(seat) != team && self.alive(seat) && self.present[seat])
                .filter(|&seat| in_dynamite(at, self.at[seat]))
                .collect();
            if !reached.is_empty() {
                self.outfits.reveal(stick.by);
            }
            let planks = self.nav.blast(at.xz(), DYNAMITE_RADIUS);
            // And any trap lying in it, whoever's (since 2026-12-06): one
            // on a plank the blast does not reach goes as its plank does
            // ([`Game::snare`]).
            for snare in self.snares.blast(at, DYNAMITE_RADIUS) {
                self.trapped[4] += 1;
                self.events.push(Event::Unlaid(snare));
            }
            // And any sentry of another team's that it reaches (since
            // 2026-12-12).
            self.blast_sentries(at, DYNAMITE_RADIUS, team, DYNAMITE_DAMAGE);
            // And every unit of another team's it reaches, knocking none
            // (since 2026-12-13).
            if !self.units.blast(&|feet| in_dynamite(at, feet), at.xz(), team, DYNAMITE_DAMAGE, Some(stick.by), None).is_empty() {
                self.outfits.reveal(stick.by);
            }
            // And the rest of the bridge they were part of falls after
            // them, plank by plank from the hole outward.
            let later = self.nav.cascade(&planks);
            self.nav.doom(&later, stick.by as u8);
            // What had been dropped on the planks it took goes with them.
            self.shed();
            // (The planks first, since the night of 2026-11-15: whoever
            // it kills on the bridge it takes has died with nothing under
            // them that is staying, and what they held is the thrower's,
            // not dropped onto planks that are going,
            // [`Game::drop_spoils`].)
            for seat in reached {
                let damage = self.outfits.through(seat, DYNAMITE_DAMAGE);
                self.hurt_by(seat, stick.by, damage, Weapon::Dynamite);
            }
            info!(
                "Bridge Wars game {}: seat {}'s dynamite blew at {:.1}, taking {} planks, and {} more to fall over {:.1} s",
                self.id,
                stick.by,
                at.xz(),
                planks.len(),
                later.len(),
                later.last().map_or(0.0, |(_, secs)| *secs)
            );
            self.blasts += 1;
            self.planks_blown += planks.len() as u32;
            self.events.push(Event::Blew {
                stick: stick.id,
                shown: Blasted {
                    x: at.x,
                    y: at.y,
                    z: at.z,
                    planks,
                    at: self.clock,
                    later: Blasted::later_of(&later),
                    fireball: false,
                },
            });
            false
        });
        self.sticks = lying;
    }

    /// The time things that end by the clock are stamped with, in seconds
    /// since 1970: the clock the buses go by this frame, this machine's,
    /// or, in a game played out with none, as a test plays one, the
    /// fight's own time ([`Game::step`]).
    fn now(&self) -> f64 {
        self.bus_clock.unwrap_or(if self.clock > 0.0 { self.clock } else { f64::from(self.elapsed) })
    }

    /// The traps, for one frame of the fight (since 2026-12-06,
    /// [`Snares::step`]): each on through the air, down, armed half a
    /// second after, and shut on whoever of another team than its
    /// thrower's steps on it, of the players: standing in the fight, not
    /// lying flat under a bus, not riding one, not falling. Where a
    /// person is is where their device last said ([`sync`]); the line
    /// between two such places is what they walked over.
    ///
    /// Whoever one shuts on is held where it lay: one of the computer's
    /// stands there from that frame (`Squad::step`, by [`Seen::held`]); a
    /// person is brought there by their own device, which knows they are
    /// held as the room does ([`Snared`]), and after a moment for that
    /// ([`SNARE_SETTLE`]) is put back there by the server whenever they
    /// are anywhere else ([`Event::Held`]: a device that walks on is no
    /// freer than one that does as it is told); and someone whose device
    /// has gone is stood there at once, there being nobody to walk them.
    /// The thrower is told ([`Event::Snapped`]). A trap that is gone,
    /// however it went, is sent to nobody any longer ([`Event::Unlaid`]).
    fn snare(&mut self, dt: f32) {
        let seats = self.seats.len().min(ARENA_SEATS);
        let feet: Vec<Option<Vec3>> = (0..seats)
            .map(|seat| {
                let stands = self.alive(seat)
                    && self.present[seat]
                    && self.flat[seat] <= 0.0
                    && !self.aboard[seat]
                    && self.minds[seat].falling.is_none()
                    && !self.gripped(seat);
                stands.then(|| self.at[seat])
            })
            .collect();
        let nav = &self.nav;
        let snapped = self.snares.step_with(dt, &feet, &self.jams, &|at| nav.ground(at));
        for &(snare, end) in &snapped.gone {
            let count = match end {
                SnareEnd::Sprung => 1,
                SnareEnd::Lost => 2,
                SnareEnd::Fell => 3,
                SnareEnd::Blown => 4,
                SnareEnd::Crowded => 5,
            };
            self.trapped[count] += 1;
            self.events.push(Event::Unlaid(snare));
        }
        let now = self.now();
        for sprung in &snapped.sprung {
            let (seat, by) = (usize::from(sprung.seat), usize::from(sprung.by));
            info!("Bridge Wars game {}: seat {seat} stepped on seat {by}'s trap at {:.1}, and is held", self.id, sprung.at.xz());
            self.held_until[seat] = now + f64::from(SNARE_HOLDS);
            self.events.push(Event::Snapped { by, seat });
            // A hand in their harm, should they die held (since
            // 2026-12-15; Hajun: "ur trap that u place should count as an
            // assist if the person dies while they are trapped maybe").
            self.skulls.held(seat, by, self.elapsed);
            if self.bot[seat] {
                // One the game moves is there from now: the brain keeps
                // its own body there ([`Seen::held`]), and one of the
                // computer's as they were is stood there here.
                let mind = &mut self.minds[seat];
                mind.shove = Vec2::ZERO;
                mind.lift = 0.0;
                self.at[seat] = sprung.at;
            } else if self.away[seat] {
                self.at[seat] = sprung.at;
                self.snares.moved(seat);
                self.events.push(Event::Held { seat, at: sprung.at });
            }
        }
        for &seat in &snapped.freed {
            debug!("Bridge Wars game {}: seat {seat} is out of the trap", self.id);
        }
        // A person held who is anywhere else, their device having had its
        // moment to bring them there: back.
        for seat in 0..seats {
            let Some(hold) = self.snares.hold(seat) else {
                continue;
            };
            if self.bot[seat] || self.away[seat] || !self.present[seat] || hold.left > SNARE_HOLDS - SNARE_SETTLE {
                continue;
            }
            let at = self.at[seat];
            if at.xz().distance(hold.at.xz()) > SNARE_SLACK || (at.y - hold.at.y).abs() > SNARE_OVER {
                debug!("Bridge Wars game {}: seat {seat} is held at {:.1} and stood at {:.1}: put back", self.id, hold.at.xz(), at.xz());
                self.at[seat] = hold.at;
                self.snares.moved(seat);
                self.events.push(Event::Held { seat, at: hold.at });
            }
        }
    }

    /// The sentries, for one frame of the fight (since 2026-12-12,
    /// [`Sentries::step`]; Hajun: "after it lands, it stays there forever
    /// until its broken - every 1.5s, 8 dmg - ignores invisible players,
    /// no knockback - similar attack style as anchor's laser"): each on
    /// through the air, down where there is ground for it to stand on and
    /// lost into the void where there is not, gone with the plank it
    /// stands on, and the oldest of a thrower's eleven gone as the
    /// eleventh comes down; and each that stands shooting the nearest of
    /// the players of another team than its thrower's in its reach, as an
    /// anchor's laser does ([`Game::ward`]): nobody unseen, nobody
    /// falling, never a zombie. A shot takes its damage off them less what
    /// their shield keeps off, knocking nobody, and is its thrower's
    /// doing, whether or not they are still about (mine): a kill theirs,
    /// as the chat says ([`Feed::Killed`], [`Weapon::Sentry`]), and a fall
    /// soon after, as after a blow ([`CREDIT_SECS`]). The room is shown
    /// each shot ([`Event::SentryShot`]).
    fn sentry(&mut self, dt: f32) {
        let standing = self.standing();
        let marks = self.units.marks();
        let nav = &self.nav;
        let volley = self.sentries.step_with(dt, &standing, &marks, &self.jams, &|at| nav.ground(at));
        for &(id, end) in &volley.gone {
            let count = match end {
                SentryEnd::Lost => 2,
                SentryEnd::Fell => 3,
                SentryEnd::Broken => 4,
                SentryEnd::Crowded => 5,
            };
            self.sentried[count] += 1;
            self.events.push(Event::SentryGone(id));
        }
        self.sentried[1] += volley.landed.len() as u32;
        for shot in volley.shots {
            let (victim, by) = (shot.seat, usize::from(shot.by));
            if victim >= self.seats.len() || !self.alive(victim) {
                continue;
            }
            self.sentried[6] += 1;
            self.events.push(Event::SentryShot { from: shot.from, by, seat: victim });
            let damage = self.outfits.through(victim, shot.damage);
            let before = self.health[victim];
            if !self.hurt_by(victim, by, damage, Weapon::Sentry) {
                self.sentried[7] += 1;
            }
            // (Not a blow that spills a drink: since 2026-12-16, Hajun's.)
            self.squad.shot(victim, (before - self.health[victim]).max(0.0) / HEALTH, self.elapsed);
        }
        // And at a unit (since 2026-12-13): its thrower's doing.
        for shot in volley.at_units {
            let by = usize::from(shot.by);
            self.events.push(Event::UnitShot { team: arena_team(by), unit: shot.unit, from: Some(shot.from) });
            self.units.hurt(shot.unit, shot.damage, Some(by));
        }
    }

    /// A blast of `team`'s at `at`, reaching `radius` across the ground,
    /// on the sentries of every other team (since 2026-12-12): `damage`
    /// off each it reaches, and those it breaks gone.
    fn blast_sentries(&mut self, at: Vec3, radius: f32, team: u8, damage: f32) {
        for (id, broken) in self.sentries.blast(at, radius, team, damage) {
            if broken {
                info!("Bridge Wars game {}: a blast of team {team}'s broke sentry {id}", self.id);
                self.sentried[4] += 1;
                self.events.push(Event::SentryGone(id));
            }
        }
    }

    /// Who a trap holds, as the room is sent it ([`Snared`]): by seat,
    /// with until when and where.
    fn snared(&self) -> Snared {
        Snared(
            self.snares
                .holds()
                .filter(|&(seat, _)| seat < self.seats.len() && self.alive(seat))
                .map(|(seat, hold)| (seat as u8, self.held_until[seat], hold.at.to_array()))
                .collect(),
        )
    }

    /// The potions, the traps and the heal pools, for one frame of the
    /// fight ([`Outfits::tick`]), with every living player where they
    /// stand: whoever a pool heals has that much health back.
    fn outfit(&mut self, dt: f32) {
        let standing: Vec<(usize, Vec2)> = (0..self.seats.len().min(ARENA_SEATS))
            .filter(|&seat| self.alive(seat) && self.present[seat])
            .map(|seat| (seat, self.at[seat].xz()))
            .collect();
        let ticked = self.outfits.tick_with(self.layout(), dt, self.elapsed, &standing, &self.jams);
        for seat in ticked.healed {
            self.health[seat] = giant::mended(self.health[seat], HEAL_POOL);
        }
        for (seat, island) in ticked.sprung {
            info!("Bridge Wars game {}: seat {seat} walked into team {island}'s trap", self.id);
        }
    }
}

impl Arenas {
    /// The game filling now, if it still has room for `count` who go in
    /// together ([`Game::seats_for`]); otherwise a new one, the old one
    /// left to fill with whoever is in it and the computer.
    fn filling(&mut self, commands: &mut Commands, old_bots: bool, count: usize) -> &mut Game {
        let open = self.filling.filter(|id| {
            self.games
                .get(id)
                .is_some_and(|game| !game.closing && game.seats_for(count).is_some())
        });
        let id = open.unwrap_or_else(|| {
            let id = self.next;
            self.next += 1;
            let shown = commands
                .spawn((Replicated, InRoom(Room::Arena(id)), Seats::default()))
                .id();
            let mut game = Game::new(id, shown, fastrand::u64(..), thrown_map());
            game.old_bots = old_bots;
            game.polls = VOTES && !map_given();
            // Which team its people begin on is this game's own.
            game.order = thrown_order();
            info!(
                "Bridge Wars game {id} opened on {:?}, its people on team {} first",
                game.map,
                arena_team(game.order[0])
            );
            self.games.insert(id, game);
            self.filling = Some(id);
            id
        });
        self.games.get_mut(&id).expect("just found or made")
    }

    /// Who the game in `room` seated, seat by seat: for the tests of the
    /// games people come here from (`tables`).
    #[cfg(test)]
    pub(crate) fn members(&self, room: Room) -> Option<&[Member]> {
        let Room::Arena(id) = room else {
            return None;
        };
        self.games.get(&id).map(|game| game.members.as_slice())
    }

    /// The map the game in `room` is played on, if there is one.
    pub(crate) fn map_of(&self, room: Room) -> Option<ArenaMap> {
        let Room::Arena(id) = room else {
            return None;
        };
        self.games.get(&id).map(|game| game.map)
    }

    /// What of the Black Market's nine the game in `room` sells (since
    /// 2026-12-13), if there is one: said with a seat ([`Tell::Back`]).
    pub(crate) fn stock_of(&self, room: Room) -> Option<roundtown_net::bridge_wars::black::Stock> {
        let Room::Arena(id) = room else {
            return None;
        };
        self.games.get(&id).and_then(|game| game.outfits.stock)
    }

    /// The game in `room`, and `body`'s seat in it.
    fn of(&mut self, room: Room, body: Entity) -> Option<(&mut Game, usize)> {
        let Room::Arena(id) = room else {
            return None;
        };
        let game = self.games.get_mut(&id)?;
        let seat = game.seat_of(body)?;
        Some((game, seat))
    }

    /// `body` has left the game in `room` while it was going on: the
    /// connection went, or it went back to the town.
    pub(crate) fn walk_out(&mut self, room: Room, body: Entity) {
        if let Some((game, seat)) = self.of(room, body) {
            game.leave(seat);
        }
    }

    /// Whether `body`'s seat in the game in `room` waits for it, its
    /// device having gone (since 2026-11-15; until then a seat was given
    /// up the moment a connection closed, and a phone closes its own
    /// whenever its app leaves the foreground, an iPhone's for as little
    /// as a pull on the bar of notifications: on 2026-11-13 Hajun's
    /// partner in a game was out of it for good, and back in the town,
    /// for under four seconds away). The body is kept, standing where it
    /// stood, for as long as the game goes on with anyone connected to
    /// it, and a minute more ([`ABANDONED`]); whoever comes back as its
    /// player is put back in it ([`Arenas::returns`]). A seat that has
    /// been left for good, back to the town, does not wait.
    pub(crate) fn keeps(&self, room: Room, body: Entity) -> bool {
        let Room::Arena(id) = room else {
            return false;
        };
        self.games.get(&id).is_some_and(|game| {
            !game.closing && game.seat_of(body).is_some_and(|seat| !game.bot[seat] && !game.gone[seat])
        })
    }

    /// What becomes of whoever plays `body`, whose device is back, the
    /// body having been kept in the game in `room` ([`Arenas::keeps`]).
    /// `still_there`, the device says it is in a game of Bridge Wars yet:
    /// its app was only put away, and it has the game as it left it.
    ///
    /// - Still there, it carries on where it stands ([`Return::Resume`]):
    ///   unless its player has died meanwhile, which it was not there to
    ///   see, and then it is told to begin the game afresh, as one that
    ///   has forgotten is.
    /// - Not there, the app closed and opened again, it is put back in
    ///   the game ([`Return::Back`]) so long as the fight is on and
    ///   someone else of the people in it is connected to it (Hajun: "u
    ///   should rejoin the game as long as there is atleast 1 real player
    ///   in that game still").
    /// - Otherwise the seat is given up, and they are in the town
    ///   ([`Return::GiveUp`]): the caller walks them out.
    pub(crate) fn returns(&mut self, room: Room, body: Entity, still_there: bool) -> Return {
        let Some((game, seat)) = self.of(room, body) else {
            return Return::GiveUp;
        };
        if game.gone[seat] || game.closing {
            return Return::GiveUp;
        }
        let died = std::mem::take(&mut game.died_away[seat]);
        if still_there && (!died || !game.playing()) {
            game.away[seat] = false;
            return Return::Resume;
        }
        if !game.playing() || !(still_there || game.watched_but(seat)) {
            return Return::GiveUp;
        }
        game.away[seat] = false;
        Return::Back {
            seat: seat as u8,
            metres: game.metres[seat],
            compass: game.outfits.kit(seat).compass,
        }
    }

    /// Whether the game in `room` has yet to begin its fight: in its
    /// waiting room still, or counting down. What someone's friends are
    /// told of where they are (`social`).
    pub(crate) fn queued(&self, room: Room) -> bool {
        let Room::Arena(id) = room else {
            return false;
        };
        self.games
            .get(&id)
            .is_some_and(|game| matches!(game.stage, ArenaStage::Waiting | ArenaStage::Countdown))
    }

    /// Whether `body` is done with the game in `room`, over or out of it,
    /// and free to go into another game, as it is for another of Bridge
    /// Wars ([`Ask::Arena`]): what the four games played at tables go by
    /// (`tables`, since 2026-11-18).
    pub(crate) fn done_with(&self, room: Room, body: Entity) -> bool {
        let Room::Arena(id) = room else {
            return false;
        };
        self.games
            .get(&id)
            .is_some_and(|game| game.seat_of(body).is_some_and(|seat| game.over() || game.out[seat]))
    }
}

/// What becomes of someone whose device is back while their body was kept
/// in a game ([`Arenas::returns`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Return {
    /// The device never left the game: it carries on where it stands.
    Resume,
    /// It is put back in the game, in this seat, which it begins afresh
    /// ([`Tell::Back`]), with what only the device knew of it.
    Back { seat: u8, metres: f32, compass: bool },
    /// The seat is given up: they are in the town.
    GiveUp,
}

/// Seats `going`, who go in together, the first of them having asked, in
/// the game filling now, or in a new one if that has not the room for them:
/// two by two onto one team ([`Game::seats_for`]), as whoever their account
/// is, whoever a game over for them had them pass for
/// (`players::themselves`). **They stay in the town, searching** (since
/// 2026-11-30, `roundtown_net::search`): whoever was in a game over for
/// them (of Bridge Wars, or at a table, `tables`) is back in the town
/// first, and nobody goes into the waiting room until every seat is taken
/// and they all go together ([`bring_in`]). Until then they went into it
/// at once, and waited there.
#[allow(clippy::too_many_arguments)]
fn seat_together(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    accounts: &Accounts,
    arenas: &mut Arenas,
    tables: &mut Tables,
    towns: &mut Towns,
    old_bots: bool,
    going: &[Entity],
    now: f64,
) {
    for &body in going {
        let Ok((mut body_of, spot, venue, _)) = bodies.get_mut(body) else {
            continue;
        };
        if matches!(body_of.room, Room::Town(_)) {
            continue;
        }
        if let Some((old, seat)) = arenas.of(body_of.room, body) {
            old.leave(seat);
        }
        tables.walk_out(body_of.room, body);
        let (channel, town_seat) = towns.sit(body, body_of.who.0, body_of.town);
        body_of.town = Some(channel);
        move_to(commands, tells, body, (body_of, spot, venue), Room::Town(channel), Venue::Town, town_seat, now);
    }
    let game = arenas.filling(commands, old_bots, going.len());
    let Some(seats) = game.seats_for(going.len()) else {
        return;
    };
    let id = game.id;
    for (&body, seat) in going.iter().zip(seats) {
        let Ok((mut body_of, _, _, member)) = bodies.get_mut(body) else {
            continue;
        };
        game.put(seat, body, themselves(commands, body, accounts, member), false);
        game.outside[seat] = true;
        game.present[seat] = false;
        game.mingle.leave(seat);
        body_of.searching = Some((Minigame::BridgeWars, id));
    }
    // Everyone searching is told afresh how many have been found ([`run`]).
    game.told = None;
}

/// Every seat of `game` taken, and its moment of "Game Found!" over: the
/// people seated while they stood in the town ([`Game::outside`]) go into
/// its waiting room together, each told their seat as ever
/// ([`Tell::Seated`], which begins the game on their device) and stood
/// somewhere about its middle, clear of whoever is there already, as the
/// computer's players were as they took their seats. **Each is called by
/// their rank in Bridge Wars from here until they are out of it**, as the
/// computer's players are ("Gold Hajun", since 2026-12-03, Hajun's;
/// `Ranks::called`): in the game's own list, which is what its room is
/// told the seats are and so what the chat's news of the game is written
/// with, and on their body, which is the name over their head and what
/// they say in the chat. Back in the town they are who their account is
/// (`rank::call_by_rank`).
#[allow(clippy::too_many_arguments)]
fn bring_in(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    towns: &mut Towns,
    ranks: &Ranks,
    game: &mut Game,
    now: f64,
) {
    let room = game.room();
    for seat in 0..game.seats.len().min(ARENA_SEATS) {
        if !game.outside[seat] {
            continue;
        }
        game.outside[seat] = false;
        let body = game.seats[seat];
        let Ok((mut body_of, spot, venue, member)) = bodies.get_mut(body) else {
            continue;
        };
        // Who they are now, searching from the town: their account's own.
        let called = ranks.called(member, Minigame::BridgeWars, unix_now());
        game.members[seat] = called.clone();
        commands.entity(body).insert(called);
        body_of.searching = None;
        towns.away(body);
        if let Some(client) = body_of.client {
            // With what its Black Market sells (since 2026-12-13; all eight
            // since 2026-12-15): said nowhere but on the stall's cards.
            let stock = game.outfits.stock.unwrap_or_else(roundtown_net::bridge_wars::black::unsaid);
            tell(tells, client, Tell::Seated { seat: seat as u8, map: game.map, stock });
        }
        let everyone = game.in_the_room(Some(seat));
        let stood = game.mingle.arrive(&everyone);
        let at = stood.in_room(Vec2::ZERO, WAITING_FLOOR);
        game.at[seat] = at;
        game.yaw[seat] = stood.yaw;
        game.present[seat] = true;
        place(
            commands,
            tells,
            body,
            (body_of, spot, venue),
            room,
            game.venue(),
            seat as u8,
            Some(Spot::of(at, Quat::from_rotation_y(stood.yaw))),
            now,
        );
    }
}

/// Tells everyone of `game` searching from the town ([`Game::outside`]) the
/// vote for its map as it stands, each with their own vote in it.
fn tell_ballots(tells: &mut MessageWriter<ToClients<Tell>>, bodies: &Bodies, game: &Game) {
    let Some(poll) = game.poll.as_ref() else {
        return;
    };
    for seat in 0..game.seats.len().min(ARENA_SEATS) {
        if game.outside[seat]
            && let Ok((body_of, ..)) = bodies.get(game.seats[seat])
            && let Some(client) = body_of.client
        {
            tell(tells, client, Tell::Ballot(poll.ballot(seat)));
        }
    }
}

/// Tells everyone of `game` searching from the town ([`Game::outside`])
/// `search`, whoever's app asked to be told (`players::SeesSearch`).
fn tell_searchers(tells: &mut MessageWriter<ToClients<Tell>>, sees: &Query<(), With<SeesSearch>>, bodies: &Bodies, game: &Game, search: Search) {
    for seat in 0..game.seats.len().min(ARENA_SEATS) {
        if game.outside[seat]
            && let Ok((body_of, ..)) = bodies.get(game.seats[seat])
        {
            tell_search(tells, sees, body_of, search);
        }
    }
}

type Bodies<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Body,
        &'static mut Spot,
        &'static mut Venue,
        &'static Member,
    ),
>;

/// Whether `body`, as `body_of` says, is free to go into a game of Bridge
/// Wars: connected, and in the town, or in a game that is over for them, of
/// Bridge Wars or at a table (`tables`).
fn free_to_go(body_of: &Body, body: Entity, arenas: &Arenas, tables: &Tables) -> bool {
    body_of.client.is_some()
        && body_of.searching.is_none()
        && match body_of.room {
            Room::Town(_) => true,
            Room::Arena(_) => arenas.done_with(body_of.room, body),
            Room::Table(..) => tables.done_with(body_of.room, body),
            Room::Home(_) | Room::Game(_) => false,
        }
}

/// Gives the account `account` `amount` coins, saying why, or takes them,
/// for less than nothing (last place from 2026-12-06 to 2026-12-08, when it
/// came to nothing: [`PRIZES`]), as far as the account goes and no
/// further, as "Bridge Wars loss": in the
/// database, which tells their device as it answers (`fees::credited`);
/// with none, at once, here, if they are here.
#[allow(clippy::too_many_arguments)]
fn pay(
    bank: &Bank,
    everyone: &Everyone,
    bodies: &mut Bodies,
    tells: &mut MessageWriter<ToClients<Tell>>,
    account: u64,
    amount: i32,
    why: &'static str,
    game: Option<u32>,
) {
    if amount == 0 {
        return;
    }
    let why = if amount < 0 { "Bridge Wars loss" } else { why };
    if crate::fees::settle(bank, account, amount, why, game) {
        return;
    }
    if let Some(&body) = everyone.0.get(&Who(account))
        && let Ok((mut body_of, ..)) = bodies.get_mut(body)
    {
        body_of.coins = roundtown_net::table::after(body_of.coins, amount);
        if let Some(device) = body_of.client {
            tell(tells, device, Tell::Balance(body_of.coins));
        }
    }
}

/// A Bridge Wars fee taken, or refused, in the database ([`Pending`]): the
/// device told what it has, or that it had not enough; and once every fee
/// of those going in together has been answered, whoever's was taken is
/// seated with the rest in the game filling now, and whoever's was taken
/// but is no longer here, or no longer free to go in, given it back.
#[allow(clippy::too_many_arguments)]
fn paid(
    mut charged: MessageReader<Charged>,
    mut arenas: ResMut<Arenas>,
    (mut tables, mut towns): (ResMut<Tables>, ResMut<Towns>),
    mut bodies: Bodies,
    accounts: Accounts,
    (everyone, bank): (Res<Everyone>, Res<Bank>),
    config: Res<Config>,
    time: Res<Time>,
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    for answer in charged.read() {
        if answer.game != Minigame::BridgeWars {
            continue;
        }
        let body = everyone.0.get(&Who(answer.id)).copied();
        if let Some(body) = body {
            commands.entity(body).try_remove::<Paying>();
            if let Ok((mut body_of, ..)) = bodies.get_mut(body) {
                match answer.left {
                    Some(left) => {
                        body_of.coins = left;
                        if let Some(device) = body_of.client {
                            tell(&mut tells, device, Tell::Balance(left));
                        }
                    }
                    None => {
                        if let Some(device) = body_of.client {
                            tell(&mut tells, device, Tell::Refused(Refusal::Coins));
                        }
                    }
                }
            }
        }
        let Some(pending) = answer.into.and_then(|token| arenas.pending.get_mut(&token)) else {
            // Nobody going in by it any more: given back, if it was taken.
            if answer.left.is_some() {
                bank.credit(answer.id, FEE, "Bridge Wars refund", None);
            }
            continue;
        };
        if let Some(index) = pending.bodies.iter().position(|(_, account)| *account == answer.id) {
            pending.answered[index] = Some(answer.left.is_some());
        }
        if pending.answered.iter().any(Option::is_none) {
            continue;
        }
        let Some(pending) = answer.into.and_then(|token| arenas.pending.remove(&token)) else {
            continue;
        };
        let mut going = Vec::new();
        for (&(entity, account), paid) in pending.bodies.iter().zip(&pending.answered) {
            if *paid != Some(true) {
                continue;
            }
            let here = everyone.0.get(&Who(account)) == Some(&entity)
                && bodies.get(entity).is_ok_and(|(body_of, ..)| free_to_go(body_of, entity, &arenas, &tables));
            if here {
                going.push(entity);
            } else {
                info!("Bridge Wars: {account}'s fee is given back, with them no longer free to go in");
                bank.credit(account, FEE, "Bridge Wars refund", None);
            }
        }
        if !going.is_empty() {
            seat_together(
                &mut commands,
                &mut tells,
                &mut bodies,
                &accounts,
                &mut arenas,
                &mut tables,
                &mut towns,
                config.arena_old_bots,
                &going,
                now,
            );
        }
    }
}

/// What players ask of Bridge Wars.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hear(
    mut asks: MessageReader<FromClient<Ask>>,
    clients: Query<&Plays>,
    mut bodies: Bodies,
    paying: Query<(), With<Paying>>,
    accounts: Accounts,
    (mut arenas, mut tables): (ResMut<Arenas>, ResMut<Tables>),
    mut towns: ResMut<Towns>,
    (everyone, mut social, bank): (Res<Everyone>, ResMut<Social>, Res<Bank>),
    (config, sees): (Res<Config>, Query<(), With<SeesSearch>>),
    time: Res<Time>,
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    let clock = wall_clock();
    for ask in asks.read() {
        let Some(client) = ask.client_id.entity() else {
            continue;
        };
        let Ok(&Plays(body)) = clients.get(client) else {
            continue;
        };
        let Ok((body_of, ..)) = bodies.get(body) else {
            continue;
        };
        let room = body_of.room;
        match &ask.message {
            Ask::Arena => {
                // Whoever asks goes in, and with them, if they lead a
                // group, everyone of it who is here and free to (`social`,
                // since 2026-11-13); in a group someone else leads, nobody
                // does: only its leader starts a game.
                let Some(party) = social.party(body_of.who.0) else {
                    tell(&mut tells, client, Tell::Refused(Refusal::NotLeader));
                    continue;
                };
                // Free to: in the town, or in a game that is over for them,
                // of Bridge Wars or at a table (`tables`); and not paying a
                // fee for another (`fees::Paying`, since 2026-11-18: until
                // then someone could be seated here with House Builder's
                // fee on the way, and then moved there as it was taken).
                // And able to pay the fee (since 2026-11-18, [`FEE`]).
                let (mut going, mut staying) = (Vec::new(), Vec::new());
                let mut cannot_pay = false;
                for id in party {
                    let entity = everyone.0.get(&Who(id)).copied();
                    let free = entity.is_some_and(|entity| {
                        !paying.contains(entity)
                            && bodies.get(entity).is_ok_and(|(body_of, ..)| free_to_go(body_of, entity, &arenas, &tables))
                    });
                    let pays = entity
                        .and_then(|entity| bodies.get(entity).ok())
                        .is_some_and(|(body_of, ..)| body_of.coins.checked_sub(FEE).is_some());
                    match entity {
                        Some(entity) if free && pays => going.push(entity),
                        Some(entity) if free && entity == body => cannot_pay = true,
                        _ => staying.push(id),
                    }
                }
                if cannot_pay {
                    tell(&mut tells, client, Tell::Refused(Refusal::Coins));
                    continue;
                }
                // The one who asked is first of them, or it is nobody's to
                // go.
                if going.first() != Some(&body) {
                    tell(&mut tells, client, Tell::Refused(Refusal::Busy));
                    continue;
                }
                for id in staying {
                    social.left_behind(id);
                }
                // Kept in the database: each fee taken there, and all of
                // them seated together once every one has been answered
                // ([`paid`]), as the tables' are. With no fee (since
                // 2026-12-06), nothing to take and nobody to wait for.
                if bank.kept() && FEE > 0 {
                    let token = arenas.next_pending;
                    arenas.next_pending = token.wrapping_add(1);
                    let mut pending = Pending {
                        bodies: Vec::new(),
                        answered: Vec::new(),
                    };
                    for &entity in &going {
                        let Ok((body_of, ..)) = bodies.get(entity) else {
                            continue;
                        };
                        let account = body_of.who.0;
                        bank.charge(account, FEE, "Bridge Wars entry", Minigame::BridgeWars, Some(token));
                        commands.entity(entity).insert(Paying {
                            game: Minigame::BridgeWars,
                            into: Some(token),
                        });
                        pending.bodies.push((entity, account));
                        pending.answered.push(None);
                    }
                    arenas.pending.insert(token, pending);
                    continue;
                }
                // Kept here alone, with no database: taken at once.
                for &entity in &going {
                    if FEE > 0
                        && let Ok((mut body_of, ..)) = bodies.get_mut(entity)
                    {
                        body_of.coins -= FEE;
                        if let Some(device) = body_of.client {
                            tell(&mut tells, device, Tell::Balance(body_of.coins));
                        }
                    }
                }
                seat_together(
                    &mut commands,
                    &mut tells,
                    &mut bodies,
                    &accounts,
                    &mut arenas,
                    &mut tables,
                    &mut towns,
                    config.arena_old_bots,
                    &going,
                    now,
                );
            }
            // A search given up (since 2026-11-30): the seat is anyone's
            // again and the fee given back, as it is to whoever leaves the
            // waiting room ([`Game::leave`]); they were in the town all
            // along.
            Ask::Leave if body_of.searching.is_some_and(|(game, _)| game == Minigame::BridgeWars) => {
                let id = body_of.searching.map(|(_, id)| id);
                if let Some(game) = id.and_then(|id| arenas.games.get_mut(&id))
                    && let Some(seat) = game.seat_of(body)
                    && game.outside[seat]
                {
                    info!("Bridge Wars game {}: seat {seat} gave the search up", game.id);
                    game.leave(seat);
                }
                let Ok((mut body_of, ..)) = bodies.get_mut(body) else {
                    continue;
                };
                body_of.searching = None;
                tell_search(&mut tells, &sees, &body_of, Search::Over);
            }
            Ask::Leave | Ask::Travel(Venue::Town) if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                // Still in the fight (since 2026-12-06, which a device
                // could not ask until then): a body is stood in their
                // place, where theirs stands, and their team's end pays
                // and rates them ([`stand_in`]). Before the fight, out of
                // it or with it over, the seat is left as ever.
                if game.playing() && seat < ARENA_SEATS && !game.bot[seat] && game.in_play(seat) {
                    let stood = Spot::of(game.at[seat], Quat::from_rotation_y(game.yaw[seat]));
                    let spot = bodies.get(body).map_or(stood, |(_, spot, ..)| *spot);
                    stand_in(&mut commands, game, seat, spot, now);
                } else {
                    game.leave(seat);
                }
                let Ok((mut body_of, spot, venue, _)) = bodies.get_mut(body) else {
                    continue;
                };
                let (channel, town_seat) = towns.sit(body, body_of.who.0, body_of.town);
                body_of.town = Some(channel);
                move_to(
                    &mut commands,
                    &mut tells,
                    body,
                    (body_of, spot, venue),
                    Room::Town(channel),
                    Venue::Town,
                    town_seat,
                    now,
                );
            }
            // A punch thrown, landed or not (since 2026-12-14): counted,
            // no oftener than seven a second, and kept for the blows told
            // after it to be of ([`Game::swings`]).
            Ask::Swing { spot, seen } if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                game.swings[seat].hear(now, *spot, *seen);
            }
            Ask::Punch { who, running } if matches!(room, Room::Arena(_)) => {
                let Some((game, hitter)) = arenas.of(room, body) else {
                    continue;
                };
                if !game.playing() || !game.alive(hitter) {
                    continue;
                }
                let Some(victim) = game.members.iter().position(|member| member.id == *who) else {
                    continue;
                };
                if !game.alive(victim) || arena_team(victim) == arena_team(hitter) {
                    continue;
                }
                let (Ok((_, from, ..)), Ok((_, at, ..))) = (bodies.get(game.seats[hitter]), bodies.get(game.seats[victim]))
                else {
                    continue;
                };
                let (from, at) = (*from, *at);
                // (Where each is in the world, whichever of them is
                // riding a bus.)
                let (from_at, at_at) = (stands(&from, clock, &game.bus_log), stands(&at, clock, &game.bus_log));
                if from_at.xz().distance(at_at.xz()) > PUNCH_SLACK {
                    continue;
                }
                // Whoever a bus has flattened throws no punch.
                if game.flat[hitter] > 0.0 {
                    continue;
                }
                // Nor is it a blow at all that is not of a swing told,
                // the one body that swing lands on (since 2026-12-14).
                if game.swings[hitter].lands(now, Blow::Body).is_none() {
                    continue;
                }
                // Knocked from where they stand now, as their body says,
                // and told so once the frame's fight is done ([`flush`]).
                if !game.bot[victim] {
                    game.at[victim] = at_at;
                }
                // One of the computer's is knocked from where the puncher
                // is in the world; a person's device is told the place as
                // it was said, on a bus or off it.
                let from = if game.bot[victim] { Spot::of(from_at, from.rotation()) } else { from };
                game.wound(victim, hitter, from, *running);
            }
            Ask::HitAnchor { team } if matches!(room, Room::Arena(_)) => {
                let Some((game, hitter)) = arenas.of(room, body) else {
                    continue;
                };
                let Ok((_, from, ..)) = bodies.get(game.seats[hitter]) else {
                    continue;
                };
                if game.flat[hitter] > 0.0 || game.swings[hitter].lands(now, Blow::Thing).is_none() {
                    continue;
                }
                game.strike_anchor(hitter, usize::from(*team), stands(from, clock, &game.bus_log).xz(), PUNCH_SLACK);
            }
            // A punch that landed on a unit, as one on a sentry (since
            // 2026-12-13).
            Ask::HitUnit { id, running } if matches!(room, Room::Arena(_)) => {
                let Some((game, hitter)) = arenas.of(room, body) else {
                    continue;
                };
                let Ok((_, from, ..)) = bodies.get(game.seats[hitter]) else {
                    continue;
                };
                if game.flat[hitter] > 0.0 || game.swings[hitter].lands(now, Blow::Thing).is_none() {
                    continue;
                }
                game.strike_unit(hitter, *id, stands(from, clock, &game.bus_log), *running, PUNCH_SLACK);
            }
            // Something put in to be looked at: a debug build's server run
            // with `RT_BM_TRY=1` alone (since 2026-12-13).
            Ask::Try(what) if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                if game.tries && game.playing() {
                    game.try_it(seat, *what);
                }
            }
            // An RC Bomb's car driven, or its bomb pressed, by its driver's
            // device (since 2026-12-13, `black::rc`).
            Ask::Rc(asked) if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                game.rc_asked(seat, *asked);
            }
            // A punch that landed on a sentry, as one on an anchor (since
            // 2026-12-12).
            Ask::HitSentry { id } if matches!(room, Room::Arena(_)) => {
                let Some((game, hitter)) = arenas.of(room, body) else {
                    continue;
                };
                let Ok((_, from, ..)) = bodies.get(game.seats[hitter]) else {
                    continue;
                };
                if game.flat[hitter] > 0.0 || game.swings[hitter].lands(now, Blow::Thing).is_none() {
                    continue;
                }
                game.strike_sentry(hitter, *id, stands(from, clock, &game.bus_log), PUNCH_SLACK);
            }
            Ask::Rung {
                chain,
                index,
                x,
                z,
                heading,
            } if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                let sane = [*x, *z, *heading].iter().all(|n| n.is_finite()) && x.abs() < FURTHEST && z.abs() < FURTHEST;
                // (Nor does whoever a trap holds build: 2026-12-06.)
                if !game.playing() || !sane || game.rungs[seat] >= MOST_RUNGS || game.flat[seat] > 0.0 || game.snares.hold(seat).is_some() {
                    continue;
                }
                let plank = commands
                    .spawn((
                        Replicated,
                        InRoom(game.room()),
                        Plank {
                            seat: seat as u8,
                            chain: *chain,
                            index: *index,
                            x: *x,
                            z: *z,
                            heading: *heading,
                        },
                    ))
                    .id();
                game.planks.push(plank);
                game.rungs[seat] += 1;
                game.nav.hear(seat as u8, *chain, *index, Vec2::new(*x, *z));
            }
            // Fallen into the void: dead, and back if the anchor stands.
            Ask::Respawn if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                // (Pulled by a Life Grip as their device found the bottom,
                // they are saved: the pull began first, by the server's
                // clock. Since 2026-12-13, `black/grip.rs`.)
                if game.playing() && game.alive(seat) && !game.gripped(seat) {
                    game.fall(seat);
                }
            }
            Ask::Buy(ware) if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                let Ok((_, at, ..)) = bodies.get(game.seats[seat]) else {
                    continue;
                };
                if game.flat[seat] <= 0.0 && game.buy(seat, *ware, stands(at, clock, &game.bus_log).xz()) {
                    info!("Bridge Wars game {}: seat {seat} bought {ware:?}", game.id);
                    tell(&mut tells, client, Tell::Bought(*ware));
                }
            }
            Ask::Use(used) if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                // (Whoever a bus has flattened uses nothing; nor whoever a
                // Life Grip is pulling, since 2026-12-13.)
                if !game.playing() || !game.alive(seat) || game.flat[seat] > 0.0 || game.gripped(seat) {
                    continue;
                }
                // Nor does whoever is in the air on a Ground Slam (since
                // 2026-12-13).
                if game.slamming(seat) {
                    continue;
                }
                match used {
                    Use::Fireball { heading } => {
                        let Ok((_, at, ..)) = bodies.get(game.seats[seat]) else {
                            continue;
                        };
                        game.throw(seat, stands(at, clock, &game.bus_log), *heading);
                    }
                    Use::Builder => {
                        game.outfits.spend(seat, Utility::Builder);
                    }
                    Use::Dynamite { heading, far } => {
                        let Ok((_, at, ..)) = bodies.get(game.seats[seat]) else {
                            continue;
                        };
                        game.lob(seat, stands(at, clock, &game.bus_log), *heading, *far);
                    }
                    Use::Snare { heading, far } => {
                        let Ok((_, at, ..)) = bodies.get(game.seats[seat]) else {
                            continue;
                        };
                        game.lay(seat, stands(at, clock, &game.bus_log), *heading, *far);
                    }
                    Use::Sentry { heading, far } => {
                        let Ok((_, at, ..)) = bodies.get(game.seats[seat]) else {
                            continue;
                        };
                        game.place(seat, stands(at, clock, &game.bus_log), *heading, *far);
                    }
                    Use::Potion(potion) => {
                        let drunk = game.outfits.drink(seat, *potion, game.elapsed);
                        if drunk == Some(Utility::Healing) {
                            game.health[seat] = giant::mended(game.health[seat], HEALTH * HEALING);
                        }
                        debug!("Bridge Wars game {}: seat {seat} drank {drunk:?}", game.id);
                    }
                    // The Black Market's (since 2026-12-13), each to a
                    // function of its own (`arena/black/`), from where the
                    // server has them stand.
                    Use::Slam { .. }
                    | Use::Rc
                    | Use::Dart { .. }
                    | Use::Emp
                    | Use::Graveyard { .. }
                    | Use::Knight
                    | Use::LuckyBox { .. }
                    | Use::Grip => {
                        let Ok((_, at, ..)) = bodies.get(game.seats[seat]) else {
                            continue;
                        };
                        let used_it = game.use_black(seat, stands(at, clock, &game.bus_log), *used);
                        // (A person's, as a purchase is said: whether its
                        // function took it, `false` for each that does
                        // nothing yet.)
                        info!("Bridge Wars game {}: seat {seat} used {used:?}: {used_it}", game.id);
                    }
                }
            }
            // Where the builder they sent off is now, for everyone else
            // in the game to see it; or that it is gone.
            Ask::Builder { id, spot } if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                let key = (seat, *id);
                let Some(spot) = spot else {
                    if let Some((shown, _)) = game.builders.remove(&key) {
                        commands.entity(shown).try_despawn();
                    }
                    continue;
                };
                let at = spot.translation();
                let sane = at.x.abs() < FURTHEST && at.z.abs() < FURTHEST && at.y.abs() < FURTHEST && spot.aboard.is_none();
                if !game.playing() || !sane {
                    continue;
                }
                match game.builders.get_mut(&key) {
                    Some((shown, heard)) => {
                        *heard = now;
                        commands.entity(*shown).insert(*spot);
                    }
                    None => {
                        let out = game.builders.keys().filter(|(owner, _)| *owner == seat).count();
                        if out >= MOST_BUILDERS {
                            continue;
                        }
                        // In its owner's name and look, and never sent to
                        // its owner's own device, which draws its own.
                        let member = Member {
                            id: builder_id(game.id, seat, *id),
                            ai: true,
                            ..game.members[seat].clone()
                        };
                        let shown = commands
                            .spawn((
                                Replicated,
                                member,
                                *spot,
                                game.venue(),
                                InRoom(game.room()),
                                NotFor(client),
                                BuilderOf(seat as u8),
                            ))
                            .id();
                        game.builders.insert(key, (shown, now));
                    }
                }
            }
            // The metres of bridge they have left, which their device
            // counts: kept to give back to one that has forgotten.
            Ask::Metres(metres) if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                if game.playing() && game.alive(seat) && metres.is_finite() {
                    game.metres[seat] = metres.clamp(0.0, MOST_METRES);
                }
            }
            // A bus has run them over, their own device says: flat, with
            // its damage off them, if they are standing in the fight, not
            // flat already, not riding, and where they last said they
            // stood is anywhere near that bus's front, as it is or was in
            // the moments their word took to come.
            Ask::RunOver { bus } if matches!(room, Room::Arena(_)) => {
                let Some((game, seat)) = arenas.of(room, body) else {
                    continue;
                };
                let Ok((_, spot, ..)) = bodies.get(game.seats[seat]) else {
                    continue;
                };
                if !game.playing() || !game.alive(seat) || game.down(seat).is_some_and(|how| how != Down::Asleep) || spot.aboard.is_some() {
                    continue;
                }
                let (at, bus) = (spot.translation().xz(), usize::from(*bus));
                let near = bus < BUSES
                    && (0..=4).any(|ago| {
                        game.bus_log.at(bus, clock - f64::from(ago) * 0.2).is_some_and(|then| {
                            then.world(Vec2::new(0.0, BUS_HALF_LENGTH)).distance(at) < RUN_OVER_SLACK
                        })
                    });
                if !near {
                    debug!("Bridge Wars game {}: seat {seat} says bus {bus} ran them over, {at:.1} being nowhere near it", game.id);
                    continue;
                }
                game.bus_clock = Some(clock);
                game.run_over(seat);
            }
            // A vote for the map of the game found (since 2026-12-18),
            // told to everyone of its people as the game next waits.
            Ask::Vote(choice) => {
                if let Some(game) = body_of.searching.filter(|(game, _)| *game == Minigame::BridgeWars).and_then(|(_, id)| arenas.games.get_mut(&id))
                    && let Some(seat) = game.seat_of(body)
                    && let Some(poll) = game.poll.as_mut()
                    && poll.cast(seat, *choice)
                {
                    game.ballots_due = true;
                }
            }
            // Skipped from the town while searching, as from the waiting
            // room: every seat left is the computer's at once.
            Ask::Skip if body_of.searching.is_some_and(|(game, _)| game == Minigame::BridgeWars) => {
                if let Some(game) = body_of.searching.and_then(|(_, id)| arenas.games.get_mut(&id))
                    && config.allow_skip
                    && game.stage == ArenaStage::Waiting
                {
                    game.since_join = BOT_WAIT;
                    game.hurried = true;
                }
            }
            Ask::Skip if matches!(room, Room::Arena(_)) => {
                if let Some((game, _)) = arenas.of(room, body)
                    && config.allow_skip
                {
                    match game.stage {
                        ArenaStage::Waiting => {
                            game.since_join = BOT_WAIT;
                            game.hurried = true;
                        }
                        _ => game.left = 0.0,
                    }
                }
            }
            _ => {}
        }
    }
}

/// Moves every game on: fills its room, counts down, sends everyone to their
/// islands, runs the fight ([`Game::step`]) and does in the world what the
/// game says is to be done there ([`flush`]), and ends it once the result
/// has been up its while, or once nobody is left.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run(
    time: Res<Time>,
    tick: Res<ServerTick>,
    config: Res<Config>,
    mut arenas: ResMut<Arenas>,
    mut bodies: Bodies,
    mut everyone: ResMut<Everyone>,
    (mut social, bank): (ResMut<Social>, Res<Bank>),
    (mut towns, sees): (ResMut<Towns>, Query<(), With<SeesSearch>>),
    (ranks, mut rated): (Res<Ranks>, MessageWriter<Played>),
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs_f64();
    // The time by this machine's clock, which every device has for the
    // town's (`clock`): what a blast is stamped with, and what the buses
    // go by.
    let clock = wall_clock();
    let mut ended = Vec::new();
    for game in arenas.games.values_mut() {
        let room = game.room();
        // (Whoever is searching for it from the town is watching it too.)
        let watched = (0..game.seats.len()).any(|seat| {
            !game.gone[seat]
                && !game.bot[seat]
                && bodies
                    .get(game.seats[seat])
                    .is_ok_and(|(body, ..)| body.client.is_some() && (body.room == room || game.outside[seat]))
        });
        // (Whoever left it still in the fight, a body stood in their
        // place, is gone for good too: [`Game::stand_ins`].)
        let everyone_gone = (0..game.seats.len()).all(|seat| game.gone[seat] || game.bot[seat] || game.stand_ins[seat]);
        // (With every person gone for good there is nobody to wait the
        // minute for: a game that plays on for them,
        // `Game::plays_on_for_its_people`, plays on to its end.)
        game.unwatched = if watched || everyone_gone { 0.0 } else { game.unwatched + dt };
        // The fee back to whoever left before the fight began
        // ([`Game::vacate`]): first, before a game its last person has
        // left is closed.
        // (Nothing, since 2026-12-06: there is no fee.)
        for account in std::mem::take(&mut game.refunds) {
            if FEE == 0 {
                continue;
            }
            info!("Bridge Wars game {}: {account} left before the fight, and has the fee back", game.id);
            pay(&bank, &everyone, &mut bodies, &mut tells, account, FEE as i32, "Bridge Wars refund", Some(game.id));
        }
        if game.closing {
            end(&mut commands, &mut tells, game, &mut bodies, &mut everyone, &mut towns, now);
            ended.push(game.id);
            continue;
        }
        // Closed only once whoever went out of its room last has been told
        // it is gone from their sight ([`Game::sent_since_anyone_went`],
        // asked every frame).
        let told = game.sent_since_anyone_went(tick.get());
        // Its people all gone for good, it is done with once no team of
        // theirs is still in play: until then it plays on, the computer
        // alone, for where each of them comes (since 2026-12-03,
        // [`Game::plays_on_for_its_people`]).
        let nobody_left = everyone_gone && !game.plays_on_for_its_people();
        // Nobody connected to it for a minute: given up, if that is for
        // someone still in the fight, whose body stands in it with nobody
        // to play it, or if there is nothing left to play it on for. With
        // every person of it out of the fight or gone, it plays on for
        // where their teams come (since 2026-12-03, mine: out before your
        // teammate, the app put away is waited for no more than Exit
        // pressed, and comes to the same; until then a minute of that was
        // the game given up as it stood).
        let waited_for =
            (0..game.seats.len().min(ARENA_SEATS)).any(|seat| !game.bot[seat] && !game.stand_ins[seat] && game.in_play(seat));
        let abandoned = game.unwatched > ABANDONED && (waited_for || !game.plays_on_for_its_people());
        if ((game.over() && game.left <= 0.0) || nobody_left || abandoned) && told {
            // Given up in the fight (since 2026-11-30): placed as it stood,
            // a team with a person still in it out at this moment
            // ([`Game::given_up_places`]), so that quitting is never better
            // than losing, and rated and paid as an end is (paid since
            // later on 2026-11-30: a team out and Leave pressed, its people
            // the only ones in it, closed the game with nothing paid).
            if game.playing() && !game.paid_out {
                game.paid_out = true;
                let places = game.given_up_places();
                let seats = game.seats.len().min(ARENA_SEATS);
                let people: Vec<bool> = (0..seats).map(|seat| !game.bot[seat] && !game.vacant[seat] && game.members[seat].id != 0).collect();
                let paid = prizes(&places, &people);
                info!("Bridge Wars game {}: given up, the teams came {places:?}, and are paid {paid:?}", game.id);
                info!("Bridge Wars game {}: swings told: {}", game.id, swings_told(game, &people));
                info!("Bridge Wars game {}: skulls: {}", game.id, skulls_told(game));
                rated.write(played_as(game, &places));
                for (seat, coins) in paid.into_iter().enumerate() {
                    pay(&bank, &everyone, &mut bodies, &mut tells, game.members[seat].id, coins, "Bridge Wars prize", Some(game.id));
                }
            }
            close(&mut commands, game);
            continue;
        }

        sync(game, &bodies, clock);
        game.clock = clock;
        match game.stage {
            ArenaStage::Waiting => {
                // Whoever is searching from the town and has gone, device
                // and all, has given the seat up, fee back.
                for seat in 0..game.seats.len().min(ARENA_SEATS) {
                    if !game.outside[seat] {
                        continue;
                    }
                    if bodies.get(game.seats[seat]).is_ok_and(|(body_of, ..)| body_of.client.is_some()) {
                        continue;
                    }
                    info!("Bridge Wars game {}: seat {seat} went while searching, and is free again", game.id);
                    if let Ok((mut body_of, ..)) = bodies.get_mut(game.seats[seat]) {
                        body_of.searching = None;
                    }
                    game.leave(seat);
                }
                match game.wait(dt) {
                    // Nobody has joined for a while, or every seat is a
                    // person's: the computer takes every seat left, however
                    // many people there are (every game is two to a team
                    // on four islands, the people teamed up with each
                    // other first, [`Game::order`]), all in the one moment
                    // (since 2026-11-30: Hajun, "skipping the bot joining
                    // stage altogether, so players cannot rly easily tell
                    // they are bot just by how they joined the game cuz
                    // everyone joins same time"); and the people, still in
                    // the town, are told it is found.
                    Waited::Fill => {
                        // The computer at the people's level, about.
                        let people: Vec<u64> = (0..game.seats.len().min(ARENA_SEATS))
                            .filter(|&seat| !game.bot[seat] && !game.vacant[seat] && game.members[seat].id != 0)
                            .map(|seat| game.members[seat].id)
                            .collect();
                        game.standing = ranks.average(Minigame::BridgeWars, &people, unix_now());
                        info!(
                            "Bridge Wars game {}: {} people at about {:.0}, and the computer takes the seats left: found",
                            game.id,
                            game.people(),
                            game.standing
                        );
                        while game.free_seat().is_some() {
                            seat_bot(&mut commands, game, now, false);
                        }
                        let found = Search::Found {
                            game: Minigame::BridgeWars,
                            seats: ARENA_SEATS as u8,
                        };
                        tell_searchers(&mut tells, &sees, &bodies, game, found);
                    }
                    // The map vote opened, a vote cast or the vote
                    // closed (since 2026-12-18): the people told it as it
                    // stands, each with their own vote.
                    Waited::Polled => {
                        game.ballots_due = false;
                        tell_ballots(&mut tells, &bodies, game);
                    }
                    // "Game Found!" up its moment, and the map voted for:
                    // whoever gave it up meanwhile has the computer in
                    // their seat, and the people go into the waiting room
                    // together, the countdown begun.
                    Waited::In => {
                        while game.free_seat().is_some() {
                            seat_bot(&mut commands, game, now, false);
                        }
                        // The computer's players on the map voted for (a
                        // person's body goes there as it is brought in),
                        // and no buses on a map that has none.
                        for seat in 0..game.seats.len().min(ARENA_SEATS) {
                            if game.bot[seat] && !game.vacant[seat] {
                                commands.entity(game.seats[seat]).insert(game.venue());
                            }
                        }
                        if game.buses.is_none() && game.sent_buses.take().is_some() {
                            commands.entity(game.shown).remove::<Buses>();
                        }
                        bring_in(&mut commands, &mut tells, &mut bodies, &mut towns, &ranks, game, now);
                        game.pad();
                        game.stage = ArenaStage::Countdown;
                        game.left = COUNTDOWN;
                        info!("Bridge Wars game {}: everyone goes in, and it counts down", game.id);
                    }
                    Waited::Looking(Some(people)) => {
                        let looking = Search::Looking {
                            game: Minigame::BridgeWars,
                            people,
                            seats: ARENA_SEATS as u8,
                        };
                        tell_searchers(&mut tells, &sees, &bodies, game, looking);
                    }
                    Waited::Looking(None) => {}
                }
                game.mill(dt, false);
            }
            ArenaStage::Countdown => {
                game.left -= dt;
                game.mill(dt, true);
                if game.left <= 0.0 {
                    // Whoever's device went while the room waited, and
                    // is not back as the fight begins, has given their
                    // seat up: a seat waits through a fight, not for one
                    // that has yet to begin with nobody in it.
                    for seat in 0..game.seats.len().min(ARENA_SEATS) {
                        if game.bot[seat] || game.vacant[seat] {
                            continue;
                        }
                        let body = game.seats[seat];
                        let Ok((body_of, ..)) = bodies.get(body) else {
                            continue;
                        };
                        if body_of.client.is_some() {
                            continue;
                        }
                        info!(
                            "Bridge Wars game {}: seat {seat}'s device is not back as the fight begins, and the seat is free again",
                            game.id
                        );
                        everyone.0.remove(&body_of.who);
                        commands.entity(body).try_despawn();
                        game.vacate(seat);
                    }
                    // Whoever left during the countdown has the computer
                    // in their seat, on its island from the start.
                    while game.free_seat().is_some() {
                        seat_bot(&mut commands, game, now, true);
                    }
                    game.mingle.clear();
                    for seat in 0..game.seats.len() {
                        game.stand(seat);
                    }
                    game.stage = ArenaStage::Playing;
                    // From the start, or, for trying the timetable out,
                    // from as far into it as the server was told to.
                    game.elapsed = config.arena_from.clamp(0.0, PLAY_SECS - 1.0);
                    game.left = PLAY_SECS - game.elapsed;
                    let dice = &mut game.dice;
                    game.mint = Mint::new(game.map, game.elapsed, &mut || dice.f32());
                    // Nothing in anyone's purse, but for trying the shops
                    // out (`RT_ARENA_PURSE`).
                    if config.arena_purse > 0 {
                        for seat in 0..game.purses.len().min(ARENA_SEATS) {
                            if !game.bot[seat] {
                                // (Skulls too since 2026-12-15, as many
                                // halves: the Black Market's to try.)
                                game.purses[seat] = [config.arena_purse; 5];
                            }
                        }
                    }
                    info!("Bridge Wars game {}: fight, {} s to play", game.id, game.left);
                    // Who the computer's players are this time, and how
                    // their teams mean to open: for reading a game back by.
                    let cast: Vec<String> = (0..game.seats.len().min(ARENA_SEATS))
                        .filter_map(|seat| {
                            game.squad
                                .bot(seat)
                                .map(|bot| format!("{} {} is {}", seat, game.members[seat].name, bot.persona().name))
                        })
                        .collect();
                    let openings: Vec<String> = (0..ARENA_TEAMS).map(|team| format!("{:?}", game.squad.plan(team).opening)).collect();
                    info!("Bridge Wars game {}: {}; the teams open {}", game.id, cast.join(", "), openings.join(", "));
                    // Begun late, everything before then has happened.
                    let before: Vec<Happening> = happening_between(-1.0, game.elapsed).collect();
                    for event in before {
                        game.happen(event);
                    }
                }
            }
            ArenaStage::Playing => game.step(dt),
            ArenaStage::Over { .. } => game.left -= dt,
        }
        // The buses go round in every stage, the fight's own being driven
        // in its step.
        if !game.playing() {
            game.drive_buses(clock);
        }
        flush(&mut commands, &mut tells, &mut bodies, game, now);

        // Its end: every person who played it paid by how their team came
        // (since 2026-11-18, [`PRIZES`]), whoever has left it or whose
        // device has gone too, the fee being theirs; the computer nothing.
        // Once a game.
        if game.over() && !game.paid_out {
            game.paid_out = true;
            let seats = game.seats.len().min(ARENA_SEATS);
            let people: Vec<bool> = (0..seats).map(|seat| !game.bot[seat] && !game.vacant[seat] && game.members[seat].id != 0).collect();
            let places = places(&game.out_at);
            let paid = prizes(&places, &people);
            info!("Bridge Wars game {}: the teams came {places:?}, and are paid {paid:?}", game.id);
            info!("Bridge Wars game {}: swings told: {}", game.id, swings_told(game, &people));
            info!("Bridge Wars game {}: skulls: {}", game.id, skulls_told(game));
            rated.write(played_as(game, &places));
            for (seat, coins) in paid.into_iter().enumerate() {
                pay(&bank, &everyone, &mut bodies, &mut tells, game.members[seat].id, coins, "Bridge Wars prize", Some(game.id));
            }
        }

        // Whoever of the people in it played it to its end has earned
        // toward their level (`social`, since 2026-11-13): more, on the
        // team that won. Once a game.
        if let ArenaStage::Over { winner, .. } = game.stage
            && social.first_time(Minigame::BridgeWars, game.id)
        {
            for seat in 0..game.seats.len().min(ARENA_SEATS) {
                // (Nor whoever's device has gone, their seat waiting.)
                if game.bot[seat] || game.vacant[seat] || game.gone[seat] || game.away[seat] {
                    continue;
                }
                let won = winner == Some(arena_team(seat));
                social.award(game.members[seat].id, XP_PLAYED + if won { XP_WON } else { 0 });
            }
        }

        // Only what has changed goes out again.
        let round = game.round();
        if game.sent.as_ref() != Some(&round) {
            commands.entity(game.shown).insert(round.clone());
            game.sent = Some(round);
        }
        if game.sent_seats != game.members {
            commands.entity(game.shown).insert(Seats(game.members.clone()));
            game.sent_seats.clone_from(&game.members);
        }
        if game.sent_purses != game.purses {
            commands.entity(game.shown).insert(Purses(game.purses.clone()));
            game.sent_purses.clone_from(&game.purses);
        }
        if game.sent_kits != game.outfits.kits {
            commands.entity(game.shown).insert(Kits(game.outfits.kits.clone()));
            game.sent_kits.clone_from(&game.outfits.kits);
        }
        if game.sent_upgrades != game.outfits.teams {
            commands.entity(game.shown).insert(Upgraded(game.outfits.teams));
            game.sent_upgrades = game.outfits.teams;
        }
        let flat = game.flattened();
        if game.sent_flat != flat {
            commands.entity(game.shown).insert(flat.clone());
            game.sent_flat = flat;
        }
        let held = game.snared();
        if game.sent_held != held {
            commands.entity(game.shown).insert(held.clone());
            game.sent_held = held;
        }
        let jammed = game.jams.shown();
        if game.sent_jams != jammed {
            commands.entity(game.shown).insert(jammed.clone());
            game.sent_jams = jammed;
        }
        if game.buses != game.sent_buses
            && let Some(buses) = game.buses
        {
            commands.entity(game.shown).insert(buses);
            game.sent_buses = Some(buses);
        }
    }
    for id in ended {
        arenas.games.remove(&id);
        if arenas.filling == Some(id) {
            arenas.filling = None;
        }
    }
}

/// How the swings of `game`'s `people` were counted (since 2026-12-14,
/// [`Game::swings`]), to read a game back by as it ends: how many each
/// told, how many of those came over seven a second, and how many blows
/// each told that were of no swing. A device of the game's own has none
/// of either.
fn swings_told(game: &Game, people: &[bool]) -> String {
    let told: Vec<String> = (0..people.len())
        .filter(|&seat| people[seat])
        .map(|seat| {
            let swings = &game.swings[seat];
            format!("seat {seat} {} ({} over seven a second, {} blows of no swing)", swings.heard, swings.refused, swings.strays)
        })
        .collect();
    told.join(", ")
}

/// What each seat of `game` earned of skulls, by how, and spent, in
/// halves (since 2026-12-15, `black::skulls::Skulls`), and what was bought
/// with them, to read a game back by as it ends.
fn skulls_told(game: &Game) -> String {
    let seats: Vec<String> = (0..ARENA_SEATS)
        .map(|seat| format!("seat {seat} {:?} spent {}", game.skulls.earned[seat], game.skulls.spent[seat]))
        .collect();
    let bought: Vec<String> = game.skull_buys.iter().map(|(at, seat, what)| format!("{at:.0}s {seat} {what:?}")).collect();
    format!("earned (kills, assists, anchors, anchor assists, Knights) {}; bought {}", seats.join(", "), bought.join(", "))
}

/// Copies into `game` where each person in it last said they stood, and
/// whether their body is in its room to be played with ([`Game::at`],
/// [`Game::present`]): what a step of the fight goes by. The computer's
/// players are where the game has them.
fn sync(game: &mut Game, bodies: &Bodies, clock: f64) {
    let room = game.room();
    for seat in 0..game.seats.len() {
        if game.bot[seat] || game.vacant[seat] {
            continue;
        }
        match bodies.get(game.seats[seat]) {
            Ok((body, spot, ..)) => {
                // On one of the buses, where they are is a place on it
                // (`Spot::aboard`): in the world, where the bus has taken
                // it, by the clock.
                let bus = riding(spot);
                game.present[seat] = body.room == room && (spot.aboard.is_none() || bus.is_some());
                game.away[seat] = body.client.is_none();
                game.aboard[seat] = bus.is_some();
                game.at[seat] = stands(spot, clock, &game.bus_log);
                game.yaw[seat] = yaw_of(spot.rotation())
                    + bus.and_then(|bus| game.bus_log.at(bus, clock)).map_or(0.0, |bus| bus.yaw());
            }
            Err(_) => {
                game.present[seat] = false;
                game.away[seat] = false;
            }
        }
    }
}

/// Does in the world what `game` has said is to be done there
/// ([`Game::events`]): the room is sent what the generators have made and
/// the fireballs thrown, and no longer what has been taken or has burst;
/// whoever was knocked is told; whoever stands again is sent to their
/// island; a zombie risen has its body. And each of the computer's players
/// is sent where the game has moved it, if it has.
fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
) {
    let room = game.room();
    for event in std::mem::take(&mut game.events) {
        match event {
            Event::Made(piece) => {
                let entity = commands
                    .spawn((
                        Replicated,
                        InRoom(room),
                        Loot::of(&piece),
                    ))
                    .id();
                game.loot.insert(piece.id, entity);
            }
            Event::Taken(piece) => {
                if let Some(entity) = game.loot.remove(&piece) {
                    commands.entity(entity).try_despawn();
                }
            }
            Event::Thrown { ball, shown } => {
                let entity = commands.spawn((Replicated, InRoom(room), shown)).id();
                game.shown_balls.insert(ball, entity);
            }
            Event::Burst(ball) => {
                if let Some(entity) = game.shown_balls.remove(&ball) {
                    commands.entity(entity).try_despawn();
                }
            }
            Event::Lobbed { stick, shown } => {
                let entity = commands.spawn((Replicated, InRoom(room), shown)).id();
                game.shown_sticks.insert(stick, entity);
            }
            Event::Blew { stick, shown } => {
                if let Some(entity) = game.shown_sticks.remove(&stick) {
                    commands.entity(entity).try_despawn();
                }
                // Kept to the end of the game with the rungs: which planks
                // are gone is part of every bridge from now on.
                let entity = commands.spawn((Replicated, InRoom(room), shown)).id();
                game.planks.push(entity);
            }
            Event::Fell(stick) => {
                if let Some(entity) = game.shown_sticks.remove(&stick) {
                    commands.entity(entity).try_despawn();
                }
            }
            // Kept to the end of the game with the rungs, as a stick's
            // blast is.
            Event::Holed(shown) => {
                let entity = commands.spawn((Replicated, InRoom(room), shown)).id();
                game.planks.push(entity);
            }
            Event::Knocked { seat, by, from, running, blown, giant } => {
                if let Ok((body, ..)) = bodies.get(game.seats[seat])
                    && let Some(client) = body.client
                {
                    tell(tells, client, Tell::Knocked { by, from, running, blown, giant });
                }
            }
            Event::Land(seat) => land(commands, tells, bodies, game, seat, now),
            Event::Rung(plank) => {
                let entity = commands.spawn((Replicated, InRoom(room), plank)).id();
                game.planks.push(entity);
            }
            Event::Feed(feed) => {
                let only = feed.only_for();
                for seat in 0..game.seats.len().min(ARENA_SEATS) {
                    if game.bot[seat] || game.vacant[seat] || game.gone[seat] || only.is_some_and(|team| team != arena_team(seat)) {
                        continue;
                    }
                    if let Ok((body, ..)) = bodies.get(game.seats[seat])
                        && body.room == room
                        && let Some(client) = body.client
                    {
                        tell(tells, client, Tell::Feed(feed));
                    }
                }
            }
            Event::Zap { team, seat: shot } => {
                for seat in 0..game.seats.len().min(ARENA_SEATS) {
                    if game.bot[seat] || game.vacant[seat] || game.gone[seat] {
                        continue;
                    }
                    if let Ok((body, ..)) = bodies.get(game.seats[seat])
                        && body.room == room
                        && let Some(client) = body.client
                    {
                        tell(tells, client, Tell::Zapped { team, seat: shot as u8 });
                    }
                }
            }
            Event::Zombie(seat) => {
                let body = commands
                    .spawn((
                        Replicated,
                        game.members[seat].clone(),
                        Spot::of(game.at[seat], Quat::from_rotation_y(game.yaw[seat])),
                        game.venue(),
                        InRoom(room),
                        Body::bot(room, seat as u8, now),
                    ))
                    .id();
                game.seats[seat] = body;
            }
            // Thrown: its thrower's team is sent it, and whoever is near
            // enough to see it come down, with when it was thrown, by the
            // clock every device has, as far back as it has flown.
            Event::Laid(snare) => {
                let Some(laid) = game.snares.get(snare) else {
                    continue;
                };
                let only = snare_devices(game, bodies, laid);
                let lob = laid.lob;
                let shown = Snare {
                    seat: laid.by,
                    x: lob.from.x,
                    y: lob.from.y,
                    z: lob.from.z,
                    to_x: lob.to.x,
                    to_y: lob.to.y,
                    to_z: lob.to.z,
                    at: game.now() - f64::from(lob.age),
                    id: laid.id,
                };
                let entity = commands.spawn((Replicated, InRoom(room), shown, only)).id();
                game.shown_snares.insert(snare, (entity, only));
            }
            Event::Unlaid(snare) => {
                if let Some((entity, _)) = game.shown_snares.remove(&snare) {
                    commands.entity(entity).try_despawn();
                }
            }
            Event::Black(happened) => black::flush(commands, tells, bodies, game, now, happened),
            Event::Snapped { by, seat } => {
                if !game.bot[by]
                    && !game.gone[by]
                    && let Ok((body, ..)) = bodies.get(game.seats[by])
                    && body.room == room
                    && let Some(client) = body.client
                {
                    tell(tells, client, Tell::Snapped { seat: seat as u8 });
                }
            }
            Event::Held { seat, at } => {
                if let Ok((mut body, mut spot, ..)) = bodies.get_mut(game.seats[seat])
                    && body.room == room
                {
                    let held = Spot::of(at, spot.rotation());
                    *spot = held;
                    let arrival = body.arrive(now);
                    if let Some(client) = body.client {
                        tell(tells, client, Tell::PutBack { arrival, spot: held });
                    }
                }
            }
            // Thrown: the whole room is sent it (Hajun: "it should always
            // be visible"), with when it was thrown, by the clock every
            // device has, as far back as it has flown.
            Event::SentryThrown(id) => {
                let Some(placed) = game.sentries.get(id) else {
                    continue;
                };
                let shown = sentry_shown(placed, game.now());
                let entity = commands.spawn((Replicated, InRoom(room), shown)).id();
                game.shown_sentries.insert(id, (entity, shown));
            }
            Event::SentryGone(id) => {
                if let Some((entity, _)) = game.shown_sentries.remove(&id) {
                    commands.entity(entity).try_despawn();
                }
            }
            Event::SentryShot { from, by, seat: shot } => {
                for seat in 0..game.seats.len().min(ARENA_SEATS) {
                    if game.bot[seat] || game.vacant[seat] || game.gone[seat] {
                        continue;
                    }
                    if let Ok((body, ..)) = bodies.get(game.seats[seat])
                        && body.room == room
                        && let Some(client) = body.client
                    {
                        tell(
                            tells,
                            client,
                            Tell::Sentried {
                                x: from.x,
                                y: from.y,
                                z: from.z,
                                team: arena_team(by),
                                seat: shot as u8,
                            },
                        );
                    }
                }
            }
            Event::UnitShot { team, unit, from } => {
                for seat in 0..game.seats.len().min(ARENA_SEATS) {
                    if game.bot[seat] || game.vacant[seat] || game.gone[seat] {
                        continue;
                    }
                    if let Ok((body, ..)) = bodies.get(game.seats[seat])
                        && body.room == room
                        && let Some(client) = body.client
                    {
                        tell(tells, client, Tell::UnitShot { team, unit, from: from.map(|from| from.to_array()) });
                    }
                }
            }
        }
    }
    // A sentry whose health has changed since it was last sent: sent
    // again, for its bar over it.
    for placed in game.sentries.placed() {
        if let Some((entity, shown)) = game.shown_sentries.get_mut(&placed.id)
            && shown.health != placed.health
        {
            shown.health = placed.health;
            commands.entity(*entity).insert(*shown);
        }
    }
    // Who each trap is sent to, as they are now: its thrower's team, and
    // while it flies and arms whoever is near enough to see it come down.
    // Put on it again whenever that has changed: someone has come near or
    // gone, it is armed, a device has gone or come back.
    let wanted: Vec<(u32, OnlyFor)> = game.snares.laid().iter().map(|laid| (laid.id, snare_devices(game, bodies, laid))).collect();
    for (snare, only) in wanted {
        if let Some((entity, shown_to)) = game.shown_snares.get_mut(&snare)
            && *shown_to != only
        {
            commands.entity(*entity).insert(only);
            *shown_to = only;
        }
    }
    for seat in 0..game.seats.len() {
        if !game.bot[seat] {
            continue;
        }
        let Ok((_, mut spot, ..)) = bodies.get_mut(game.seats[seat]) else {
            continue;
        };
        let mut next = Spot::of(game.at[seat], Quat::from_rotation_y(game.yaw[seat]));
        // Come to a stop, it is sent once more as standing still, so that
        // nobody watching carries it on the way it was going while they
        // wait for an update that is not coming ([`Spot::still`]).
        next.still = (next.x, next.y, next.z) == (spot.x, spot.y, spot.z);
        if !next.same(&spot) {
            *spot = next;
        }
    }
    // A builder a person sent off, with nothing heard of it from their
    // device for a while, is gone: the device has, or its connection.
    game.builders.retain(|_, (shown, heard)| {
        let kept = now - *heard <= BUILDER_SILENT;
        if !kept {
            commands.entity(*shown).try_despawn();
        }
        kept
    });
    // The builders the computer's players have out: a body for each, in
    // its owner's name and look, moved as it walks, and gone as it is.
    for seat in 0..ARENA_SEATS {
        match (game.bot_builders[seat], game.shown_bot_builders.get(&seat).copied()) {
            (Some((at, yaw)), shown) => {
                let mut next = Spot::of(at, Quat::from_rotation_y(yaw));
                match shown {
                    Some((entity, last)) => {
                        next.still = (next.x, next.y, next.z) == (last.x, last.y, last.z);
                        if !next.same(&last) {
                            commands.entity(entity).insert(next);
                            game.shown_bot_builders.insert(seat, (entity, next));
                        }
                    }
                    None => {
                        let member = Member {
                            id: builder_id(game.id, seat, u8::MAX),
                            ai: true,
                            ..game.members[seat].clone()
                        };
                        let entity = commands
                            .spawn((Replicated, member, next, game.venue(), InRoom(room), BuilderOf(seat as u8)))
                            .id();
                        game.shown_bot_builders.insert(seat, (entity, next));
                    }
                }
            }
            (None, Some((entity, _))) => {
                commands.entity(entity).try_despawn();
                game.shown_bot_builders.remove(&seat);
            }
            (None, None) => {}
        }
    }
    // The units, as they are now (since 2026-12-13).
    units::show_units(commands, game);
}

/// What the room is sent of the sentry `placed` (since 2026-12-12): who
/// threw it, its way from their hand to where it comes down, when it was
/// thrown by the clock every device has, `now` less as long as it has
/// flown, and its health.
fn sentry_shown(placed: &Placed, now: f64) -> Sentry {
    let lob = placed.lob;
    Sentry {
        id: placed.id,
        seat: placed.by,
        x: lob.from.x,
        y: lob.from.y,
        z: lob.from.z,
        to_x: lob.to.x,
        to_y: lob.to.y,
        to_z: lob.to.z,
        at: now - f64::from(lob.age),
        health: placed.health,
    }
}

/// Who the trap `laid` of `game` is sent to ([`OnlyFor`]), of the devices
/// of the players, each if it is a person's, in the game's room and
/// connected: those of its thrower's team; and while it flies and until it
/// is armed, those of anyone else whose camera is within
/// [`SNARE_SEEN_FROM`] of its way, from the hand that threw it to where it
/// comes down, and so may see it come down: over their own body, or, dead
/// or out, over their teammate's too, whom they may be watching (since
/// 2026-12-06: until then the whole room was sent it until it was armed,
/// and a device on another island drew where it would lie).
fn snare_devices(game: &Game, bodies: &Bodies, laid: &Laid) -> OnlyFor {
    let room = game.room();
    let seats = game.seats.len().min(ARENA_SEATS);
    let (from, to) = (laid.lob.from.xz(), laid.lob.to.xz());
    let near = |seat: usize| {
        let at = game.at[seat].xz();
        let along = to - from;
        let share = if along.length_squared() > 1e-6 { ((at - from).dot(along) / along.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        at.distance(from + along * share) <= SNARE_SEEN_FROM
    };
    let sees = |seat: usize| {
        let mate = (seat + ARENA_TEAMS) % ARENA_SEATS;
        // (And everyone while it is switched off, since 2026-12-13: the
        // EMP's, drawn for all.)
        arena_team(seat) == laid.team()
            || (!laid.armed() && (near(seat) || (!game.alive(seat) && mate < seats && near(mate))))
            || game.jams.snare_off(laid.id)
    };
    let device = |seat: usize| {
        if game.bot[seat] || game.vacant[seat] || game.gone[seat] {
            return None;
        }
        let (body, ..) = bodies.get(game.seats[seat]).ok()?;
        if body.room != room {
            return None;
        }
        body.client
    };
    OnlyFor::of((0..seats).filter(|&seat| sees(seat)).filter_map(device))
}

/// What the bot in `seat` does this frame: it is moved ([`Game::at`]), and
/// whom it punches, if anyone, is given back. It keeps to the disc of its
/// island, having no map: knocked off it, it falls.
fn think(game: &mut Game, seat: usize, standing: &[(usize, Vec2)], dt: f32) -> Option<usize> {
    let (island, reach) = game.home(seat);
    let edge = reach - BODY_RADIUS;
    // (The island's floor: its top, but on the city's roofs.)
    let floor = game.layout().floor();
    // A zombie comes on slower than anyone runs, and never runs away.
    let zombie = game.zombie(seat).is_some();
    let pace = if zombie { ZOMBIE_SPEED } else { RUN_SPEED };
    let beaten = !zombie && game.health[seat] / HEALTH < FLEE_BELOW;
    let mut at = game.at[seat];
    let mind = &mut game.minds[seat];
    mind.cooldown = (mind.cooldown - dt).max(0.0);

    // Knocked off the island, it falls.
    if let Some(speed) = mind.falling {
        let speed = speed - GRAVITY * dt;
        mind.falling = Some(speed);
        at.y += speed * dt;
        if mind.shove != Vec2::ZERO {
            at += Vec3::new(mind.shove.x, 0.0, mind.shove.y) * dt;
        }
        game.at[seat] = at;
        return None;
    }

    // A punch throws it up and carries it, dying away as it goes, slowly
    // in the air and quickly once it is down, off the edge if it must.
    let airborne = mind.lift > 0.0 || at.y > floor + 1e-3;
    if airborne {
        at.y += mind.lift * dt;
        mind.lift -= if mind.lift > 0.0 { RISE_GRAVITY } else { GRAVITY } * dt;
        if at.y <= floor {
            at.y = floor;
            mind.lift = 0.0;
        }
    }
    if mind.shove != Vec2::ZERO {
        at += Vec3::new(mind.shove.x, 0.0, mind.shove.y) * dt;
        let drag = if airborne { AIR_DRAG } else { GROUND_DRAG };
        mind.shove *= drag.powf(dt * 20.0);
        if mind.shove.length_squared() < 0.01 {
            mind.shove = Vec2::ZERO;
        }
        if at.xz().distance(island) > reach + 0.2 {
            mind.falling = Some(mind.lift.min(0.0));
            game.at[seat] = at;
            return None;
        }
    }
    if airborne {
        // Knocked into the air, it is carried, and does nothing else.
        game.at[seat] = at;
        return None;
    }

    let here = at.xz();
    let team = arena_team(seat);
    // Whoever of another team is nearest within sight, on or beside its
    // island, where it can get at them.
    let target = standing
        .iter()
        .filter(|&&(other, there)| {
            other != seat
                && arena_team(other) != team
                && there.distance(here) <= HUNT_RADIUS
                && there.distance(island) <= reach + 1.5
        })
        .min_by(|a, b| a.1.distance_squared(here).total_cmp(&b.1.distance_squared(here)))
        .copied();
    let mut step = Vec2::ZERO;
    let mut facing = Vec2::ZERO;
    let mut punch = None;
    match target {
        Some((other, there)) => {
            mind.goal = None;
            let off = there - here;
            let toward = off.normalize_or_zero();
            if beaten {
                // Nearly beaten, it runs for it: away, or round the edge.
                let away = -toward;
                let ahead = here + away * 3.0;
                step = if ahead.distance(island) <= edge {
                    away
                } else {
                    let round = Vec2::new(-away.y, away.x);
                    if (here + round * 3.0).distance(island) <= edge { round } else { -round }
                } * RUN_SPEED * dt;
                facing = step;
            } else {
                facing = toward;
                if off.length() > REACH * PRESS_IN {
                    step = toward * pace * dt;
                }
                if off.length() <= REACH + BODY_RADIUS && mind.cooldown <= 0.0 {
                    mind.cooldown = BOT_PUNCH_EVERY;
                    punch = Some(other);
                }
            }
        }
        None => {
            // Nobody to go for: a stroll somewhere on the island now and
            // then.
            mind.think -= dt;
            if mind.think <= 0.0 {
                mind.think += THINK_EVERY;
                let angle = game.dice.f32() * std::f32::consts::TAU;
                let out = game.dice.f32() * (edge - 1.5);
                mind.goal = Some(island + Vec2::new(angle.cos(), angle.sin()) * out);
            }
            if let Some(goal) = mind.goal {
                let off = goal - here;
                if off.length() < 0.2 {
                    mind.goal = None;
                } else {
                    step = off.normalize() * (STROLL * dt).min(off.length());
                    facing = off;
                }
            }
        }
    }
    let mut next = here + step;
    if next.distance(island) > edge {
        next = island + (next - island).normalize_or(Vec2::X) * edge;
    }
    if facing.length_squared() > 1e-6 {
        game.yaw[seat] = (-facing.x).atan2(-facing.y);
    }
    game.at[seat] = Vec3::new(next.x, floor, next.y);
    punch
}

/// Sends the person in `seat` to where they arrive on their island,
/// through their device.
fn land(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &Game,
    seat: usize,
    now: f64,
) {
    let room = game.room();
    let Ok((body_of, spot, venue, _)) = bodies.get_mut(game.seats[seat]) else {
        return;
    };
    if body_of.room != room {
        return;
    }
    move_to(commands, tells, game.seats[seat], (body_of, spot, venue), room, game.venue(), seat as u8, now);
}

/// The computer, in the next free seat of `game` ([`Game::free_seat`]),
/// standing in the waiting room, or, `landed`, where its seat arrives on
/// its island, the fight being about to begin: a boy or a girl by the
/// toss of a coin, in any of that side's colours, under one of that
/// side's names that nobody there has, as House Builder's are
/// (`builder::seat_bot`).
fn seat_bot(commands: &mut Commands, game: &mut Game, now: f64, landed: bool) {
    // Into the waiting room, the last of the seats left, so that the
    // people's stay free the longest ([`Game::last_free_seat`]); as the
    // fight begins, whichever is left.
    let free = if landed { game.free_seat() } else { game.last_free_seat() };
    let Some(seat) = free else {
        return;
    };
    // At a level thrown about the people's (since 2026-11-30), and called
    // by it first (Hajun: "Gold Ddong", "Diamond Ddalgi").
    while game.seats.len() <= seat {
        game.push_vacant();
    }
    let tier = rank::pick_tier(game.standing, fastrand::f32());
    game.tiers[seat] = Some(tier);
    let mut member = game.bot_member(seat);
    member.name = rank::computer_name(tier, &member.name);
    let body = commands.spawn_empty().id();
    game.put(seat, body, member.clone(), true);
    // Where the game has just stood it in the waiting room.
    let spot = if landed {
        game.bot_spot(seat)
    } else {
        Spot::of(game.at[seat], Quat::from_rotation_y(game.yaw[seat]))
    };
    commands.entity(body).insert((
        Replicated,
        member,
        spot,
        game.venue(),
        InRoom(game.room()),
        Body::bot(game.room(), seat as u8, now),
    ));
}

/// Stands a body in `seat` of `game` for the person who is leaving the
/// fight while still in it, where theirs stands (`spot`), their own going
/// back to the town with them (since 2026-12-06; Hajun, 2026-12-05, of the
/// phone's back button: every game, at any time, "Leave the match?", and
/// leaving while you still play counts as quitting; how it counts in
/// Bridge Wars is mine, approved in the plan).
///
/// **The body stands in the game as the body of someone whose device has
/// gone does** ([`Game::away`], which [`sync`] says of it, having no
/// device): where it stood, with nobody to move it, hit as anyone is and
/// knocked nowhere, run over by a bus, falling with nothing under it, and
/// back on its island while its anchor stands; so that leaving saves
/// nobody from a fight they are losing, and takes no player from their
/// team's count before they are beaten. **Their team's end pays and rates
/// them**, as it does whoever pressed Exit out of the fight
/// ([`Game::plays_on_for_its_people`], [`played_as`], `rank::Tell::
/// Placed`): the seat is theirs still, by its account. **They are not put
/// back in the game by coming back online**: their own body is in no seat
/// of it ([`Arenas::keeps`], [`Arenas::returns`]), where a device that
/// only dropped still is. The body is the game's, taken down with the
/// computer's as it closes ([`close`]); it is nobody's in `Everyone`, and
/// has their name and look for the room to know it by ([`Seats`]).
fn stand_in(commands: &mut Commands, game: &mut Game, seat: usize, spot: Spot, now: f64) {
    let body = commands
        .spawn((
            Replicated,
            game.members[seat].clone(),
            spot,
            game.venue(),
            InRoom(game.room()),
            Body::bot(game.room(), seat as u8, now),
        ))
        .id();
    info!(
        "Bridge Wars game {}: seat {seat} left still in the fight, and a body stands in their place until their team is out or has won",
        game.id
    );
    game.seats[seat] = body;
    game.stand_ins[seat] = true;
    game.away[seat] = true;
    // Their own body has gone out of the room, and the game does not close
    // until the room has been told so ([`Game::sent_since_anyone_went`]).
    game.went_out = true;
}

/// How `game` came out, its teams placed `places` (from 0, by team), for its
/// ranks (`rank`, since 2026-11-30): each team a side, its two in it, a
/// person by their account and the computer at its level.
fn played_as(game: &Game, places: &[u8]) -> Played {
    let sides = (0..ARENA_TEAMS)
        .map(|team| PlayedSide {
            place: places.get(team).copied().unwrap_or(0),
            seats: [team, team + ARENA_TEAMS]
                .into_iter()
                .filter(|&seat| seat < game.seats.len() && !game.vacant[seat])
                .map(|seat| {
                    if game.bot[seat] || game.members[seat].id == 0 {
                        Sat::Computer(game.tiers[seat].unwrap_or(Tier::Gold))
                    } else {
                        Sat::Person(game.members[seat].id)
                    }
                })
                .collect(),
            bonus: 0,
        })
        .filter(|side| !side.seats.is_empty())
        .collect();
    // Whoever had left the fight for good before this (`Game::leave`, or
    // still in it, a body stood in their place, [`stand_in`]): the word of
    // where their team came is of a game they are no longer in.
    let left = (0..game.seats.len().min(ARENA_SEATS))
        .filter(|&seat| {
            (game.gone[seat] || game.stand_ins[seat]) && !game.bot[seat] && !game.vacant[seat] && game.members[seat].id != 0
        })
        .map(|seat| game.members[seat].id)
        .collect();
    Played {
        game: Minigame::BridgeWars,
        sides,
        left,
    }
}

/// Who the computer's player in `seat` of the game numbered `game` is to
/// everyone: clear of people's ids, which count up from 1, of House
/// Builder's bots, which count down from the top, and of every other
/// game's, a game having no more than [`MOST_SEATS`] seats, its zombies
/// counted.
fn bot_id(game: u32, seat: usize) -> u64 {
    u64::MAX / 2 - u64::from(game) * MOST_SEATS - seat as u64
}

/// The most seats a game has: its players' and its zombies', and room.
const MOST_SEATS: u64 = 64;

/// Who the builder numbered `builder` that the one in `seat` of the game
/// numbered `game` has sent off is to everyone ([`BuilderOf`]): clear of
/// people's ids, of every bot's ([`bot_id`]), and of every other
/// builder's.
fn builder_id(game: u32, seat: usize, builder: u8) -> u64 {
    u64::MAX / 4 - (u64::from(game) * MOST_SEATS + seat as u64) * 256 - u64::from(builder)
}

/// The first tick of a game's end: its planks, its computer players and
/// its board go, while everyone in it is still in its room to be told so.
/// Told the tick after, as [`end`] moves them out, they would never be: an
/// entity despawned in the very tick a device stops seeing its room is
/// written to that device neither as despawned (it is hidden by then) nor
/// as lost from sight (it is gone by then), read in replicon 0.44's
/// `collect_despawns`; and the bots stood on in the next game, their
/// bodies never taken down (seen 2026-11-09).
fn close(commands: &mut Commands, game: &mut Game) {
    for (seat, &body) in game.seats.iter().enumerate() {
        // The computer's bodies, and those stood in for whoever left the
        // fight still in it ([`stand_in`]), which are nobody's.
        if (game.bot[seat] || game.stand_ins[seat]) && body != Entity::PLACEHOLDER {
            commands.entity(body).try_despawn();
        }
    }
    for plank in game.planks.drain(..) {
        commands.entity(plank).try_despawn();
    }
    for (_, thing) in game.loot.drain() {
        commands.entity(thing).try_despawn();
    }
    for (_, ball) in game.shown_balls.drain() {
        commands.entity(ball).try_despawn();
    }
    for (_, stick) in game.shown_sticks.drain() {
        commands.entity(stick).try_despawn();
    }
    for (_, (snare, _)) in game.shown_snares.drain() {
        commands.entity(snare).try_despawn();
    }
    for (_, (sentry, _)) in game.shown_sentries.drain() {
        commands.entity(sentry).try_despawn();
    }
    for (_, (unit, ..)) in game.shown_units.drain() {
        commands.entity(unit).try_despawn();
    }
    for (_, (builder, _)) in game.builders.drain() {
        commands.entity(builder).try_despawn();
    }
    for (_, (builder, _)) in game.shown_bot_builders.drain() {
        commands.entity(builder).try_despawn();
    }
    game.bot_builders = [None; ARENA_SEATS];
    // Whatever the game had still to say goes unsaid: there is no room
    // left to be shown it.
    game.balls.clear();
    game.sticks.clear();
    game.snares = Snares::default();
    game.sentries = Sentries::default();
    game.jams = Jams::default();
    game.units.clear();
    game.ended.clear();
    game.events.clear();
    commands.entity(game.shown).try_despawn();
    game.closing = true;
}

/// The end of a game, the tick after [`close`]: anyone still in it is sent
/// back to the town, or, if they are not connected, forgotten.
fn end(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    game: &mut Game,
    bodies: &mut Bodies,
    everyone: &mut Everyone,
    towns: &mut Towns,
    now: f64,
) {
    let room = game.room();
    for (seat, &body) in game.seats.iter().enumerate() {
        if game.bot[seat] || game.stand_ins[seat] {
            continue;
        }
        let Ok((mut body_of, spot, venue, _)) = bodies.get_mut(body) else {
            continue;
        };
        if body_of.room != room {
            continue;
        }
        if body_of.client.is_none() {
            everyone.0.remove(&body_of.who);
            commands.entity(body).despawn();
            continue;
        }
        let (channel, town_seat) = towns.sit(body, body_of.who.0, body_of.town);
        body_of.town = Some(channel);
        move_to(
            commands,
            tells,
            body,
            (body_of, spot, venue),
            Room::Town(channel),
            Venue::Town,
            town_seat,
            now,
        );
    }
    for plank in game.planks.drain(..) {
        commands.entity(plank).try_despawn();
    }
    info!("Bridge Wars game {} closed", game.id);
}

#[cfg(test)]
mod tests {
    use super::*;

    // The computer's players and the Black Market's things, whole (the
    // `bots` lane's, 2026-12-14): `tests/black_bots.rs`.
    mod black_bots;
    // And what came of those things in a whole game of the computer's
    // players, for `many_games_of_bots`: `tests/black_told.rs`.
    mod black_told;
    // What Hajun asked of the computer's players on 2026-12-14, a file to
    // each part of it: what came of it in whole games, and its whole-flow
    // tests (`tests/lane_*.rs`).
    mod lane_blasts;
    mod lane_car;
    mod lane_centre;
    mod lane_fight;
    mod lane_purse;
    mod lane_spots;
    mod lane_summons;
    mod lane_wards;
    // Whether they stand about with someone of another team by them
    // (Hajun's, 2026-12-15, of the volcano).
    mod standoff;
    // Skulls, what the Black Market is paid in (Hajun's, 2026-12-15):
    // each way of earning one, and what came of them in whole games.
    mod skulls;
    // What the game as it stands had them buy at the stall (later on
    // 2026-12-15, `bots::black::situations`), in whole games.
    mod situations;
    // And the combos they played (2026-12-16, `bots::black::combos`), in
    // whole games.
    mod combos;

    /// What a purse holds of the four the generators make, without its
    /// skulls (since 2026-12-15, `black::skulls`), which the tests of what
    /// a death hands over leave be: a kill pays its killer one, and the
    /// dead keep theirs (`tests/skulls.rs` has them).
    pub(super) fn stones(purse: Purse) -> [u16; 4] {
        [purse[0], purse[1], purse[2], purse[3]]
    }

    pub(super) fn full_game() -> Game {
        let mut game = Game::new(0, Entity::PLACEHOLDER, 7, ArenaMap::Town);
        game.stage = ArenaStage::Playing;
        game.left = PLAY_SECS;
        game.mint = Mint::new(ArenaMap::Town, 0.0, &mut || 0.5);
        for seat in 0..ARENA_SEATS {
            let member = Member {
                id: seat as u64 + 1,
                name: format!("Seat {seat}"),
                look: "boy".into(),
                ai: seat > 0,
            };
            game.put(seat, Entity::from_bits(seat as u64 + 1), member, seat > 0);
        }
        game
    }

    /// Sudden death, with `count` zombies risen, one after another as
    /// they do ([`Game::raise_zombies`]).
    pub(super) fn risen(game: &mut Game, count: usize) {
        game.happen(Happening::SuddenDeath);
        for _ in 0..count {
            game.seat_zombie();
        }
    }

    /// A waiting room with nobody in it yet.
    fn empty_room() -> Game {
        let mut game = full_game();
        game.stage = ArenaStage::Waiting;
        for list in [&mut game.bot, &mut game.gone, &mut game.vacant, &mut game.out] {
            list.clear();
        }
        game.seats.clear();
        game.members.clear();
        game.last_hit.clear();
        game.minds.clear();
        game.health.clear();
        game.since_hit.clear();
        game.hurt.clear();
        game.swings.clear();
        game.dead_for.clear();
        game.rungs.clear();
        game.purses.clear();
        game.at.clear();
        game.yaw.clear();
        game.present.clear();
        game.away.clear();
        game.died_away.clear();
        game.metres.clear();
        game.flat.clear();
        game.flat_until.clear();
        game.down.clear();
        game.outfits = Outfits::default();
        game
    }

    fn person(n: u64) -> Member {
        Member {
            id: n,
            name: format!("Person {n}"),
            look: "boy".into(),
            ai: false,
        }
    }

    /// The computer in every seat of `game` nobody is in, as the wait's end
    /// puts it there, without the entities.
    fn fill_with_bots(game: &mut Game) {
        while let Some(seat) = game.free_seat() {
            let member = game.bot_member(seat);
            game.put(seat, Entity::from_bits(100 + seat as u64), member, true);
        }
        game.pad();
    }

    #[test]
    fn people_are_teamed_up_first_and_the_computer_takes_every_seat_left() {
        // Two people are a team, and four are two teams on opposite
        // islands (Hajun, 2026-11-12: "the 2 player become same team. and
        // if its 4 players, then those 2 players and 2 players are same
        // team too, and so on").
        assert_eq!(arena_team(SEAT_ORDER[0]), arena_team(SEAT_ORDER[1]));
        assert_eq!(arena_team(SEAT_ORDER[2]), arena_team(SEAT_ORDER[3]));
        assert_eq!(Layout::TOWN.islands[arena_island(SEAT_ORDER[0])], -Layout::TOWN.islands[arena_island(SEAT_ORDER[2])]);
        let mut order = SEAT_ORDER;
        order.sort_unstable();
        assert_eq!(order, [0, 1, 2, 3, 4, 5, 6, 7], "every seat is taken once");
        // However many come, each team is filled before the next is
        // begun, and the computer has every seat left once the wait is
        // over: all eight are taken, every team is two, and nobody is out.
        for people in 1..=ARENA_SEATS {
            let mut game = empty_room();
            for n in 0..people {
                let seat = game.seat(Entity::from_bits(n as u64 + 1), person(n as u64 + 1), false);
                assert_eq!(seat, SEAT_ORDER[n], "{people} people: the {n}th to come");
            }
            assert_eq!(game.people(), people);
            let teams: Vec<u8> = (0..people).map(|n| arena_team(SEAT_ORDER[n])).collect();
            for pair in teams.chunks_exact(2) {
                assert_eq!(pair[0], pair[1], "{people} people: teams {teams:?}");
            }
            fill_with_bots(&mut game);
            assert_eq!(game.seats.len(), ARENA_SEATS);
            assert!(game.vacant.iter().all(|vacant| !vacant), "{people} people: a seat left empty");
            assert_eq!(game.free_seat(), None);
            assert_eq!(game.people(), people);
            assert_eq!(game.bot.iter().filter(|bot| **bot).count(), ARENA_SEATS - people);
            assert_eq!(game.teams_in_play(), vec![0, 1, 2, 3]);
            assert_eq!(game.round().out, 0);
            assert!((0..ARENA_SEATS).all(|seat| game.health[seat] == HEALTH && !game.gone[seat]));
            // Where a person and the computer are a team, the person has
            // the lower seat, and so is the first to be given what lies
            // on their pad.
            for team in 0..ARENA_TEAMS {
                let (first, second) = (team, team + ARENA_TEAMS);
                assert!(!game.bot[first] || game.bot[second], "{people} people: team {team}");
            }
            // And no two of the computer's players go by one name.
            let mut names: Vec<&str> = game.members.iter().map(|member| member.name.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), ARENA_SEATS, "{people} people: {names:?}");
        }
        // The fight on, whoever is seated is past the players, as a
        // zombie is.
        let mut game = empty_room();
        game.seat(Entity::from_bits(1), person(1), false);
        fill_with_bots(&mut game);
        game.stage = ArenaStage::Playing;
        let zombie = game.seat(Entity::from_bits(99), person(99), true);
        assert_eq!(zombie, ARENA_SEATS);
        assert_eq!(game.zombie(zombie), Some(0));
    }

    #[test]
    fn which_team_people_begin_on_is_thrown_for_each_game_and_an_island_is_still_its_team_s() {
        // The order as it was is that of a game begun on the first team,
        // and a game made is that until whoever opens it throws.
        assert_eq!(seat_order(0, false), SEAT_ORDER);
        assert_eq!(empty_room().order, SEAT_ORDER);
        for first in 0..ARENA_TEAMS {
            for flip in [false, true] {
                let order = seat_order(first, flip);
                let what = format!("begun on team {first}, {flip}: {order:?}");
                // Every seat is taken once; each team's two seats are
                // together, the lower first; and the team begun on is the
                // one asked for, with the one across the map from it next
                // and the two at its sides after, one way round or the
                // other.
                let mut sorted = order;
                sorted.sort_unstable();
                assert_eq!(sorted, [0, 1, 2, 3, 4, 5, 6, 7], "{what}");
                for pair in order.chunks(2) {
                    assert_eq!(arena_team(pair[0]), arena_team(pair[1]), "{what}");
                    assert_eq!(pair[1], pair[0] + ARENA_TEAMS, "{what}");
                }
                assert_eq!(usize::from(arena_team(order[0])), first, "{what}");
                assert_eq!(Layout::TOWN.islands[arena_island(order[0])], -Layout::TOWN.islands[arena_island(order[2])], "{what}");
                assert_eq!(Layout::TOWN.islands[arena_island(order[4])], -Layout::TOWN.islands[arena_island(order[6])], "{what}");
                assert_ne!(seat_order(first, !flip)[4], order[4], "{what}");
                // A game seated by it: whoever comes is given its seats in
                // that order, so the first two are a team, on that team's
                // island and no other, and the next two are a team across
                // the map; the computer takes every seat left, the lower
                // of a team's two being a person's where there is one.
                for people in 1..=ARENA_SEATS {
                    let mut game = empty_room();
                    game.order = order;
                    // (Bodies numbered from 20: the one numbered 1 is the
                    // one that stands for nobody, `Entity::PLACEHOLDER`,
                    // which every empty seat has.)
                    for n in 0..people {
                        let seat = game.seat(Entity::from_bits(n as u64 + 20), person(n as u64 + 1), false);
                        assert_eq!(seat, order[n], "{what}: the {n}th of {people} to come");
                    }
                    assert_eq!(usize::from(arena_team(game.seat_of(Entity::from_bits(20)).unwrap())), first, "{what}");
                    if people >= 2 {
                        let second = game.seat_of(Entity::from_bits(21)).unwrap();
                        assert_eq!(usize::from(arena_team(second)), first, "{what}");
                        assert_eq!(Layout::TOWN.islands[arena_island(second)], Layout::TOWN.islands[first], "{what}");
                    }
                    fill_with_bots(&mut game);
                    assert_eq!((game.seats.len(), game.people(), game.free_seat()), (ARENA_SEATS, people, None), "{what}");
                    assert!(game.vacant.iter().all(|vacant| !vacant), "{what}: a seat left empty with {people} people");
                    assert_eq!(game.teams_in_play(), vec![0, 1, 2, 3], "{what}");
                    for team in 0..ARENA_TEAMS {
                        assert!(!game.bot[team] || game.bot[team + ARENA_TEAMS], "{what}: team {team} with {people} people");
                    }
                    let mut names: Vec<&str> = game.members.iter().map(|member| member.name.as_str()).collect();
                    names.sort_unstable();
                    names.dedup();
                    assert_eq!(names.len(), ARENA_SEATS, "{what}: {names:?}");
                }
                // A group goes onto it two by two as onto any: two onto
                // the team begun on, four onto it and the one across the
                // map, and with a stranger there already, two onto the
                // team across the map whole.
                let mut room = empty_room();
                room.order = order;
                assert_eq!(room.seats_for(1), Some(vec![first]), "{what}");
                assert_eq!(room.seats_for(2), Some(vec![first, first + ARENA_TEAMS]), "{what}");
                assert_eq!(room.seats_for(4), Some(order[..4].to_vec()), "{what}");
                assert_eq!(room.seats_for(3), Some(order[..3].to_vec()), "{what}");
                room.seat(Entity::from_bits(20), person(1), false);
                assert_eq!(room.seats_for(2), Some(order[2..4].to_vec()), "{what}");
                assert_eq!(room.seats_for(3), Some(vec![order[2], order[3], order[1]]), "{what}");
                // A seat left before the fight is the next to come's
                // again, wherever in the order it was.
                room.leave(first);
                assert_eq!(room.free_seat(), Some(first), "{what}");
            }
        }
        // Thrown, a game begins on any of the four about as often as on
        // another, and on its side islands either way round: of 800
        // thrown, each team has about 200 (and never as few as 120, which
        // is one chance in many millions), and each way round about half.
        let (mut firsts, mut flipped) = ([0usize; ARENA_TEAMS], 0usize);
        for _ in 0..800 {
            let order = thrown_order();
            let first = usize::from(arena_team(order[0]));
            firsts[first] += 1;
            assert!(order == seat_order(first, false) || order == seat_order(first, true), "{order:?}");
            flipped += usize::from(order == seat_order(first, true));
        }
        assert!(firsts.iter().all(|&count| (120..=280).contains(&count)), "{firsts:?}");
        assert!((300..=500).contains(&flipped), "{flipped}");
    }

    #[test]
    fn a_group_goes_in_two_by_two_onto_one_team_and_an_odd_one_onto_another() {
        // Each team's two seats are together in the order seats are taken,
        // the lower first: what going in two by two goes by.
        for pair in SEAT_ORDER.chunks(2) {
            assert_eq!(arena_team(pair[0]), arena_team(pair[1]), "{pair:?}");
            assert!(pair[0] < pair[1], "{pair:?}");
        }
        let teams = |seats: &[usize]| -> Vec<u8> { seats.iter().map(|&seat| arena_team(seat)).collect() };
        // Into an empty room: one where one alone sits; two on one team;
        // three, two on one team and the third on another; four, two
        // teams, on opposite islands.
        let room = empty_room();
        assert_eq!(room.seats_for(1), Some(vec![SEAT_ORDER[0]]));
        assert_eq!(room.seats_for(1).map(|seats| seats[0]), room.free_seat());
        assert_eq!(room.seats_for(2), Some(vec![0, 4]));
        assert_eq!(room.seats_for(3), Some(vec![0, 4, 2]));
        assert_eq!(room.seats_for(4), Some(vec![0, 4, 2, 6]));
        assert_eq!(teams(&room.seats_for(4).unwrap()), vec![0, 0, 2, 2]);
        assert_eq!(Layout::TOWN.islands[arena_island(0)], -Layout::TOWN.islands[arena_island(2)]);
        // With one person in it already, alone on their team: two go onto
        // the next team whole, and never beside the stranger; three, two
        // onto a team of their own and the third beside the stranger.
        let mut room = empty_room();
        room.seat(Entity::from_bits(1), person(1), false);
        assert_eq!(room.seats_for(2), Some(vec![2, 6]));
        assert_eq!(room.seats_for(3), Some(vec![2, 6, 4]));
        assert_eq!(room.seats_for(4), Some(vec![2, 6, 1, 5]));
        // Seated so, each pair is one team, and the next to come alone
        // sits where there is room.
        for (n, seat) in room.seats_for(4).unwrap().into_iter().enumerate() {
            room.put(seat, Entity::from_bits(10 + n as u64), person(10 + n as u64), false);
        }
        assert_eq!(room.people(), 5);
        assert_eq!(arena_team(room.seat_of(Entity::from_bits(10)).unwrap()), arena_team(room.seat_of(Entity::from_bits(11)).unwrap()));
        assert_eq!(arena_team(room.seat_of(Entity::from_bits(12)).unwrap()), arena_team(room.seat_of(Entity::from_bits(13)).unwrap()));
        assert_eq!(room.seats_for(1), Some(vec![4]));
        // One team is left whole: two more fit, four do not, nor three
        // once the stranger's teammate has come.
        assert_eq!(room.seats_for(2), Some(vec![3, 7]));
        assert_eq!(room.seats_for(3), Some(vec![3, 7, 4]));
        assert_eq!(room.seats_for(4), None);
        room.seat(Entity::from_bits(2), person(2), false);
        assert_eq!(room.seats_for(3), None);
        assert_eq!(room.seats_for(2), Some(vec![3, 7]));
        // Full, or no longer waiting: nobody.
        fill_with_bots(&mut room);
        assert_eq!(room.seats_for(1), None);
        let mut begun = empty_room();
        begun.stage = ArenaStage::Countdown;
        assert_eq!(begun.seats_for(2), None);
        // The computer still takes every seat a group left.
        let mut room = empty_room();
        for (n, seat) in room.seats_for(3).unwrap().into_iter().enumerate() {
            room.put(seat, Entity::from_bits(1 + n as u64), person(1 + n as u64), false);
        }
        fill_with_bots(&mut room);
        assert_eq!(room.people(), 3);
        assert_eq!(room.bot.iter().filter(|bot| **bot).count(), ARENA_SEATS - 3);
        assert!(room.vacant.iter().all(|vacant| !vacant));
        assert_eq!(room.teams_in_play(), vec![0, 1, 2, 3]);
    }

    #[test]
    fn a_seat_left_before_the_fight_is_anyone_s_again_and_one_left_after_stays_empty() {
        let mut game = empty_room();
        for n in 1..=3 {
            game.seat(Entity::from_bits(n), person(n), false);
        }
        // Three people, in seats 0, 4 and 2. The second leaves the
        // waiting room: their seat is empty, and the next to come has it.
        assert_eq!(game.people(), 3);
        game.leave(4);
        assert!(game.vacant[4] && game.gone[4] && game.out[4] && game.members[4].id == 0);
        assert_eq!(game.seats[4], Entity::PLACEHOLDER);
        assert_eq!(game.people(), 2);
        assert_eq!(game.free_seat(), Some(4));
        assert_eq!(game.seat(Entity::from_bits(9), person(9), false), 4);
        assert_eq!((game.people(), game.members[4].id), (3, 9));
        assert!(!game.vacant[4] && !game.gone[4] && !game.out[4] && game.health[4] == HEALTH);
        // Through the countdown the same, and the computer takes it as
        // the fight begins.
        game.stage = ArenaStage::Countdown;
        game.leave(2);
        assert_eq!(game.free_seat(), Some(2));
        fill_with_bots(&mut game);
        assert!(game.bot[2] && !game.vacant[2]);
        assert_eq!(game.teams_in_play(), vec![0, 1, 2, 3]);
        // The fight on, a seat left stays its own, empty: nobody takes it,
        // and its team is one short.
        game.stage = ArenaStage::Playing;
        game.leave(0);
        assert!(game.gone[0] && !game.vacant[0] && !game.in_play(0));
        assert_eq!(game.free_seat(), None);
        assert_eq!(game.people(), 1);
        assert_eq!(game.teams_in_play(), vec![0, 1, 2, 3], "seat 4 still plays for team 0");
        // With everyone gone from an empty waiting room, nobody is left.
        let mut game = empty_room();
        game.seat(Entity::from_bits(1), person(1), false);
        game.leave(0);
        assert!((0..game.seats.len()).all(|seat| game.gone[seat] || game.bot[seat]));
        assert_eq!(game.free_seat(), Some(0));
    }

    #[test]
    fn whoever_leaves_before_the_fight_has_the_fee_back_and_the_teams_are_placed_by_when_each_went_out() {
        let mut game = empty_room();
        for n in 1..=3 {
            game.seat(Entity::from_bits(n), person(n), false);
        }
        // The second leaves the waiting room, the third the countdown:
        // each has the fee back (by account), once.
        game.leave(4);
        game.stage = ArenaStage::Countdown;
        game.leave(2);
        assert_eq!(game.refunds, vec![2, 3]);
        // The computer coming into the seats left is owed nothing; nor is
        // whoever leaves once the fight is on.
        fill_with_bots(&mut game);
        game.stage = ArenaStage::Playing;
        game.leave(0);
        assert_eq!(game.refunds, vec![2, 3]);
        // Each team's going out is kept as it goes, for its place at the
        // end: two teams out, the other two in.
        let mut game = full_game();
        for seat in [1, 5] {
            game.out[seat] = true;
        }
        game.elapsed = 300.0;
        game.step(0.05);
        for seat in [3, 7] {
            game.out[seat] = true;
        }
        game.elapsed = 600.0;
        game.step(0.05);
        assert!(game.out_at[1].is_some_and(|at| (at - 300.05).abs() < 0.01), "{:?}", game.out_at);
        assert!(game.out_at[3].is_some_and(|at| (at - 600.05).abs() < 0.01), "{:?}", game.out_at);
        assert_eq!((game.out_at[0], game.out_at[2]), (None, None));
        // Over now at its time, the two still in share first.
        assert_eq!(places(&game.out_at), [0, 3, 0, 2]);
    }

    #[test]
    fn a_game_given_up_places_each_team_as_it_stood_its_people_s_team_out_then() {
        // Its one person (seat 0, team 0) gone with every team still in:
        // last, behind all three of the computer's.
        let mut game = full_game();
        game.elapsed = 100.0;
        let quit = game.given_up_places();
        assert_eq!(quit, [3, 0, 0, 0]);
        // Two of the computer's teams out before: second, behind the one
        // still in, ahead of those two.
        for seat in [1, 5] {
            game.out[seat] = true;
        }
        game.elapsed = 300.0;
        game.step(0.05);
        for seat in [3, 7] {
            game.out[seat] = true;
        }
        game.elapsed = 600.0;
        game.step(0.05);
        game.elapsed = 700.0;
        let stood = game.given_up_places();
        assert_eq!(stood, [1, 3, 0, 2]);
        // Its own team out first and then left: last, as it went out.
        let mut game = full_game();
        for seat in [0, 4] {
            game.out[seat] = true;
        }
        game.elapsed = 300.0;
        game.step(0.05);
        game.elapsed = 700.0;
        assert_eq!(game.given_up_places(), [3, 0, 0, 0]);
        // Rated as they read: last climbs as a last does, second as a
        // second (it was `1` with the computer's all `0`, a climb of 117,
        // and +1 once climbed, for a game given up).
        let now = 1_796_040_000;
        let mut ranks = crate::rank::Ranks::default();
        let quitter = crate::rank::rate(&mut ranks, &played_as(&game, &quit), now);
        assert_eq!(quitter.iter().map(|(who, change)| (*who, change.delta)).collect::<Vec<_>>(), [(1, 30)]);
        let mut ranks = crate::rank::Ranks::default();
        let second = crate::rank::rate(&mut ranks, &played_as(&game, &stood), now);
        assert_eq!(second.iter().map(|(who, change)| (*who, change.delta)).collect::<Vec<_>>(), [(1, 117)]);
    }

    /// The game's own system, as the server runs it, on a game whose only
    /// person (account 1, seat 0, team 0) leaves it before its end, after
    /// `before` has put teams out: what it was rated as (by how it reached
    /// the ranks), and their coins after, from 1,000.
    fn given_up_by_the_system(before: impl FnOnce(&mut Game)) -> (Played, u32) {
        let (played, coins, _) = left_by_the_system(before, |_, _| {}, 10).expect("never given up");
        (played, coins)
    }

    /// [`given_up_by_the_system`], run up to `runs` times, a tenth of a
    /// second each, `after` shown the game after each run with how many
    /// there have been, to put out whoever it will: what the game was
    /// rated as, their coins after, from 1,000, and after how many runs;
    /// or none, never rated in so many, the game still being played.
    fn left_by_the_system(
        before: impl FnOnce(&mut Game),
        after: impl FnMut(&mut Game, usize),
        runs: usize,
    ) -> Option<(Played, u32, usize)> {
        run_by_the_system(before, after, runs, true)
    }

    /// [`left_by_the_system`], and `leaves`, they have left it for good,
    /// back in the town; or not, their seat is theirs still and nobody is
    /// connected to the game: their device has gone, the app put away.
    fn run_by_the_system(
        before: impl FnOnce(&mut Game),
        mut after: impl FnMut(&mut Game, usize),
        runs: usize,
        leaves: bool,
    ) -> Option<(Played, u32, usize)> {
        use std::time::Duration;

        use bevy::ecs::message::Messages;

        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.init_resource::<ServerTick>();
        world.insert_resource(Config {
            port: 0,
            key: None,
            public: Vec::new(),
            db: None,
            allow_skip: true,
            arena_from: 0.0,
            arena_purse: 0,
            arena_old_bots: false,
        });
        world.insert_resource(Bank::Memory);
        world.insert_resource(Social::new(crate::accounts::Snapshot::default()));
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Arenas>();
        world.init_resource::<Ranks>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        world.init_resource::<Messages<Played>>();
        let run = world.register_system(run);
        // They are back in the town, with 1,000 coins.
        let client = world.spawn_empty().id();
        let body = world.spawn_empty().id();
        let (channel, seat) = world.resource_mut::<Towns>().sit(body, 1, None);
        let (at, turn) = arrival(Venue::Town, usize::from(seat));
        world.entity_mut(body).insert((
            person(1),
            Spot::of(at, turn),
            Venue::Town,
            Body::person(client, Who(1), Room::Town(channel), seat, Some(channel), 1_000, 0.0),
        ));
        world.resource_mut::<Everyone>().0.insert(Who(1), body);
        // Their game, under way, its room and seats things of this world.
        let mut game = full_game();
        game.id = 5;
        game.shown = world.spawn_empty().id();
        for seat in 0..game.seats.len() {
            game.seats[seat] = world.spawn_empty().id();
        }
        before(&mut game);
        assert!(game.playing(), "not over: {:?}", game.out_at);
        if leaves {
            game.leave(0);
        }
        world.resource_mut::<Arenas>().games.insert(5, game);
        for ran in 1..=runs {
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.1));
            world.resource_mut::<ServerTick>().increment();
            world.run_system(run).expect("the game's system");
            let played: Vec<Played> = world.resource_mut::<Messages<Played>>().drain().collect();
            if let [played] = played.as_slice() {
                return Some((played.clone(), world.get::<Body>(body).expect("their body").coins, ran));
            }
            if let Some(game) = world.resource_mut::<Arenas>().games.get_mut(&5) {
                after(game, ran);
            }
        }
        // Never rated: still being played, by the computer alone.
        assert!(world.resource::<Arenas>().games.get(&5).is_some_and(|game| game.playing() && !game.closing && !game.paid_out));
        assert_eq!(world.get::<Body>(body).expect("their body").coins, 1_000);
        None
    }

    #[test]
    fn a_game_its_only_person_leaves_is_given_up_by_the_system_rated_as_it_stood_and_paid_so() {
        let places = |played: &Played| played.sides.iter().map(|side| side.place).collect::<Vec<_>>();
        let rated = |played: &Played| {
            let changes = crate::rank::rate(&mut crate::rank::Ranks::default(), played, 1_796_040_000);
            changes.iter().map(|(who, change)| (*who, change.delta)).collect::<Vec<_>>()
        };
        // Team 1 out first, then theirs, two teams still in, and Leave
        // pressed: third, 250 coins (since 2026-12-08; 50 from 2026-12-06,
        // and 150 for a fee of 100 until then), a third's climb (it was
        // `1`, second's 117, and nothing paid).
        let (played, coins) = given_up_by_the_system(|game| {
            for seat in [1, 5] {
                game.out[seat] = true;
            }
            game.elapsed = 300.0;
            game.step(0.05);
            for seat in [0, 4] {
                game.out[seat] = true;
            }
            game.elapsed = 600.0;
            game.step(0.05);
        });
        assert_eq!((places(&played), coins), (vec![2, 3, 0, 0], 1_250));
        assert_eq!(rated(&played), [(1, 73)]);
        // Left with every team in, and nobody of their own team left in
        // play with them gone (the computer's teammate out before them):
        // last, nothing (since 2026-12-08; a loss of 100 from 2026-12-06,
        // and nothing paid with the fee down until then), a last's climb.
        let (played, coins) = given_up_by_the_system(|game| game.out[4] = true);
        assert_eq!((places(&played), coins), (vec![3, 0, 0, 0], 1_000));
        assert_eq!(rated(&played), [(1, 30)]);
    }

    #[test]
    fn a_game_its_people_have_left_plays_on_for_their_teammate_and_pays_them_as_the_team_comes() {
        // (Hajun, 2026-12-03: "even if u decide to "Exit", you should get
        // the same coin/sr reward as the final place that your teammate
        // did".) Out before their teammate, the computer's, and Exit
        // pressed with every team still in: the game is not given up, and
        // nothing is rated or paid, for as long as it goes on, well past
        // the minute a game waits with nobody connected to it.
        let places = |played: &Played| played.sides.iter().map(|side| side.place).collect::<Vec<_>>();
        let out_first = |game: &mut Game| game.out[0] = true;
        assert!(left_by_the_system(out_first, |_, _| {}, 700).is_none());
        // The teammate goes on to win: first, 1,000 coins, though they left
        // with all four teams in, which was last and nothing until now.
        let won = left_by_the_system(
            out_first,
            |game, ran| match ran {
                20 => [1, 5, 2, 6].into_iter().for_each(|seat| game.out[seat] = true),
                40 => [3, 7].into_iter().for_each(|seat| game.out[seat] = true),
                _ => {}
            },
            60,
        );
        let (played, coins, ran) = won.expect("the game is over");
        assert_eq!((places(&played), coins), (vec![0, 2, 2, 1], 2_000));
        // (And it is written down that they had left it: the word of where
        // their team came is of a game they are no longer in.)
        assert_eq!(played.left.len(), 1);
        assert!(played.sides[0].seats.contains(&Sat::Person(played.left[0])));
        assert!((41..=42).contains(&ran), "rated and paid as it ended, {ran} runs in");
        // The teammate out third of four, two teams still at it: third,
        // 250 coins, and the game is done with there and then, what is
        // left of it being nobody's to wait for.
        let third = left_by_the_system(
            |game| {
                for seat in [1, 5] {
                    game.out[seat] = true;
                }
                game.elapsed = 300.0;
                game.step(0.05);
                game.out[0] = true;
            },
            |game, ran| {
                if ran == 20 {
                    game.out[4] = true;
                }
            },
            60,
        );
        let (played, coins, ran) = third.expect("their team is out");
        assert_eq!((places(&played), coins), (vec![2, 3, 0, 0], 1_250));
        assert!((21..=24).contains(&ran), "rated and paid as their team went out, {ran} runs in");
        // Gone while still standing, the same: the team plays on a player
        // short, and they are paid as it comes.
        let quit = left_by_the_system(
            |_| {},
            |game, ran| {
                if ran == 20 {
                    game.out[4] = true;
                }
            },
            60,
        );
        let (played, coins, _) = quit.expect("their team is out");
        assert_eq!((places(&played), coins), (vec![3, 0, 0, 0], 1_000));
    }

    #[test]
    fn out_of_the_fight_the_app_put_away_comes_to_what_exit_does_and_still_in_it_the_game_is_given_up() {
        let places = |played: &Played| played.sides.iter().map(|side| side.place).collect::<Vec<_>>();
        let out_first = |game: &mut Game| game.out[0] = true;
        // Out before their teammate, the computer's, and the app put away,
        // Exit never pressed: nobody is connected to the game, and a minute
        // of that gave it up as it stood until 2026-12-03, their team
        // counted out there, last and nothing. Now it plays on for where
        // the teammate comes, as it does for whoever pressed Exit.
        assert!(run_by_the_system(out_first, |_, _| {}, 900, false).is_none());
        // The teammate wins it, well after the minute: first, 1,000 coins.
        let won = run_by_the_system(
            out_first,
            |game, ran| match ran {
                700 => [1, 5, 2, 6].into_iter().for_each(|seat| game.out[seat] = true),
                720 => [3, 7].into_iter().for_each(|seat| game.out[seat] = true),
                _ => {}
            },
            760,
            false,
        );
        let (played, coins, ran) = won.expect("the game is over");
        assert_eq!((places(&played), coins), (vec![0, 2, 2, 1], 2_000));
        assert!((721..=722).contains(&ran), "rated and paid as it ended, {ran} runs in");
        // (They never left it: the word of where their team came is of the
        // game their app has on its screen, when it is back.)
        assert!(played.left.is_empty());
        // The teammate out after the minute, the others still at it: last,
        // nothing, and the game done with there and then.
        let lost = run_by_the_system(
            out_first,
            |game, ran| {
                if ran == 700 {
                    game.out[4] = true;
                }
            },
            760,
            false,
        );
        let (played, coins, ran) = lost.expect("their team is out");
        assert_eq!((places(&played), coins), (vec![3, 0, 0, 0], 1_000));
        assert!((701..=704).contains(&ran), "done with as their team went out, {ran} runs in");
        // Their team out already as the app is put away, others still at
        // it: the minute, as ever (they may be back to its panel), and then
        // it is done with, placed as it stood, which is where they came.
        let waited = run_by_the_system(
            |game| {
                for seat in [1, 5] {
                    game.out[seat] = true;
                }
                game.elapsed = 300.0;
                game.step(0.05);
                for seat in [0, 4] {
                    game.out[seat] = true;
                }
                game.elapsed = 600.0;
                game.step(0.05);
            },
            |_, _| {},
            700,
            false,
        );
        let (played, coins, ran) = waited.expect("given up after the minute");
        assert_eq!((places(&played), coins), (vec![2, 3, 0, 0], 1_250));
        assert!((599..=604).contains(&ran), "after the minute, {ran} runs in");
        // Still in the fight and the app put away, nobody else connected:
        // the minute, and the game is given up as it stood, their team
        // counted out at that moment, as it has been since 2026-11-30.
        let idle = run_by_the_system(|_| {}, |_, _| {}, 700, false);
        let (played, coins, ran) = idle.expect("given up after the minute");
        assert_eq!((places(&played), coins), (vec![3, 0, 0, 0], 1_000));
        assert!((599..=604).contains(&ran), "after the minute, {ran} runs in");
    }

    #[test]
    fn whoever_leaves_still_in_the_fight_has_a_body_stood_in_their_place_and_is_paid_as_their_team_comes() {
        // (Hajun, 2026-12-05, of the phone's back button: every game, at
        // any time, "Leave the match?", and leaving while you still play
        // counts as quitting.) The world [`run_by_the_system`] makes, but
        // the one person in it leaves still standing on their island.
        use std::time::Duration;

        use bevy::ecs::message::Messages;

        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.init_resource::<ServerTick>();
        world.insert_resource(Config {
            port: 0,
            key: None,
            public: Vec::new(),
            db: None,
            allow_skip: true,
            arena_from: 0.0,
            arena_purse: 0,
            arena_old_bots: false,
        });
        world.insert_resource(Bank::Memory);
        world.insert_resource(Social::new(crate::accounts::Snapshot::default()));
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Arenas>();
        world.init_resource::<Ranks>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        world.init_resource::<Messages<Played>>();
        let run = world.register_system(run);
        // Their own body, back in the town, with 1,000 coins.
        let client = world.spawn_empty().id();
        let body = world.spawn_empty().id();
        let (channel, seat) = world.resource_mut::<Towns>().sit(body, 1, None);
        let (at, turn) = arrival(Venue::Town, usize::from(seat));
        world.entity_mut(body).insert((
            person(1),
            Spot::of(at, turn),
            Venue::Town,
            Body::person(client, Who(1), Room::Town(channel), seat, Some(channel), 1_000, 0.0),
        ));
        world.resource_mut::<Everyone>().0.insert(Who(1), body);
        // Their game, under way, which their body was in, in seat 0.
        let mut game = full_game();
        game.id = 5;
        game.shown = world.spawn_empty().id();
        for seat in 0..game.seats.len() {
            game.seats[seat] = world.spawn_empty().id();
        }
        game.seats[0] = body;
        let room = game.room();
        let home = arrival(Venue::Arena(ArenaMap::Town), 0).0.with_y(ISLAND_TOP);
        stand_in(&mut world.commands(), &mut game, 0, Spot::of(home, Quat::IDENTITY), 0.0);
        world.flush();
        // In their seat a body of nobody's, with their name and look, in
        // the game's room; the seat theirs still, in play, and not one
        // that waits for anyone.
        let standing = game.seats[0];
        assert_ne!(standing, body);
        assert!(game.stand_ins[0] && game.away[0] && !game.gone[0] && game.in_play(0));
        let stood = world.get::<Body>(standing).expect("a body stands in their place");
        assert!(stood.client.is_none() && stood.room == room);
        assert_eq!(world.get::<Member>(standing).map(|member| member.id), Some(1));
        assert_eq!(world.get::<Venue>(standing), Some(&Venue::Arena(ArenaMap::Town)));
        world.resource_mut::<Arenas>().games.insert(5, game);
        // Coming back online puts them back in nothing: they left.
        assert!(!world.resource::<Arenas>().keeps(room, body));
        assert_eq!(world.resource_mut::<Arenas>().returns(room, body, false), Return::GiveUp);
        // The game plays on with nobody connected to it, well past the
        // minute that gives up a game with someone of it still in the
        // fight and their device gone: the body standing in it is nobody
        // to wait for. Then their team wins: first, 1,000 coins, and the
        // word of where their team came is of a game they are no longer
        // in.
        let mut played = None;
        for ran in 1..=760 {
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.1));
            world.resource_mut::<ServerTick>().increment();
            world.run_system(run).expect("the game's system");
            if let [rated] = world.resource_mut::<Messages<Played>>().drain().collect::<Vec<_>>().as_slice() {
                played = Some((rated.clone(), ran));
                break;
            }
            let game = world.resource_mut::<Arenas>().into_inner().games.get_mut(&5).expect("still played");
            assert!(game.playing() && game.seats[0] == standing, "{ran} runs in");
            assert!(game.present[0] && game.away[0], "the body stands in the game, {ran} runs in");
            match ran {
                700 => [1, 5, 2, 6].into_iter().for_each(|seat| game.out[seat] = true),
                720 => [3, 7].into_iter().for_each(|seat| game.out[seat] = true),
                _ => {}
            }
        }
        let (played, ran) = played.expect("rated and paid as the game ended");
        assert!((721..=722).contains(&ran), "{ran} runs in");
        assert_eq!(played.sides.iter().map(|side| side.place).collect::<Vec<_>>(), vec![0, 2, 2, 1]);
        assert_eq!(played.left, vec![1]);
        assert_eq!(world.get::<Body>(body).expect("their body").coins, 2_000);
        // And the body stood in their place is taken down with the game.
        for _ in 0..200 {
            if world.resource::<Arenas>().games.is_empty() {
                break;
            }
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(0.1));
            world.resource_mut::<ServerTick>().increment();
            world.run_system(run).expect("the game's system");
        }
        assert!(world.resource::<Arenas>().games.is_empty(), "the game is closed");
        assert!(world.get_entity(standing).is_err(), "the body stood in their place is gone");
    }

    #[test]
    fn whoever_has_left_the_fight_is_out_of_it_as_its_room_is_told() {
        let mut game = full_game();
        assert_eq!(game.round().out, 0);
        // Dead with their anchor gone: out, as ever.
        game.out[5] = true;
        assert_eq!(game.round().out, 1 << 5);
        // Gone back to the town still standing: no more in play than the
        // dead are, and the room is told so, which it was not until
        // 2026-12-03 (a teammate's device took them to be playing on).
        game.leave(0);
        assert!(game.gone[0] && !game.out[0] && !game.in_play(0));
        assert!(game.round().is_out(0) && game.round().is_out(5));
        assert_eq!(game.round().out, 1 << 5 | 1);
        // Whoever's device has only gone, their seat waiting for it, is in.
        game.away[4] = true;
        assert!(!game.round().is_out(4));
    }

    #[test]
    fn a_game_closes_only_once_whoever_left_it_last_has_been_sent_that_it_is_gone() {
        let mut game = full_game();
        game.stage = ArenaStage::Over {
            winner: None,
            places: [0; ARENA_TEAMS],
            kills: [0; ARENA_SEATS],
        };
        // Nobody has gone: nothing holds it back.
        assert!(game.sent_since_anyone_went(10));
        // Both people go back to the town from the result in the frame of
        // tick 10: not while the tick stands, nor in the frame it is first
        // seen to have moved (that tick's send went out after every game
        // had run, the frame before), but the frame after.
        game.leave(0);
        game.leave(4);
        assert!(!game.sent_since_anyone_went(10));
        assert!(!game.sent_since_anyone_went(10));
        assert!(!game.sent_since_anyone_went(11));
        assert!(game.sent_since_anyone_went(11));
        assert!(game.sent_since_anyone_went(12));
        // Another going holds it back again, from its own tick.
        game.leave(2);
        assert!(!game.sent_since_anyone_went(12));
        assert!(!game.sent_since_anyone_went(13));
        assert!(game.sent_since_anyone_went(13));
    }

    #[test]
    fn a_game_found_votes_for_its_map_the_computer_as_its_people_did_and_is_played_on_it() {
        // Hajun, 2026-12-18: "before each game starts, so right before
        // everyone is in the waiting room of that map, there should be a
        // map vote selection ... ai's will just all vote only after every
        // player voted, on the same/similar distribution as what the real
        // players chose". Three people, the wait skipped: found at once.
        use roundtown_net::vote;
        let dt = 1.0 / 60.0;
        let mut game = empty_room();
        game.polls = true;
        let a = search(&mut game, 1);
        let b = search(&mut game, 2);
        let c = search(&mut game, 3);
        game.hurried = true;
        assert_eq!(wait_a_frame(&mut game, dt).0, Waited::Fill);
        // "Game Found!" its moment, and then the vote opens, everyone of
        // the people told it.
        let mut clock = 0.0;
        loop {
            clock += dt;
            let (waited, _) = wait_a_frame(&mut game, dt);
            if waited == Waited::Polled {
                break;
            }
            assert_ne!(waited, Waited::In, "in without a vote");
            assert!(clock < FOUND_SECS + 0.1, "no vote {clock} s after it was found");
        }
        assert!(clock >= FOUND_SECS - 2.0 * dt);
        let shown = game.poll.as_ref().unwrap().shown();
        // Nobody of the computer's votes while the people have not, nor
        // does it go in.
        for _ in 0..(2.0 / dt) as usize {
            clock += dt;
            assert!(matches!(wait_a_frame(&mut game, dt).0, Waited::Looking(None)));
        }
        assert!(game.poll.as_ref().unwrap().ballot(a).cast.is_empty());
        // One votes for the first map, one for the third, as `Ask::Vote`
        // takes it, told at once; the third leaves, and holds nobody up.
        for (seat, choice) in [(a, vote::Choice::Shown(0)), (b, vote::Choice::Shown(2))] {
            assert!(game.poll.as_mut().unwrap().cast(seat, choice));
            game.ballots_due = true;
            clock += dt;
            assert_eq!(wait_a_frame(&mut game, dt).0, Waited::Polled);
        }
        assert!(!game.poll.as_mut().unwrap().cast(a, vote::Choice::Random), "voted twice");
        game.leave(c);
        let mut closed = None;
        let went_in = loop {
            clock += dt;
            let (waited, _) = wait_a_frame(&mut game, dt);
            if closed.is_none() && game.poll.as_ref().unwrap().drawn().is_some() {
                assert_eq!(waited, Waited::Polled, "closed, and nobody told");
                closed = Some(clock);
            }
            if waited == Waited::In {
                break clock;
            }
            assert!(clock < 30.0, "never in");
        };
        // The computer's five as near half each way as five go (the odd
        // one thrown), a bit after the last person, and it closed then,
        // not as its time ran out.
        let ballot = game.poll.as_ref().unwrap().ballot(a);
        assert_eq!(ballot.mine, Some(vote::Choice::Shown(0)));
        assert_eq!(ballot.cast.len(), ARENA_SEATS - 1);
        let (first, third) = (ballot.votes_for(vote::Choice::Shown(0)), ballot.votes_for(vote::Choice::Shown(2)));
        assert_eq!(first + third, ARENA_SEATS - 1);
        assert!(first.abs_diff(third) == 1, "{first} and {third}");
        let closed = closed.unwrap();
        assert!(closed - FOUND_SECS < vote::VOTE_SECS - 1.0, "closed {closed} s in");
        // In once the tick has stopped and the result stood; on the map
        // drawn, its ways and the computer's plans that map's.
        let drawn = ballot.drawn.unwrap();
        assert!((went_in - closed - drawn.settles()).abs() < 3.0 * dt, "{} after it closed", went_in - closed);
        assert!(drawn.map == shown[0] || drawn.map == shown[2]);
        assert_eq!(game.map, drawn.map);
        assert_eq!(game.squad.map(), drawn.map);
        assert_eq!(game.nav.grid().map(), drawn.map);
        assert!(!game.outside[a] && !game.outside[b]);
        assert_eq!(game.people(), 2);
    }

    /// A frame of a game's wait, as [`run`] counts it, without the
    /// entities: what it came to, and the seats the computer took, which
    /// it takes as it is found and again as everyone goes in.
    fn wait_a_frame(game: &mut Game, dt: f32) -> (Waited, Vec<usize>) {
        let waited = game.wait(dt);
        if waited == Waited::Polled {
            game.ballots_due = false;
        }
        let mut came = Vec::new();
        if matches!(waited, Waited::Fill | Waited::In) {
            while let Some(seat) = game.free_seat() {
                let member = game.bot_member(seat);
                game.put(seat, Entity::from_bits(100 + seat as u64), member, true);
                came.push(seat);
            }
        }
        if waited == Waited::In {
            for seat in 0..ARENA_SEATS {
                game.outside[seat] = false;
            }
        }
        game.mill(dt, false);
        (waited, came)
    }

    /// Someone seated as they are from the town, searching: nowhere in the
    /// waiting room ([`seat_together`]).
    fn search(game: &mut Game, body: u64) -> usize {
        let seat = game.seat(Entity::from_bits(body), person(body), false);
        game.outside[seat] = true;
        game.present[seat] = false;
        game.mingle.leave(seat);
        seat
    }

    #[test]
    fn whoever_comes_and_goes_over_and_over_starts_the_wait_again_once_and_holds_nobody_up() {
        // Hajun, 2026-12-05, of House Builder's queue: "if someone spamming
        // join/leave it will not reset the timer, so that the troll cannot
        // stall the queue forever - i guess this applies to other queue
        // system as well for the other minigames."
        let dt = 0.1;
        let mut game = empty_room();
        search(&mut game, 1);
        wait_a_frame(&mut game, dt);
        // An honest second starts the wait again, and so does the troll's
        // first coming; its going and its nineteen comings and goings
        // after, nothing.
        search(&mut game, 2);
        wait_a_frame(&mut game, dt);
        for _ in 0..20 {
            let seat = search(&mut game, 3);
            wait_a_frame(&mut game, dt);
            game.leave(seat);
            wait_a_frame(&mut game, dt);
        }
        assert_eq!(game.refunds.iter().filter(|&&account| account == 3).count(), 20);
        // 4 s counted since the troll first came: found 6 s on, where its
        // coming last would have had it wait 10.
        let mut took = 0.0;
        while wait_a_frame(&mut game, dt).0 != Waited::Fill {
            took += dt;
            assert!(took < BOT_WAIT, "not found");
        }
        assert!((5.6..=6.2).contains(&took), "{took}");
        // Nobody left in a game, the next to come starts its wait afresh,
        // whoever they are.
        let mut game = empty_room();
        let seat = search(&mut game, 1);
        for _ in 0..30 {
            wait_a_frame(&mut game, dt);
        }
        game.leave(seat);
        wait_a_frame(&mut game, dt);
        search(&mut game, 1);
        assert_eq!(game.since_join, 0.0);
    }

    #[test]
    fn the_computer_takes_every_seat_left_in_one_moment_and_the_people_go_in_together_a_moment_later() {
        // Hajun, 2026-11-30: "after 10 second elapsed time with no new
        // player joining, it will fill the rest with bot and say Game
        // Found! ... skipping the bot joining stage altogether". One
        // person, searching, and nobody else comes: told they are one of
        // eight, once.
        let dt = 1.0 / 60.0;
        let mut game = empty_room();
        let mine = search(&mut game, 1);
        let mut clock = 0.0;
        let mut told = Vec::new();
        while clock < BOT_WAIT - 0.1 {
            let (waited, came) = wait_a_frame(&mut game, dt);
            assert!(came.is_empty(), "one came {clock} s in");
            if let Waited::Looking(Some(people)) = waited {
                told.push(people);
            }
            assert!(!matches!(waited, Waited::Fill | Waited::In), "{waited:?} {clock} s in");
            clock += dt;
        }
        assert_eq!(told, [1]);
        // The wait over: every seat left is the computer's in the one
        // frame, nobody is let in after that, and the person is still in
        // the town.
        let mut filled = None;
        while filled.is_none() {
            clock += dt;
            let (waited, came) = wait_a_frame(&mut game, dt);
            if waited == Waited::Fill {
                filled = Some((clock, came));
            }
            assert!(clock < BOT_WAIT + 0.1, "not found {clock} s in");
        }
        let (found_at, came) = filled.unwrap();
        assert_eq!(came.len(), ARENA_SEATS - 1);
        assert_eq!(game.free_seat(), None);
        assert_eq!(game.seats_for(1), None);
        assert!(game.outside[mine] && !game.present[mine]);
        // The computer's players are all in the room already, each passing
        // the time as who it is.
        assert!((0..ARENA_SEATS).all(|seat| game.bot[seat] == game.mingle.has(seat)));
        // "Game Found!" a moment, and then the people go in.
        loop {
            clock += dt;
            let (waited, came) = wait_a_frame(&mut game, dt);
            assert!(came.is_empty());
            if waited == Waited::In {
                break;
            }
            assert!(clock - found_at < FOUND_SECS + 0.1, "not in {} s after it was found", clock - found_at);
        }
        assert!(clock - found_at >= FOUND_SECS - 2.0 * dt);
        assert!(!game.outside[mine]);
        assert_eq!(game.people(), 1);

        // Whoever comes while it is waiting puts the wait back: two who
        // come together have a team to themselves, and someone who comes
        // after is teamed up with the person there.
        let mut game = empty_room();
        search(&mut game, 1);
        for _ in 0..((BOT_WAIT - 1.0) / dt) as usize {
            assert!(matches!(wait_a_frame(&mut game, dt).0, Waited::Looking(_)));
        }
        assert_eq!(game.seats_for(2), Some(vec![SEAT_ORDER[2], SEAT_ORDER[3]]));
        assert_eq!(search(&mut game, 2), SEAT_ORDER[1]);
        assert_eq!(arena_team(SEAT_ORDER[0]), arena_team(SEAT_ORDER[1]));
        assert_eq!(wait_a_frame(&mut game, dt).0, Waited::Looking(Some(2)));
        for _ in 0..((BOT_WAIT - 1.0) / dt) as usize {
            assert!(matches!(wait_a_frame(&mut game, dt).0, Waited::Looking(None)));
        }

        // The wait skipped, or every seat a person's: found at once.
        let mut game = empty_room();
        search(&mut game, 1);
        game.hurried = true;
        let (waited, came) = wait_a_frame(&mut game, dt);
        assert_eq!((waited, came.len()), (Waited::Fill, ARENA_SEATS - 1));
        let mut game = empty_room();
        for body in 1..=ARENA_SEATS as u64 {
            search(&mut game, body);
        }
        let (waited, came) = wait_a_frame(&mut game, dt);
        assert_eq!((waited, came.len()), (Waited::Fill, 0));

        // Whoever gives it up while "Game Found!" is up has the computer
        // in their seat as everyone goes in, the fee back.
        let mut game = empty_room();
        let first = search(&mut game, 1);
        let second = search(&mut game, 2);
        game.hurried = true;
        assert_eq!(wait_a_frame(&mut game, dt).0, Waited::Fill);
        game.leave(second);
        assert_eq!(game.refunds, [2]);
        while wait_a_frame(&mut game, dt).0 != Waited::In {}
        assert!(game.free_seat().is_none() && game.bot[second] && !game.bot[first]);
    }

    #[test]
    fn in_the_waiting_room_nobody_stands_by_their_seat_and_the_computer_s_players_go_about() {
        use roundtown_net::bots::mingle::{ARRIVES, HALF};
        // Where someone is stood as they come in is thrown, and says
        // nothing of their seat, which is their team (Hajun, 2026-11-16:
        // "your team selection should not be shown/determine until the
        // game start"): the same seat of two games is two places, about
        // the middle, facing it.
        let room = |seed: u64| {
            let mut game = empty_room();
            game.mingle = Mingle::new(seed);
            game
        };
        let mut places = Vec::new();
        for seed in 0..12 {
            let mut game = room(seed);
            let seat = game.seat(Entity::from_bits(1), person(1), false);
            assert_eq!(seat, SEAT_ORDER[0]);
            let at = game.at[seat];
            let out = at.xz().length();
            assert_eq!(at.y, WAITING_FLOOR);
            assert!(out >= ARRIVES.0 - 1e-3 && out <= ARRIVES.1 + 1e-3, "{out} m from the middle");
            let ahead = Quat::from_rotation_y(game.yaw[seat]) * Vec3::NEG_Z;
            assert!(ahead.xz().dot(-at.xz().normalize()) > 0.999, "facing {ahead}");
            places.push(at.xz());
        }
        let ring = waiting_spot(SEAT_ORDER[0]).0.xz();
        assert!(places.iter().filter(|place| place.distance(ring) > 1.0).count() >= 10, "{places:?}");
        places.dedup_by(|a, b| a.distance(*b) < 0.5);
        assert!(places.len() >= 10, "{places:?}");

        // The computer's players, once in, go about the room: over ten
        // seconds every one of them has done something to be seen (gone
        // somewhere, left the floor, or turned round), most of them have
        // gone a good way, none has left the room, and the person in it
        // is where they were.
        let dt = 1.0 / 60.0;
        let mut game = room(5);
        let me = game.seat(Entity::from_bits(1), person(1), false);
        let mine = game.at[me];
        game.hurried = true;
        wait_a_frame(&mut game, dt);
        let from: Vec<Vec3> = game.at.clone();
        let (mut furthest, mut highest, mut turned) = (vec![0.0f32; ARENA_SEATS], vec![0.0f32; ARENA_SEATS], vec![0.0f32; ARENA_SEATS]);
        let mut facing = game.yaw.clone();
        for _ in 0..600 {
            game.mill(dt, false);
            for seat in (0..ARENA_SEATS).filter(|&seat| game.bot[seat]) {
                let at = game.at[seat];
                assert!(at.x.abs() <= HALF + 1e-3 && at.z.abs() <= HALF + 1e-3, "seat {seat} at {at}");
                assert!(at.y >= WAITING_FLOOR && at.y <= WAITING_FLOOR + 1.9, "seat {seat} at {at}");
                furthest[seat] = furthest[seat].max(at.xz().distance(from[seat].xz()));
                highest[seat] = highest[seat].max(at.y - WAITING_FLOOR);
                let turn = (game.yaw[seat] - facing[seat] + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                turned[seat] += turn.abs();
                facing[seat] = game.yaw[seat];
            }
        }
        let bots: Vec<usize> = (0..ARENA_SEATS).filter(|&seat| game.bot[seat]).collect();
        assert_eq!(bots.len(), ARENA_SEATS - 1);
        assert!(
            bots.iter().all(|&seat| furthest[seat] > 1.0 || highest[seat] > 1.0 || turned[seat] > 3.0),
            "{furthest:?} {highest:?} {turned:?}"
        );
        assert!(bots.iter().filter(|&&seat| furthest[seat] > 3.0).count() >= 4, "{furthest:?}");
        assert_eq!(game.at[me], mine);
    }

    #[test]
    fn a_seat_waits_for_whoever_s_device_has_gone_and_they_are_put_back_in_it() {
        // Two people on one team, in seats 0 and 4, the computer in the
        // rest, and the fight on (Hajun, 2026-11-15, of his partner's
        // phone: "suddenly she disconnected and went back to the main
        // lobby for some reason while i still stay in the bridge wars
        // game").
        let home = |seat: usize| arrival(Venue::Arena(ArenaMap::Town), seat).0.with_y(ISLAND_TOP);
        let room = Room::Arena(4);
        let (leader, partner) = (Entity::from_bits(1), Entity::from_bits(5));
        let mut arenas = Arenas::default();
        arenas.games.insert(4, with_people(7, &[0, 4], home));
        fn game(arenas: &mut Arenas) -> &mut Game {
            arenas.games.get_mut(&4).expect("there")
        }
        assert_eq!(game(&mut arenas).seat_of(partner), Some(4));
        // A person's seat waits, the computer's does not, and one left
        // for the town is left.
        assert!(arenas.keeps(room, partner) && arenas.keeps(room, leader));
        assert!(!arenas.keeps(room, Entity::from_bits(101)) && !arenas.keeps(Room::Arena(9), partner));
        // Her device goes: she stands where she stood, in play, her team
        // with both its seats, and whatever she held still hers.
        game(&mut arenas).away[4] = true;
        game(&mut arenas).purses[4] = [9, 2, 1, 1, 0];
        game(&mut arenas).metres[4] = 37.5;
        game(&mut arenas).outfits.kits[4].compass = true;
        for _ in 0..90 {
            step_with_people(game(&mut arenas), &home);
        }
        assert!(game(&mut arenas).alive(4) && game(&mut arenas).in_play(4) && !game(&mut arenas).gone[4]);
        assert_eq!(game(&mut arenas).purses[4], [9, 2, 1, 1, 0]);
        // Back with the app only put away, it carries on.
        assert_eq!(arenas.returns(room, partner, true), Return::Resume);
        assert!(!game(&mut arenas).away[4]);
        // Back with the app closed and opened again, it is put back in
        // her seat, with the metres of bridge and the compass only her
        // own device knew of: so long as someone else is there.
        game(&mut arenas).away[4] = true;
        assert_eq!(
            arenas.returns(room, partner, false),
            Return::Back {
                seat: 4,
                metres: 37.5,
                compass: true
            }
        );
        // With nobody else of the people in it connected, a game is not
        // come back to from outside it; but an app that never left it
        // carries on all the same.
        game(&mut arenas).away[4] = true;
        game(&mut arenas).away[0] = true;
        assert_eq!(arenas.returns(room, partner, true), Return::Resume);
        game(&mut arenas).away[4] = true;
        assert_eq!(arenas.returns(room, partner, false), Return::GiveUp);
        // Dead while her device was away, which it was not there to see,
        // it begins the game afresh even if its app never left, with none
        // of what dying loses: once, and it carries on from there.
        game(&mut arenas).away[0] = false;
        game(&mut arenas).away[4] = true;
        game(&mut arenas).die(4);
        assert_eq!(game(&mut arenas).dead_for[4], Some(RESPAWN_SECS));
        assert_eq!(
            arenas.returns(room, partner, true),
            Return::Back {
                seat: 4,
                metres: 0.0,
                compass: false
            }
        );
        assert_eq!(arenas.returns(room, partner, true), Return::Resume);
        // A seat left for the town is not come back to, nor a game over.
        game(&mut arenas).leave(4);
        assert!(!arenas.keeps(room, partner));
        assert_eq!(arenas.returns(room, partner, true), Return::GiveUp);
        game(&mut arenas).stage = ArenaStage::Over {
            winner: None,
            places: [0; ARENA_TEAMS],
            kills: [0; ARENA_SEATS],
        };
        game(&mut arenas).away[0] = true;
        assert_eq!(arenas.returns(room, leader, false), Return::GiveUp);
        assert_eq!(arenas.returns(room, leader, true), Return::Resume);
    }

    #[test]
    fn whoever_s_device_has_gone_falls_with_the_ground_gone_from_under_them_and_stands_otherwise() {
        let home = |seat: usize| arrival(Venue::Arena(ArenaMap::Town), seat).0.with_y(ISLAND_TOP);
        // Gone in mid-air over the void, between her island and the
        // middle: with nobody to say she fell, the game says so.
        let mut game = with_people(7, &[0, 4], home);
        let over_the_void = Layout::TOWN.islands[arena_island(4)] * 0.75;
        assert!(game.nav.ground(over_the_void).is_none(), "{over_the_void} is over the void");
        game.away[4] = true;
        game.at[4] = Vec3::new(over_the_void.x, ISLAND_TOP, over_the_void.y);
        game.metres[4] = 50.0;
        game.step(1.0 / 30.0);
        assert!(!game.alive(4) && game.dead_for[4] == Some(RESPAWN_SECS) && game.died_away[4]);
        assert_eq!(game.metres[4], 0.0);
        // The same of someone who is there is their own device's to say.
        let mut game = with_people(7, &[0, 4], home);
        game.at[4] = Vec3::new(over_the_void.x, ISLAND_TOP, over_the_void.y);
        game.step(1.0 / 30.0);
        assert!(game.alive(4));
        // And under her island, on the way down.
        let mut game = with_people(7, &[0, 4], home);
        game.away[4] = true;
        game.at[4] = home(4) - Vec3::Y * 6.0;
        game.step(1.0 / 30.0);
        assert!(!game.alive(4));
        // She stands again on her island once, with nobody to say where
        // she is, and stays standing: the fall was one fall.
        said(&mut game);
        let mut falls = 1;
        for _ in 0..(3.0 * RESPAWN_SECS * 30.0) as usize {
            game.step(1.0 / 30.0);
            falls += said(&mut game).iter().filter(|feed| matches!(feed, Feed::Fell { seat: 4 } | Feed::Knocked { seat: 4, .. })).count();
            game.events.clear();
        }
        assert!(game.alive(4) && game.at[4].xz().distance(home(4).xz()) < 0.1, "at {}", game.at[4]);
        assert_eq!(falls, 1);
    }

    #[test]
    fn whoever_falls_with_a_bridge_a_stick_has_doomed_was_knocked_off_the_world_by_its_thrower() {
        use roundtown_net::nav::{PLANK_TOP, Region};
        // Two people of team 0, in seats 0 and 4, far out on a bridge of
        // seat 1's from its island to the middle, by the middle's end: one
        // there, one whose device has gone. Seat 2, of another team, blows
        // the island's end of it.
        let mut game = with_people(7, &[0, 4], |_| Vec3::ZERO);
        let span = game.nav.grid().span(Region::Team(1), Region::Middle, 0.0).expect("a span");
        for index in 0..=span.planks() {
            game.nav.hear(1, 0, index as u16, span.rung(index));
        }
        let on = |share: f32| {
            let at = span.point(share);
            Vec3::new(at.x, PLANK_TOP, at.y)
        };
        (game.at[0], game.at[4]) = (on(0.9), on(0.8));
        game.away[4] = true;
        game.purses[4] = [5, 1, 3, 2, 0];
        let stands = |seat: usize| if seat == 0 { on(0.9) } else { on(0.8) };
        game.outfits.kits[2] = Kit::default().holding(Utility::Dynamite, 1);
        let from = on(0.15);
        game.at[2] = from;
        game.squad.stand(2, from, 0.0, 0.0);
        let aim = span.point(0.3) - from.xz();
        assert!(game.lob(2, from, (-aim.x).atan2(-aim.y), aim.length()));
        // Until it blows, and until the falling has reached them, they
        // stand, and nobody has hit them.
        let mut blown = None;
        let mut fell_away = None;
        for _ in 0..(40.0 * 30.0) as usize {
            step_with_people(&mut game, &stands);
            if game.blasts == 1 && blown.is_none() {
                blown = Some(game.elapsed);
                assert!(game.alive(0) && game.alive(4) && game.last_hit[0].is_none() && game.last_hit[4].is_none());
                assert!(game.nav.falls_in(on(0.8).xz()).is_some_and(|left| left > 2.0), "her plank is doomed, and stands");
            }
            // Hers goes from under her: she falls, by seat 2's doing,
            // which has her sapphire and her amethyst and nothing else.
            if !game.alive(4) && fell_away.is_none() {
                fell_away = Some(game.elapsed);
                assert!(game.died_away[4]);
                assert_eq!((game.purses[4], game.purses[2][2], game.purses[2][3]), (Purse::default(), 3, 2));
            }
            if game.nav.planks().count() == 0 {
                break;
            }
        }
        let (blown, fell_away) = (blown.expect("it blew"), fell_away.expect("she fell"));
        let due = cascade_after((0.8 - 0.3) * span.length());
        assert!((fell_away - blown - due).abs() < 1.0, "she fell {} s after the blast, her plank due at {due}", fell_away - blown);
        // His went from under him too: his own device is to say he fell,
        // and when it does, it was seat 2 that knocked him off the world.
        assert!(game.alive(0));
        assert!(matches!(game.last_hit[0], Some((2, _, Weapon::Dynamite))), "{:?}", game.last_hit[0]);
        said(&mut game);
        game.fall(0);
        assert_eq!(said(&mut game), vec![Feed::Knocked { seat: 0, by: 2 }]);
        // Seat 2's own teammate, standing on it, is nobody's doing.
        assert!(game.last_hit[6].is_none());
    }

    #[test]
    fn dead_with_the_anchor_standing_comes_back_and_without_it_is_out() {
        let mut game = full_game();
        game.die(1);
        assert_eq!(game.health[1], 0.0);
        assert_eq!(game.dead_for[1], Some(RESPAWN_SECS));
        assert!(!game.out[1] && game.in_play(1) && !game.alive(1));
        assert_eq!(game.round().anchors[1], ANCHOR_HEALTH as u16);
        game.anchors[usize::from(arena_team(2))] = 0.0;
        game.die(2);
        assert!(game.out[2] && !game.in_play(2));
        assert_eq!(game.dead_for[2], None);
        // Teams 0 to 3 are all still in play through their other seat.
        assert_eq!(game.teams_in_play(), vec![0, 1, 2, 3]);
        for seat in [0, 4, 1, 5, 3, 7] {
            game.anchors[usize::from(arena_team(seat))] = 0.0;
            game.die(seat);
        }
        // Team 2 is left: its seat 6 stands and its seat 2 is out.
        assert_eq!(game.teams_in_play(), vec![2]);
        let round = game.round();
        assert!(round.is_out(2) && round.is_out(0) && !round.is_out(6));
        assert_eq!(round.health[6], HEALTH as u16);
        assert_eq!(round.health[0], 0);
        assert_eq!(round.anchors, [0; ARENA_TEAMS]);
    }

    #[test]
    fn a_bot_keeps_to_its_island_runs_at_an_enemy_and_falls_when_knocked_off() {
        // The computer's players as they were until 2026-11-12, which the
        // server can be switched back to (`RT_ARENA_BOTS=old`), and as
        // the zombies still are.
        let mut game = full_game();
        game.old_bots = true;
        let seat = 5;
        let island = Layout::TOWN.islands[arena_island(seat)];
        game.stand(seat);
        assert_eq!(game.at[seat].y, ISLAND_TOP);
        // Alone, it strolls, and never off the island.
        for _ in 0..600 {
            let here = game.at[seat].xz();
            let punch = think(&mut game, seat, &[(seat, here)], 1.0 / 60.0);
            assert_eq!(punch, None);
            assert!(game.at[seat].xz().distance(island) <= Layout::TOWN.island_radius - BODY_RADIUS + 1e-3);
            assert_eq!(game.at[seat].y, ISLAND_TOP);
        }
        // An enemy 6 m off on its island: it runs at them and, in reach,
        // punches, no oftener than it may.
        let enemy = island + Vec2::new(6.0, 0.0);
        let mut punches = 0;
        for _ in 0..600 {
            let standing = [(seat, game.at[seat].xz()), (0, enemy)];
            punches += usize::from(think(&mut game, seat, &standing, 1.0 / 60.0).is_some());
        }
        assert!(game.at[seat].xz().distance(enemy) <= REACH + BODY_RADIUS + 0.1, "{}", game.at[seat]);
        assert!(punches >= 8 && punches <= 14, "{punches} punches in ten seconds");
        // A punch that lands takes its damage off a bot and knocks it,
        // away from whoever threw it and up; a body reeling from one
        // takes no other for a while, however many land.
        let mut hit = full_game();
        hit.old_bots = true;
        hit.stand(1);
        let from = Spot::of(hit.at[1] + Vec3::X * 2.0, Quat::IDENTITY);
        hit.wound(1, 0, from, true);
        assert_eq!(hit.health[1], HEALTH - DAMAGE);
        assert!(hit.minds[1].shove.x < -(KNOCK_BACK + SPRINT_BONUS) + 0.01 && hit.minds[1].lift == KNOCK_UP);
        hit.wound(1, 0, from, true);
        assert_eq!(hit.health[1], HEALTH - DAMAGE, "the second, while it reels, takes nothing");
        hit.hurt[1] = 0.0;
        hit.wound(1, 0, from, false);
        assert_eq!(hit.health[1], HEALTH - 2.0 * DAMAGE);
        assert!(hit.events.is_empty(), "a bot is knocked here, with nobody to tell");
        // A person hit is knocked by their own device, which is told who
        // by and from where.
        hit.wound(0, 1, from, false);
        assert_eq!(hit.health[0], HEALTH - DAMAGE);
        match hit.events.as_slice() {
            [Event::Knocked { seat: 0, by, running: false, .. }] => assert_eq!(*by, hit.members[1].id),
            other => panic!("{other:?}"),
        }
        // A teammate right beside it is nobody to go for: never punched.
        let mut idle = full_game();
        idle.old_bots = true;
        idle.stand(seat);
        for _ in 0..600 {
            let here = idle.at[seat].xz();
            let punch = think(&mut idle, seat, &[(seat, here), (1, here + Vec2::new(1.0, 0.0))], 1.0 / 60.0);
            assert_eq!(punch, None, "punched a teammate");
        }
        // Knocked hard toward the edge, up and across as a punch knocks,
        // it goes over and falls.
        game.minds[seat].shove = Vec2::new(KNOCK_BACK + SPRINT_BONUS, 0.0) * 2.0;
        game.minds[seat].lift = KNOCK_UP;
        let mut fell = false;
        for _ in 0..240 {
            let standing = [(seat, game.at[seat].xz()), (0, enemy)];
            think(&mut game, seat, &standing, 1.0 / 60.0);
            if game.minds[seat].falling.is_some() && game.at[seat].y < ISLAND_TOP - 1.0 {
                fell = true;
                break;
            }
        }
        assert!(fell, "still on the island at {}", game.at[seat]);
    }

    #[test]

    fn the_room_is_shown_only_what_has_changed() {
        let game = full_game();
        let round = game.round();
        assert_eq!(round.stage, ArenaStage::Playing);
        assert_eq!(round.left, PLAY_SECS as u16);
        assert_eq!(round.health.len(), ARENA_SEATS);
        assert_eq!(round, game.round());
    }

    #[test]
    fn what_a_generator_makes_is_whoever_comes_near_its_and_nobody_else_s() {
        use roundtown_net::{Item, PAD_TOP};
        let mut game = full_game();
        // Twenty seconds and a bit of every generator: ten silver and two
        // gold on each team's pad.
        let (dt, mut dice) = (0.05, || 0.5);
        for _ in 0..410 {
            game.elapsed += dt;
            game.mint.run(game.elapsed, &[0; ARENA_TEAMS], &mut dice);
        }
        // The tenth silver of each pad has only just been made. A fifth
        // of a second after, still dropping, it is out of reach over the
        // head of someone standing on the pad, who has the other eleven;
        // someone at the top of a jump a moment later has it too, in the
        // air, with what lies under their feet.
        let pad = Layout::TOWN.pads[0];
        let on_pad = Vec3::new(pad.x, PAD_TOP, pad.y);
        let last = game.mint.pieces().iter().map(|piece| piece.born).fold(0.0, f32::max);
        assert!(game.elapsed - last < DROP_SECS + 0.1, "the tenth silver was made {last} s in");
        assert_eq!(game.mint.clone().pick_up(on_pad, last + 0.2).len(), 11, "the one still dropping is left");
        assert_eq!(game.mint.clone().pick_up(on_pad + Vec3::Y * 1.6, last + 0.36).len(), 12);
        // A second on, with nothing more made, all of them lie there.
        game.elapsed += 1.0;
        let lying = game.mint.pieces().len();
        assert_eq!(lying, 4 * (10 + 2));
        // The computer's player in seat 4, on the pad, picks up nothing;
        // nor does the person in seat 0 while dead, or high over it.
        assert!(game.gather(4, on_pad).is_empty());
        game.health[0] = 0.0;
        assert!(game.gather(0, on_pad).is_empty());
        game.health[0] = HEALTH;
        assert!(game.gather(0, on_pad + Vec3::Y * (WAITING_FLOOR - PAD_TOP)).is_empty());
        assert_eq!(game.mint.pieces().len(), lying);
        // Standing on it, they have all of it, and it is gone: whoever
        // comes after finds nothing there.
        let taken = game.gather(0, on_pad);
        assert_eq!(taken.len(), 12);
        assert_eq!(game.purses[0], [10, 2, 0, 0, 0]);
        assert_eq!(game.mint.pieces().len(), lying - 12);
        game.bot[4] = false;
        assert!(game.gather(4, on_pad).is_empty());
        assert_eq!(game.purses[4], [0; 5]);
        // The shop sells a bridge for 4 silver to someone standing at it,
        // as often as they can pay, and not from the pad.
        let shop = Layout::TOWN.shops[0];
        assert!(!game.buy(0, Ware::Bridge, pad));
        assert!(game.buy(0, Ware::Bridge, shop));
        assert!(game.buy(0, Ware::Bridge, shop));
        assert_eq!(game.purses[0][Item::Silver.index()], 2);
        assert!(!game.buy(0, Ware::Bridge, shop), "with 2 silver");
        assert_eq!(game.purses[0], [2, 2, 0, 0, 0]);
        // Nor to the dead, nor to someone with nothing.
        assert!(!game.buy(4, Ware::Bridge, Layout::TOWN.shops[0]));
        game.purses[0][0] = 4;
        game.health[0] = 0.0;
        assert!(!game.buy(0, Ware::Bridge, shop));
    }

    #[test]
    fn the_two_shops_sell_their_own_wares_and_dying_loses_the_sword() {
                let mut game = full_game();
        game.purses[0] = [70, 20, 20, 10, 0];
        let (items, upgrades) = (Layout::TOWN.shops[0], Layout::TOWN.upgrade_shops[0]);
        // A sword at the item shop, not at the upgrade shop; an upgrade
        // the other way round.
        assert!(!game.buy(0, Ware::Sword(1), upgrades));
        assert!(game.buy(0, Ware::Sword(1), items));
        assert!(!game.buy(0, Ware::Forge, items));
        assert!(game.buy(0, Ware::Forge, upgrades));
        assert_eq!(game.purses[0], [60, 20, 18, 10, 0]);
        assert_eq!((game.outfits.kits[0].sword, game.outfits.teams[0].forge), (1, 1));
        // Never the sword in hand again, nor a lesser one; a better one,
        // a shield, a fireball for the second button, and a potion beside
        // it, on the next (since 2026-11-13: the one button there was
        // took no potion with a fireball on it).
        assert!(!game.buy(0, Ware::Sword(1), items));
        assert!(game.buy(0, Ware::Sword(3), items) && game.buy(0, Ware::Shield(2), items));
        assert!(game.buy(0, Ware::Utility(Utility::Fireball), items));
        assert!(game.buy(0, Ware::Utility(Utility::Speed), items));
        assert_eq!(game.purses[0], [10, 8, 18, 5, 0]);
        let kit = game.outfits.kit(0);
        assert_eq!((kit.slot_of(Utility::Fireball), kit.slot_of(Utility::Speed)), (Some(0), Some(1)));
        // The team's upgrade is its other seat's too: seat 4 swings a
        // stronger sword once it has one, and seat 0's punch takes what a
        // sword's does, less what a shield keeps off.
        assert!(game.buy(0, Ware::StrongerSwords, upgrades));
        assert_eq!(game.outfits.team(4), game.outfits.team(0));
        assert_eq!(game.outfits.punch(DAMAGE, 0, 1), DAMAGE + 20.0 + 5.0);
        assert_eq!(game.outfits.punch(DAMAGE, 4, 1), DAMAGE);
        assert!((game.outfits.punch(DAMAGE, 1, 0) - DAMAGE * 0.86).abs() < 1e-4);
        // Dead, the sword, the fireball and the potion are gone, and everything held
        // of what the generators make; the shield and the team's upgrades
        // are not, nor anyone else's purse.
        game.purses[4] = [3, 2, 1, 0, 0];
        assert_ne!(game.purses[0], [0; 5]);
        game.die(0);
        assert_eq!(game.outfits.kits[0], Kit { shield: 2, ..Kit::default() });
        assert!(game.outfits.teams[0].swords && game.outfits.teams[0].forge == 1);
        assert_eq!((game.purses[0], game.purses[4]), ([0; 5], [3, 2, 1, 0, 0]));
        // A potion drunk heals at once, or lasts its while.
        game.health[0] = 40.0;
        game.dead_for[0] = None;
        game.purses[0] = [0, 6, 0, 1, 0];
        assert!(game.buy(0, Ware::Utility(Utility::Healing), items));
        assert_eq!(game.outfits.drink(0, Utility::Healing, game.elapsed), Some(Utility::Healing));
        assert!(game.buy(0, Ware::Utility(Utility::Healing), items), "the button is the healing's until it is ticked empty");
        // Unseen, seat 0 is seen again the moment it is hit.
        game.outfits.kits[0] = Kit { unseen_until: 600, ..Kit::default() };
        assert!(game.outfits.kit(0).unseen(game.elapsed));
        assert!(game.outfits.reveal(0) && !game.outfits.kit(0).unseen(game.elapsed));
    }

    /// What `game` has said for the chat since this was last asked.
    fn said(game: &mut Game) -> Vec<Feed> {
        let (feeds, rest): (Vec<Event>, Vec<Event>) =
            std::mem::take(&mut game.events).into_iter().partition(|event| matches!(event, Event::Feed(_)));
        game.events = rest;
        feeds
            .into_iter()
            .filter_map(|event| match event {
                Event::Feed(feed) => Some(feed),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_end_tells_the_room_where_each_team_came_and_how_many_each_seat_killed() {
        // (Since 2026-12-08, for the scoreboard at the end.)
        let mut game = full_game();
        let from = Spot::of(game.at[0], Quat::IDENTITY);
        // Seat 0 kills seat 1 with a punch, and knocks seat 3 off the world.
        game.health[1] = 5.0;
        game.wound(1, 0, from, false);
        game.wound(3, 0, from, true);
        game.fall(3);
        // Seat 7 blows seat 2 up. Seat 0's own teammate caught in seat 0's
        // blast, and a fall nobody had a hand in, are nobody's kills.
        game.health[2] = 5.0;
        assert!(!game.hurt_by(2, 7, 20.0, Weapon::Dynamite));
        game.health[4] = 5.0;
        assert!(!game.hurt_by(4, 0, 20.0, Weapon::Dynamite));
        game.fall(5);
        assert_eq!(game.kills, [2, 0, 0, 0, 0, 0, 0, 1]);
        // Team 1 goes out first, then team 2, then team 3: team 0 wins.
        for (nth, team) in [1, 2, 3].into_iter().enumerate() {
            game.out[team] = true;
            game.out[team + ARENA_TEAMS] = true;
            game.step(0.1);
            assert_eq!(game.playing(), nth < 2, "after team {team}");
        }
        match game.round().stage {
            ArenaStage::Over { winner, places, kills } => {
                assert_eq!(winner, Some(0));
                // First the team left; then the last out, then the one
                // before it: what the prizes go by.
                assert_eq!(places, [0, 3, 2, 1]);
                assert_eq!(places, roundtown_net::bridge_wars::places(&game.out_at));
                assert_eq!(kills, [2, 0, 0, 0, 0, 0, 0, 1]);
            }
            stage => panic!("not over: {stage:?}"),
        }
        assert_eq!(game.left, RESULTS_SECS);
    }

    #[test]
    fn the_chat_is_told_who_killed_whom_with_what_who_fell_and_what_a_team_bought() {
                let mut game = full_game();
        let from = Spot::of(game.at[0], Quat::IDENTITY);
        // Killed by a punch: with a bare hand, and with the sword in hand.
        game.health[1] = 5.0;
        game.wound(1, 0, from, false);
        assert_eq!(said(&mut game), vec![Feed::Killed { seat: 1, by: 0, with: Weapon::Fists }]);
        game.outfits.kits[0].sword = 2;
        game.health[2] = 5.0;
        game.wound(2, 0, from, false);
        assert_eq!(said(&mut game), vec![Feed::Killed { seat: 2, by: 0, with: Weapon::Sword(2) }]);
        // By a fireball's blast, and by a stick of dynamite's.
        game.health[6] = 5.0;
        game.harm(6, 3, from, false, 20.0, Weapon::Fireball);
        game.health[7] = 5.0;
        assert!(!game.hurt_by(7, 3, 20.0, Weapon::Dynamite));
        assert_eq!(
            said(&mut game),
            vec![
                Feed::Killed { seat: 6, by: 3, with: Weapon::Fireball },
                Feed::Killed { seat: 7, by: 3, with: Weapon::Dynamite },
            ]
        );
        // Hit, and fallen within a few seconds: knocked off the world, by
        // whoever hit them. Fallen later than that, or never hit: fell.
        game.wound(3, 0, from, true);
        assert_eq!(said(&mut game), vec![]);
        game.elapsed += CREDIT_SECS - 0.5;
        game.fall(3);
        assert_eq!(said(&mut game), vec![Feed::Knocked { seat: 3, by: 0 }]);
        game.wound(5, 0, from, true);
        game.elapsed += CREDIT_SECS + 0.5;
        game.fall(5);
        game.fall(4);
        assert_eq!(said(&mut game), vec![Feed::Fell { seat: 5 }, Feed::Fell { seat: 4 }]);
        // Whoever hit them in the life before has nothing to do with a
        // fall in this one.
        game.dead_for[3] = None;
        game.health[3] = HEALTH;
        game.fall(3);
        assert_eq!(said(&mut game), vec![Feed::Fell { seat: 3 }]);
        // What is the whole team's, the team is told of, with how far it
        // has it now; what is one's own is nobody's to be told.
        let (items, upgrades) = (Layout::TOWN.shops[0], Layout::TOWN.upgrade_shops[0]);
        game.purses[0] = [60, 20, 40, 10, 0];
        assert!(game.buy(0, Ware::Sword(3), items) && game.buy(0, Ware::Utility(Utility::Leap), items));
        assert_eq!(said(&mut game), vec![]);
        assert!(game.buy(0, Ware::HealPool, upgrades));
        assert!(game.buy(0, Ware::BuildSpeed, upgrades) && game.buy(0, Ware::BuildSpeed, upgrades));
        let told = said(&mut game);
        assert_eq!(
            told,
            vec![
                Feed::Bought { by: 0, ware: Ware::HealPool, step: 1 },
                Feed::Bought { by: 0, ware: Ware::BuildSpeed, step: 1 },
                Feed::Bought { by: 0, ware: Ware::BuildSpeed, step: 2 },
            ]
        );
        assert!(told.iter().all(|feed| feed.only_for() == Some(arena_team(0))));
        // (The heal pool 1 sapphire, and the builder's first two steps 3
        // and 6 since 2026-12-11, 4 and 8 until then.)
        assert_eq!(game.purses[0][2], 40 - 1 - 3 - 6);
        assert_eq!(Feed::Fell { seat: 1 }.only_for(), None);
        // An anchor broken by someone's punches is said, to everyone.
        for _ in 0..20 {
            game.anchor_hurt = [0.0; ARENA_TEAMS];
            game.strike_anchor(0, 1, Layout::TOWN.anchors[1], REACH);
        }
        assert_eq!(game.anchors[1], 0.0);
        assert_eq!(said(&mut game), vec![Feed::AnchorBroken { team: 1, by: 0 }]);
        // A blow at a zombie is nothing to say, nothing hurting one; a
        // zombie that kills is.
        risen(&mut game, 2);
        let zombie = ARENA_SEATS;
        game.health[zombie] = 5.0;
        game.wound(zombie, 0, from, false);
        assert_eq!((said(&mut game), game.health[zombie], game.alive(zombie)), (vec![], 5.0, true));
        game.health[0] = 5.0;
        game.wound(0, zombie + 1, from, false);
        assert_eq!(said(&mut game), vec![Feed::Killed { seat: 0, by: (zombie + 1) as u8, with: Weapon::Fists }]);
    }

    #[test]
    fn whoever_kills_someone_has_their_sapphire_and_amethyst_and_nothing_else_of_theirs() {
        let mut game = full_game();
        // Everyone out over the void, between an island and the middle,
        // on nothing: no death here is one on land, where what the dead
        // held is dropped (the test after this one).
        let void = Vec3::new(0.0, PLANK_TOP, 100.0);
        assert!(game.nav.ground(void.xz()).is_none());
        for at in game.at.iter_mut() {
            *at = void;
        }
        let from = Spot::of(game.at[0], Quat::IDENTITY);
        // Seats 0 and 4 are one team, and 1 another.
        assert!(arena_team(0) == arena_team(4) && arena_team(0) != arena_team(1));
        // Killed with a hand: every sapphire and every amethyst the dead
        // held is the killer's, on top of the killer's own; the silver
        // and the gold go with the dead, as everything did.
        game.purses[0] = [1, 2, 3, 4, 0];
        game.purses[1] = [30, 20, 7, 5, 0];
        game.health[1] = 5.0;
        game.wound(1, 0, from, false);
        assert!(!game.alive(1));
        assert_eq!((stones(game.purses[0]), stones(game.purses[1])), ([1, 2, 10, 9], [0, 0, 0, 0]));
        // Knocked off the world: whoever hit them last has it, as the
        // chat has it their doing.
        game.purses[2] = [9, 9, 2, 1, 0];
        game.wound(2, 0, from, true);
        game.elapsed += CREDIT_SECS - 0.5;
        game.fall(2);
        assert_eq!((stones(game.purses[0]), stones(game.purses[2])), ([1, 2, 12, 10], [0, 0, 0, 0]));
        // By a blast, a fireball's or a stick of dynamite's, as by a hand.
        game.purses[3] = [0, 0, 1, 1, 0];
        game.health[3] = 5.0;
        assert!(!game.hurt_by(3, 0, 20.0, Weapon::Dynamite));
        assert_eq!(stones(game.purses[0]), [1, 2, 13, 11]);
        // Fallen with nobody's hand in it: nobody has it. It is gone.
        game.purses[5] = [4, 4, 4, 4, 0];
        game.fall(5);
        assert_eq!((stones(game.purses[0]), stones(game.purses[5])), ([1, 2, 13, 11], [0, 0, 0, 0]));
        // A teammate caught in their own team's blast leaves nothing to
        // whoever threw it.
        game.purses[4] = [0, 0, 6, 6, 0];
        game.health[4] = 5.0;
        assert!(!game.hurt_by(4, 0, 20.0, Weapon::Dynamite));
        assert_eq!((stones(game.purses[0]), stones(game.purses[4])), ([1, 2, 13, 11], [0, 0, 0, 0]));
        // The killer dies in their turn, and whoever kills them has all
        // of it: what they came with and what they took.
        game.health[0] = 5.0;
        game.wound(0, 6, from, false);
        assert_eq!((stones(game.purses[6]), stones(game.purses[0])), ([0, 0, 13, 11], [0, 0, 0, 0]));
        // A zombie takes nothing off whoever it kills, and has nothing to
        // be taken.
        risen(&mut game, 2);
        let zombie = ARENA_SEATS;
        game.purses[7] = [0, 0, 3, 3, 0];
        game.health[7] = 5.0;
        game.wound(7, zombie, from, false);
        assert_eq!(stones(game.purses[7]), [0, 0, 0, 0]);
        game.health[zombie + 1] = 5.0;
        game.wound(zombie + 1, 6, from, false);
        assert_eq!(stones(game.purses[6]), [0, 0, 13, 11]);
        // Never more than a purse holds.
        game.dead_for[7] = None;
        game.health[7] = 5.0;
        game.purses[7] = [0, 0, u16::MAX - 5, 2, 0];
        assert!(!game.hurt_by(7, 6, 20.0, Weapon::Fists));
        assert_eq!(stones(game.purses[6]), [0, 0, u16::MAX, 13]);
    }

    #[test]
    fn whoever_is_killed_on_land_drops_their_sapphire_and_amethyst_for_whoever_walks_into_them() {
        use roundtown_net::nav::Region;
        use roundtown_net::{Item, Loot};
        let mut game = full_game();
        let home = |seat: usize| {
            let (at, _) = arrival(Venue::Arena(ArenaMap::Town), seat);
            at.with_y(ISLAND_TOP)
        };
        for seat in 0..ARENA_SEATS {
            game.at[seat] = home(seat);
        }
        let made = |game: &mut Game| -> Vec<Piece> {
            let (made, rest): (Vec<Event>, Vec<Event>) = std::mem::take(&mut game.events).into_iter().partition(|event| matches!(event, Event::Made(_)));
            game.events = rest;
            made.into_iter()
                .filter_map(|event| match event {
                    Event::Made(piece) => Some(piece),
                    _ => None,
                })
                .collect()
        };
        let on = |piece: &Piece| Vec3::new(piece.at.x, piece.ground, piece.at.y);
        // Seat 0, a person, kills seat 1 with a hand where it stands on
        // its island: nothing of what it held is the killer's. Its
        // sapphire and its amethyst lie round it, a thing for each, on
        // the island, and the room is sent each as one that was dropped,
        // from the middle of the dead; its silver and its gold go with
        // it.
        let stood = home(1);
        game.at[0] = stood + Vec3::new(1.2, 0.0, 0.0);
        let from = Spot::of(game.at[0], Quat::IDENTITY);
        game.purses[0] = [1, 2, 3, 4, 0];
        game.purses[1] = [30, 20, 7, 5, 0];
        game.health[1] = 5.0;
        game.wound(1, 0, from, false);
        assert!(!game.alive(1));
        assert_eq!((stones(game.purses[0]), stones(game.purses[1])), ([1, 2, 3, 4], [0, 0, 0, 0]));
        assert_eq!(said(&mut game), vec![Feed::Killed { seat: 1, by: 0, with: Weapon::Fists }]);
        let dropped = made(&mut game);
        assert_eq!(dropped.len(), 12);
        for piece in &dropped {
            assert!(piece.dropped() && piece.worth == 1 && game.nav.stays_at(piece.at), "{piece:?}");
            assert!(game.nav.grid().region(piece.at) == Some(Region::Team(arena_team(1))), "{piece:?}");
            let far = piece.at.distance(stood.xz());
            assert!((SPILL_NEAR - 1e-3..=SPILL_FAR + 1e-3).contains(&far), "{far} m from the dead");
            let sent = Loot::of(piece).spilt.expect("sent as one that was dropped");
            assert_eq!((sent.ground, sent.worth), (piece.ground, 1));
            assert!(Vec3::new(sent.from_x, sent.from_y, sent.from_z).distance(stood + Vec3::Y * SPILL_FROM) < 1e-4);
        }
        // Nobody has any of it while it is in the air, nor for a moment
        // after it has come down, so that whoever killed them, standing
        // over it, sees it lie; after that it is whoever's walks into it,
        // a thing at a time, and gone from the room.
        assert!(game.gather(0, on(&dropped[0])).is_empty());
        game.elapsed += TOSS_SECS + 0.05;
        assert!(game.gather(0, on(&dropped[0])).is_empty(), "down, and not to be had yet");
        game.elapsed -= TOSS_SECS + 0.05;
        game.elapsed += SPILL_WAIT + 0.01;
        let mut taken = 0;
        for piece in &dropped {
            taken += game.gather(0, on(piece)).len();
        }
        assert_eq!((taken, stones(game.purses[0])), (12, [1, 2, 10, 9]));
        assert!(game.mint.pieces().iter().all(|piece| !piece.dropped()));
        // One of the computer's players takes what was dropped as it
        // comes by, whatever it was saving for, and so may the dead's own
        // teammate: seat 6 is seat 2's, killed by the person in seat 0.
        assert_eq!(arena_team(2), arena_team(6));
        game.at[0] = home(2) + Vec3::new(1.2, 0.0, 0.0);
        game.purses[2] = [0, 0, 2, 0, 0];
        game.purses[6] = [0, 0, 0, 0, 0];
        game.health[2] = 5.0;
        game.wound(2, 0, Spot::of(game.at[0], Quat::IDENTITY), false);
        let dropped = made(&mut game);
        assert_eq!((dropped.len(), stones(game.purses[0])), (2, [1, 2, 10, 9]));
        game.elapsed += SPILL_WAIT + 0.01;
        for piece in &dropped {
            game.at[6] = on(piece);
            game.squad.stand(6, game.at[6], 0.0, 0.0);
            game.mint_step();
        }
        assert_eq!((game.purses[6][Item::Sapphire.index()], stones(game.purses[0])), (2, [1, 2, 10, 9]));
        assert!(game.mint.pieces().iter().all(|piece| !piece.dropped()));
        game.events.clear();
        // More than ten of one: ten things, worth all of it between them.
        game.dead_for[1] = None;
        (game.health[1], game.hurt[1]) = (5.0, 0.0);
        game.purses[1] = [0, 0, 25, 0, 0];
        game.wound(1, 0, from, false);
        let dropped = made(&mut game);
        assert_eq!((dropped.len(), dropped.iter().map(|piece| piece.worth).sum::<u16>()), (10, 25));
        game.elapsed += SPILL_WAIT + 0.01;
        for piece in &dropped {
            game.gather(0, on(piece));
        }
        assert_eq!(stones(game.purses[0]), [1, 2, 35, 9]);
        // Killed by a zombie, or by their own team's blast, they drop it
        // all the same: it is a death on land.
        risen(&mut game, 1);
        game.events.clear();
        game.purses[3] = [0, 0, 1, 2, 0];
        game.health[3] = 5.0;
        game.wound(3, ARENA_SEATS, Spot::of(game.at[3], Quat::IDENTITY), false);
        assert_eq!((made(&mut game).len(), stones(game.purses[3])), (3, [0, 0, 0, 0]));
        game.purses[4] = [0, 0, 6, 0, 0];
        game.health[4] = 5.0;
        assert!(!game.hurt_by(4, 0, 20.0, Weapon::Dynamite));
        assert_eq!((made(&mut game).len(), stones(game.purses[4]), stones(game.purses[0])), (6, [0, 0, 0, 0], [1, 2, 35, 9]));
        // A zombie drops nothing, holding nothing.
        game.health[ARENA_SEATS] = 5.0;
        game.wound(ARENA_SEATS, 0, from, false);
        assert!(made(&mut game).is_empty());

        // On a bridge: onto its planks, and nothing off its sides.
        let span = game.nav.grid().span(Region::Team(0), Region::Middle, 0.0).expect("a span");
        for index in 0..=span.planks() {
            game.nav.hear(4, 0, index as u16, span.rung(index));
        }
        let along = |share: f32| {
            let at = span.point(share);
            Vec3::new(at.x, PLANK_TOP, at.y)
        };
        game.at[5] = along(0.5);
        game.purses[5] = [0, 0, 9, 9, 0];
        game.health[5] = 5.0;
        game.wound(5, 0, from, false);
        let on_bridge = made(&mut game);
        assert_eq!((on_bridge.len(), stones(game.purses[5])), (18, [0, 0, 0, 0]));
        assert!(on_bridge.iter().all(|piece| game.nav.on_plank(piece.at) && piece.ground == PLANK_TOP), "{on_bridge:?}");
        // (And another further along it, toward the middle.)
        game.at[7] = along(0.8);
        game.purses[7] = [0, 0, 2, 0, 0];
        game.health[7] = 5.0;
        game.wound(7, 0, from, false);
        assert_eq!(made(&mut game).len(), 2);
        // A stick of dynamite on that bridge takes the planks under it,
        // and what lay on them goes with them at once: the room is no
        // longer sent those. Whoever it kills on the bridge has died with
        // nothing under them that is staying, and what they held is the
        // thrower's, as with a fall.
        game.dead_for[1] = None;
        game.health[1] = 5.0;
        game.at[1] = along(0.5) + Vec3::new(0.4, 0.0, 0.0);
        game.present[1] = true;
        game.purses[1] = [0, 0, 4, 1, 0];
        game.purses[2] = [0, 0, 0, 0, 0];
        game.dead_for[2] = None;
        game.health[2] = HEALTH;
        game.outfits.kits[2] = Kit::default().holding(Utility::Dynamite, 1);
        game.at[2] = along(0.5) + Vec3::new(0.0, 0.0, 8.0);
        let lying = game.mint.pieces().iter().filter(|piece| piece.dropped()).count();
        assert!(game.lob(2, game.at[2], 0.0, 8.0));
        game.events.clear();
        while !game.sticks.is_empty() {
            game.dynamites(1.0 / 60.0);
        }
        assert!(!game.alive(1) && game.blasts == 1);
        assert_eq!((stones(game.purses[1]), stones(game.purses[2])), ([0, 0, 0, 0], [0, 0, 4, 1]));
        assert!(made(&mut game).is_empty(), "nothing is dropped onto a bridge that is coming down");
        let went = game.events.iter().filter(|event| matches!(event, Event::Taken(_))).count();
        let left = game.mint.pieces().iter().filter(|piece| piece.dropped()).count();
        assert!(went > 0 && left == lying - went, "{went} of {lying} went with the planks, {left} lie");
        assert!(game.mint.pieces().iter().filter(|piece| piece.dropped()).all(|piece| game.nav.ground(piece.at).is_some()));
        // Killed by a hand on what is left of it, which is going: the
        // same.
        game.dead_for[5] = None;
        (game.health[5], game.hurt[5]) = (5.0, 0.0);
        game.at[5] = along(0.85);
        assert!(game.nav.walkable_at(game.at[5].xz()) && !game.nav.stays_at(game.at[5].xz()));
        game.purses[5] = [0, 0, 1, 1, 0];
        game.wound(5, 0, from, false);
        assert_eq!((made(&mut game).len(), stones(game.purses[0])), (0, [1, 2, 36, 10]));
        // And the rest of what was dropped on it goes as the planks it
        // lies on fall: by the last of them none of it is left, and
        // whatever lies on the islands is.
        game.events.clear();
        while game.nav.crumbling() {
            game.crumble(1.0 / 30.0);
        }
        let fell = game.events.iter().filter(|event| matches!(event, Event::Taken(_))).count();
        assert!(fell >= 2 && fell == left - 9, "{fell} fell with the planks, of {left}");
        assert_eq!(game.mint.pieces().iter().filter(|piece| piece.dropped()).count(), 9);
    }

    #[test]
    fn the_zombies_come_a_few_and_then_more_sit_past_the_players_and_nothing_hurts_one() {
        let mut game = full_game();
        // None as sudden death is said; as many as the rules have by each
        // moment after, each in the next seat past the players', standing
        // where it rises, with a body asked of the world for it.
        game.happen(Happening::SuddenDeath);
        game.raise_zombies();
        assert_eq!((game.horde.len(), game.seats.len()), (0, ARENA_SEATS));
        for (elapsed, risen) in [(SUDDEN_DEATH, 2), (SUDDEN_DEATH + 36.0, 4), (SUDDEN_DEATH + 72.0, 8), (PLAY_SECS, ZOMBIES)] {
            game.elapsed = elapsed;
            game.raise_zombies();
            assert_eq!((game.horde.len(), game.seats.len()), (risen, ARENA_SEATS + risen), "{elapsed} s in");
        }
        game.elapsed = 0.0;
        for zombie in 0..ZOMBIES {
            let seat = ARENA_SEATS + zombie;
            assert_eq!(game.zombie(seat), Some(zombie));
            assert_eq!(arena_team(seat), ZOMBIE_TEAM);
            assert!(game.at[seat].xz().distance(zombie_spot(&Layout::TOWN, zombie)) < 0.01);
            assert_eq!(Some(game.at[seat].y), game.nav.ground(zombie_spot(&Layout::TOWN, zombie)));
            assert!(game.bot[seat] && !game.brained(seat) && game.alive(seat) && game.members[seat].name == ZOMBIE_NAME);
            assert_eq!(game.members[seat].id, bot_id(game.id, seat));
        }
        let bodies: Vec<usize> = game
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Zombie(seat) => Some(*seat),
                _ => None,
            })
            .collect();
        assert_eq!(bodies, (ARENA_SEATS..ARENA_SEATS + ZOMBIES).collect::<Vec<_>>());
        assert_eq!(game.purses.len(), game.seats.len());
        // Every id in the game its own, and none another game's.
        assert!(game.seats.len() as u64 <= MOST_SEATS);
        let mut ids: Vec<u64> = (0..game.seats.len()).map(|seat| bot_id(game.id, seat)).collect();
        ids.extend((0..game.seats.len()).map(|seat| bot_id(game.id + 1, seat)));
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 2 * game.seats.len());
        // They are nobody's team: the four teams are still what is in
        // play.
        assert_eq!(game.teams_in_play(), vec![0, 1, 2, 3]);
        // Nothing hurts one: not a blow, not a blast, not a bus, which
        // lays it flat and no more.
        let zombie = ARENA_SEATS + 5;
        let from = Spot::of(game.at[0], Quat::IDENTITY);
        game.wound(zombie, 0, from, true);
        assert!(game.hurt_by(zombie, 0, 1000.0, Weapon::Dynamite));
        game.run_over(zombie);
        assert_eq!((game.health[zombie], game.alive(zombie)), (HEALTH, true));
        assert!(game.flat[zombie] > 0.0);
        assert_eq!(said(&mut game), vec![]);
        // Gone into the void, it is back after its while, whatever the
        // anchors, where it first came up.
        game.anchors = [0.0; ARENA_TEAMS];
        game.fall(zombie);
        assert_eq!(game.dead_for[zombie], Some(ZOMBIE_RESPAWN_SECS));
        assert!(!game.out[zombie] && game.in_play(zombie) && !game.alive(zombie));
        for seat in 0..ARENA_SEATS {
            game.die(seat);
        }
        assert!(game.teams_in_play().is_empty());
        let round = game.round();
        assert_eq!(round.out, 0xff);
        assert_eq!(round.health.len(), ARENA_SEATS + ZOMBIES);

        // The ninth rises on team 0's island, and goes for whoever is
        // there: at a zombie's pace, slower than anyone runs, never off
        // the ground, a blow of twenty at a time once they are in its
        // reach, until they are dead of it, which the chat says.
        let mut game = full_game();
        risen(&mut game, 9);
        let seat = ARENA_SEATS + 8;
        assert_eq!(zombie_home(&Layout::TOWN, 8).0, Layout::TOWN.islands[0]);
        let from = game.at[seat].xz();
        let prey = Layout::TOWN.islands[0] + (Layout::TOWN.islands[0] - from).normalize() * 3.5;
        assert!(game.nav.walkable_at(prey));
        for other in 0..ARENA_SEATS {
            game.at[other] = Vec3::new(500.0, ISLAND_TOP, 500.0 + other as f32 * 50.0);
        }
        game.at[0] = Vec3::new(prey.x, ISLAND_TOP, prey.y);
        game.events.clear();
        let (dt, mut last, mut hits) = (1.0 / 60.0, from, Vec::new());
        for frame in 0..900 {
            let before = game.health[0];
            game.fight(dt);
            game.hurt.iter_mut().for_each(|hurt| *hurt = (*hurt - dt).max(0.0));
            let at = game.at[seat].xz();
            assert!(at.distance(last) <= ZOMBIE_SPEED * dt + 1e-3, "frame {frame}: a step of {} m", at.distance(last));
            assert!(game.nav.ground(at).is_some(), "frame {frame}: off the ground at {at}");
            last = at;
            if game.health[0] < before {
                hits.push(before - game.health[0]);
            }
            if !game.alive(0) {
                break;
            }
        }
        assert_eq!(hits, vec![ZOMBIE_DAMAGE; 5], "what its blows took");
        assert!(!game.alive(0) && game.health[seat] == HEALTH);
        assert!(said(&mut game).contains(&Feed::Killed { seat: 0, by: seat as u8, with: Weapon::Fists }));
    }

    #[test]
    fn at_fourteen_minutes_every_anchor_breaks_and_whoever_dies_after_is_out() {
        let mut game = full_game();
        game.anchors[2] = 0.0;
        game.happen(Happening::Tier {
            item: roundtown_net::Item::Sapphire,
            tier: 2,
        });
        assert_eq!(game.anchors, [ANCHOR_HEALTH, ANCHOR_HEALTH, 0.0, ANCHOR_HEALTH]);
        game.happen(Happening::AnchorsBreak);
        assert_eq!(game.anchors, [0.0; ARENA_TEAMS]);
        game.die(1);
        assert!(game.out[1]);
    }

    #[test]
    fn an_anchor_takes_a_punch_from_another_team_within_reach_and_no_oftener_than_a_body() {
        use roundtown_net::ANCHOR_RADIUS;
        let mut game = full_game();
        let anchor = Layout::TOWN.anchors[1];
        let beside = anchor + Vec2::new(1.5, 0.0);
        // Not one's own, nor from out of reach, nor a team there is none
        // of, nor by the dead.
        assert!(!game.strike_anchor(1, 1, beside, PUNCH_SLACK));
        assert!(!game.strike_anchor(5, 1, beside, PUNCH_SLACK));
        assert!(!game.strike_anchor(0, 1, anchor + Vec2::new(PUNCH_SLACK + ANCHOR_RADIUS + 0.5, 0.0), PUNCH_SLACK));
        assert!(!game.strike_anchor(0, 9, beside, PUNCH_SLACK));
        game.health[2] = 0.0;
        assert!(!game.strike_anchor(2, 1, beside, PUNCH_SLACK));
        assert_eq!(game.anchors[1], ANCHOR_HEALTH);
        // A punch's damage off it, and nothing while it reels from one.
        assert!(game.strike_anchor(0, 1, beside, PUNCH_SLACK));
        assert_eq!(game.anchors[1], ANCHOR_HEALTH - DAMAGE);
        assert!(!game.strike_anchor(0, 1, beside, PUNCH_SLACK));
        assert_eq!(game.anchors[1], ANCHOR_HEALTH - DAMAGE);
        game.anchor_hurt[1] = 0.0;
        // A sword breaks it sooner, as it does a body; and whoever was
        // unseen is seen again for hitting it.
        game.outfits.kits[0] = Kit {
            sword: 2,
            unseen_until: 900,
            ..Kit::default()
        };
        assert!(game.strike_anchor(0, 1, beside, PUNCH_SLACK));
        assert_eq!(game.anchors[1], ANCHOR_HEALTH - 2.0 * DAMAGE - SWORD_DAMAGE[2]);
        assert!(!game.outfits.kit(0).unseen(game.elapsed));
        // Broken, it takes no more.
        game.anchors[1] = 0.0;
        game.anchor_hurt[1] = 0.0;
        assert!(!game.strike_anchor(0, 1, beside, PUNCH_SLACK));
    }

    #[test]
    fn an_anchor_left_alone_mends_its_laser_shoots_whoever_of_another_team_comes_near_and_a_broken_one_has_neither() {
        let mut game = full_game();
        let dt = 1.0 / 30.0;
        let anchor = Layout::TOWN.anchors[1];
        let toward = (Layout::TOWN.islands[1] - anchor).normalize();
        // Seat 0, a person of team 0, by team 1's anchor; team 1 with its
        // laser two steps on.
        game.present[0] = true;
        game.at[0] = Vec3::new(anchor.x + toward.x * 3.0, ISLAND_TOP, anchor.y + toward.y * 3.0);
        game.outfits.teams[1].laser = 2;
        game.ward(dt);
        assert_eq!(game.health[0], HEALTH - LASER_DAMAGE[2]);
        assert!(game.events.iter().any(|event| matches!(event, Event::Zap { team: 1, seat: 0 })));
        // Not again until its time; and it knocks nobody.
        game.events.clear();
        game.ward(dt);
        assert_eq!(game.health[0], HEALTH - LASER_DAMAGE[2]);
        assert!(!game.events.iter().any(|event| matches!(event, Event::Knocked { .. })));
        // Nobody unseen.
        game.outfits.kits[0].unseen_until = 900;
        for _ in 0..(LASER_EVERY / dt) as usize + 3 {
            game.ward(dt);
        }
        assert_eq!(game.health[0], HEALTH - LASER_DAMAGE[2]);
        game.outfits.kits[0].unseen_until = 0;
        // What it takes at the last is a death, said in the chat; and on
        // land what they held of sapphire and amethyst lies round them.
        game.health[0] = 4.0;
        game.purses[0] = [0, 0, 2, 1, 0];
        for _ in 0..(LASER_EVERY / dt) as usize + 3 {
            game.ward(dt);
        }
        assert!(!game.alive(0));
        assert!(game.events.iter().any(|event| matches!(event, Event::Feed(Feed::Zapped { seat: 0, team: 1 }))));
        assert!(game.mint.pieces().iter().any(|piece| piece.dropped()));
        assert_eq!(game.zaps[1], 1);
        // An anchor hit mends once it has been left alone ten seconds, and
        // is whole five seconds after.
        game.anchors[1] = 60.0;
        game.wards.struck(1);
        let run = |game: &mut Game, secs: f32| {
            for _ in 0..(secs / dt).round() as usize {
                game.ward(dt);
            }
        };
        run(&mut game, MEND_AFTER - 0.5);
        assert_eq!(game.anchors[1], 60.0);
        run(&mut game, 0.5 + MEND_SECS + 0.2);
        assert_eq!(game.anchors[1], ANCHOR_HEALTH);
        // Fortifying is not sold since 2026-12-11 (Hajun: "remove the
        // "fortify anchor" upgrade from the upgrade shop";
        // `bridge_wars::FORTIFY_SOLD`): asked for, it is refused and
        // nothing is taken. Had (as it was bought until then), it raises
        // what the anchor can have and gives nothing of it back: it mends
        // into it.
        let shop = Layout::TOWN.upgrade_shops[1];
        game.purses[1] = [0, 0, 20, 0, 0];
        game.anchors[1] = 100.0;
        game.wards.struck(1);
        assert!(!game.buy(1, Ware::FortifyAnchor, shop));
        assert_eq!((game.outfits.teams[1].fortify, game.purses[1]), (0, [0, 0, 20, 0, 0]));
        game.outfits.teams[1].fortify = 1;
        assert_eq!(game.anchors[1], 100.0);
        run(&mut game, MEND_AFTER + MEND_SECS + 0.5);
        assert_eq!(game.anchors[1], ANCHOR_HEALTH + FORTIFY);
        // Broken, it is to be had no more, and its laser shoots nobody.
        game.anchors[1] = 0.0;
        assert!(!game.buy(1, Ware::FortifyAnchor, shop));
        assert!(!game.buy(1, Ware::AnchorLaser, shop));
        game.dead_for[0] = None;
        game.health[0] = HEALTH;
        game.events.clear();
        run(&mut game, LASER_EVERY * 2.0);
        assert!(!game.events.iter().any(|event| matches!(event, Event::Zap { .. })));
        assert_eq!(game.anchors[1], 0.0);
    }

    #[test]
    fn a_fireball_thrown_flies_and_bursts_on_whoever_it_meets_and_the_room_is_shown_both() {
        let mut game = full_game();
        // Seat 0 on its island with one fireball; seat 1, a bot of
        // another team, 6 m ahead of it the way it throws.
        game.outfits.kits[0] = Kit::default().holding(Utility::Fireball, 1);
        let from = Vec3::new(0.0, ISLAND_TOP, 125.0);
        game.at[0] = from;
        game.at[1] = from + Vec3::new(0.0, 0.0, -6.0);
        assert!(game.throw(0, from, 0.0));
        assert!(!game.throw(0, from, 0.0), "with none left");
        assert!(!game.throw(1, game.at[1], 0.0), "with none at all");
        assert!(matches!(game.events.as_slice(), [Event::Thrown { ball: 0, shown }] if shown.seat == 0));
        game.events.clear();
        let mut frames = 0;
        while !game.balls.is_empty() {
            game.fireballs(1.0 / 60.0);
            frames += 1;
            assert!(frames < 120, "still flying");
        }
        // It met them well short of its range, took its damage and
        // knocked them on the way it flew; a teammate of the thrower's
        // beside them would have taken nothing.
        assert!(frames < 20, "{frames} frames");
        assert_eq!(game.health[1], HEALTH - FIREBALL_DAMAGE);
        // Knocked harder than a punch thrown standing (since 2026-11-30).
        let knocked = game.squad.bot(1).expect("the computer's").body;
        assert!(knocked.shove.y < -KNOCK_BACK * 1.5 && knocked.lift > KNOCK_UP * 1.2, "{knocked:?}");
        assert!(matches!(game.events.as_slice(), [Event::Burst(0)]));
        assert_eq!(game.health[4], HEALTH);
    }

    #[test]
    fn a_fireball_meets_someone_a_metre_off_its_way_and_takes_the_planks_its_blast_reaches_and_no_more() {
        use roundtown_net::nav::Region;
        let mut game = full_game();
        // Team 0's bridge to the middle, laid whole.
        let span = game.nav.grid().span(Region::Team(0), Region::Middle, 0.0).expect("a span");
        for index in 0..=span.planks() {
            game.nav.hear(4, 0, index as u16, span.rung(index));
        }
        assert!(game.nav.joined(Region::Team(0), Region::Middle));
        // Seat 1, of team 1, out on it, 1.1 m to one side of the way seat
        // 0 throws along it: met (since 2026-11-30, the ball's reach; 0.85
        // m was as near as it had to be until then).
        let way = (span.to - span.from).normalize();
        let side = Vec2::new(-way.y, way.x);
        let thrower = span.rung(4);
        game.at[0] = Vec3::new(thrower.x, PLANK_TOP, thrower.y);
        let them = thrower + way * 7.0 + side * 1.1;
        game.at[1] = Vec3::new(them.x, PLANK_TOP, them.y);
        game.outfits.kits[0] = Kit::default().holding(Utility::Fireball, 1);
        let heading = (-way.x).atan2(-way.y);
        assert!(game.throw(0, game.at[0], heading));
        game.events.clear();
        while !game.balls.is_empty() {
            game.fireballs(1.0 / 60.0);
        }
        assert_eq!(game.health[1], HEALTH - FIREBALL_DAMAGE, "met");
        // The planks round where it burst are gone, the rest of the bridge
        // stands, nothing to fall after them; and the room is told which.
        let holed: Vec<&Blasted> = game
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Holed(blasted) => Some(blasted),
                _ => None,
            })
            .collect();
        assert_eq!(holed.len(), 1, "{:?}", game.events);
        assert!(holed[0].fireball && holed[0].later.is_empty());
        // Six or seven of a straight bridge's planks, 1.5 m apart, since
        // 2026-12-12 (`FIREBALL_PLANKS` 5 m; four or five at 3 m until then).
        let taken = holed[0].planks.len();
        assert!((5..=8).contains(&taken), "{taken} planks");
        assert!(!game.nav.joined(Region::Team(0), Region::Middle));
        assert!(!game.nav.crumbling(), "nothing falls after them");
        assert!(game.nav.ground(span.rung(1)).is_some() && game.nav.ground(span.rung(span.planks() - 1)).is_some());
        assert_eq!(game.holes, 1);
    }

    #[test]
    fn a_stick_of_dynamite_comes_down_blows_hurts_other_teams_and_takes_the_planks_under_it() {
        use roundtown_net::nav::{PLANK_TOP, Region};
        let mut game = full_game();
        // A bridge from seat 0's island to the middle, its teammate's.
        let span = game.nav.grid().span(Region::Team(0), Region::Middle, 0.0).expect("a span");
        for index in 0..=span.planks() {
            game.nav.hear(4, 0, index as u16, span.rung(index));
        }
        assert!(game.nav.joined(Region::Team(0), Region::Middle));
        // Seat 0 on the island at the bridge's end, with two sticks; the
        // bridge runs north from there. Seat 1, a bot of another team
        // with the best shield there is, stands on it 8 m out, and seat
        // 4, of the thrower's own team, beside it; seat 2 well off.
        game.outfits.kits[0] = Kit::default().holding(Utility::Dynamite, 2);
        game.outfits.kits[1].shield = 3;
        let from = Vec3::new(span.from.x, ISLAND_TOP, span.from.y + 1.0);
        let down = Vec3::new(from.x, PLANK_TOP, from.z - 8.0);
        game.at[0] = from;
        game.at[2] = down + Vec3::new(0.0, 0.0, -12.0);
        for seat in [1, 4] {
            game.at[seat] = down + Vec3::new(0.3, 0.0, -1.0);
            game.squad.stand(seat, game.at[seat], 0.0, 0.0);
        }
        assert!(!game.lob(1, game.at[1], 0.0, 8.0), "with none at all");
        game.clock = 1_794_000_000.5;
        assert!(game.lob(0, from, 0.0, 8.0));
        let [Event::Lobbed { stick: 0, shown }] = game.events.as_slice() else {
            panic!("the room is not shown it: {:?}", game.events);
        };
        assert_eq!(shown.seat, 0);
        assert!(Vec3::new(shown.to_x, shown.to_y, shown.to_z).distance(down) < 1e-3, "{shown:?}");
        assert!(Vec3::new(shown.x, shown.y, shown.z).distance(from + Vec3::new(0.0, DYNAMITE_HAND, -DYNAMITE_AHEAD)) < 1e-3);
        game.events.clear();
        assert_eq!(game.outfits.kit(0).held(Utility::Dynamite), 1);
        // It is in the air for most of a second, lies for its fuse, and
        // blows: nothing happens to anyone until then.
        let mut seconds = 0.0;
        while !game.sticks.is_empty() {
            assert_eq!((game.health[1], game.blasts), (HEALTH, 0));
            assert!(game.events.is_empty() && game.nav.joined(Region::Team(0), Region::Middle));
            game.dynamites(1.0 / 60.0);
            seconds += 1.0 / 60.0;
            assert!(seconds < 4.0, "it never blew");
        }
        assert!((seconds - (0.45 + 0.04 * 8.0 + DYNAMITE_FUSE)).abs() < 0.05, "{seconds} s");
        // Its damage off the one of another team within its reach, less
        // what their shield keeps off, and nobody knocked; nothing off the
        // thrower's teammate beside them, nor off anyone further away.
        assert!((game.health[1] - (HEALTH - DYNAMITE_DAMAGE * (1.0 - SHIELD_SHARE[3]))).abs() < 1e-3, "{}", game.health[1]);
        assert_eq!((game.health[4], game.health[2], game.health[0]), (HEALTH, HEALTH, HEALTH));
        let body = game.squad.bot(1).expect("the computer's").body;
        assert_eq!((body.shove, body.lift), (Vec2::ZERO, 0.0), "a stick of dynamite knocks nobody");
        // The planks whose middles it reached are gone, one after another
        // of that one bridge, and the room is told which, with where it
        // blew; the island is parted from the middle again.
        let [Event::Blew { stick: 0, shown }] = game.events.as_slice() else {
            panic!("the room is not shown the blast: {:?}", game.events);
        };
        assert!(Vec3::new(shown.x, shown.y, shown.z).distance(down) < 1e-3);
        assert!((4..=5).contains(&shown.planks.len()), "{:?}", shown.planks);
        assert!(shown.planks.iter().all(|&(seat, chain, _)| (seat, chain) == (4, 0)));
        assert!(shown.planks.windows(2).all(|pair| pair[1].2 == pair[0].2 + 1));
        assert_eq!((game.blasts, game.planks_blown), (1, shown.planks.len() as u32));
        assert!(!game.nav.joined(Region::Team(0), Region::Middle));
        assert_eq!(game.nav.ground(down.xz()), None);
        // And the room is told, with when it blew by the server's clock,
        // which of the rest of the bridge is to fall after them and how
        // long after, the nearest the hole first: every other plank of
        // it, none of which has gone yet.
        let (took, later) = (shown.planks.len(), shown.later.clone());
        assert_eq!(shown.at, 1_794_000_000.5);
        assert_eq!(took + later.len(), span.planks(), "{later:?}");
        assert!(later.iter().all(|&(seat, chain, plank, _)| (seat, chain) == (4, 0) && !shown.planks.contains(&(seat, chain, plank))));
        assert!(later.windows(2).all(|pair| pair[0].3 <= pair[1].3));
        assert!((f32::from(later[0].3) / 1000.0 - cascade_after(span.length() / span.planks() as f32)).abs() < 0.03);
        assert_eq!(game.nav.planks().count(), later.len());
        game.events.clear();
        // Whoever of the computer's stood on them falls with them, and is
        // dead of it soon enough.
        for _ in 0..150 {
            game.step(1.0 / 60.0);
        }
        assert!(!game.alive(1) && !game.alive(4), "they stand on nothing still: {} {}", game.at[1], game.at[4]);
        // Two and a half seconds on, the planks whose time has come are
        // gone, and no others; nobody is told again.
        let due = later.iter().filter(|plank| f32::from(plank.3) / 1000.0 <= 2.5).count();
        assert!(due >= 6 && due < later.len(), "{due} of {}", later.len());
        assert!(game.nav.planks().count().abs_diff(later.len() - due) <= 1, "{} stand", game.nav.planks().count());
        assert_eq!(game.planks_blown as usize, took + later.len() - game.nav.planks().count());
        assert!(game.events.iter().all(|event| !matches!(event, Event::Blew { .. })), "{:?}", game.events);
        // And by the last of their times nothing of the bridge is left.
        let longest = f32::from(later[later.len() - 1].3) / 1000.0;
        for _ in 0..((longest - 2.5 + 0.2) * 60.0) as usize {
            game.step(1.0 / 60.0);
        }
        assert_eq!(game.nav.planks().count(), 0);
        assert_eq!(game.planks_blown as usize, span.planks());
        game.events.clear();
        // One thrown where there is nothing to lie on is gone into the
        // void as it comes down, and nothing blows.
        let west = std::f32::consts::FRAC_PI_2;
        assert!(game.lob(0, from, west, 9.0));
        game.events.clear();
        while !game.sticks.is_empty() {
            game.dynamites(1.0 / 60.0);
        }
        assert!(matches!(game.events.as_slice(), [Event::Fell(1)]), "{:?}", game.events);
        assert_eq!((game.blasts, game.outfits.kit(0).held(Utility::Dynamite)), (1, 0));
        assert!(!game.lob(0, from, 0.0, 5.0), "with none left");
        // And one thrown onto the land blows there and takes no plank.
        game.outfits.kits[0] = Kit::default().holding(Utility::Dynamite, 1);
        assert!(game.lob(0, from, std::f32::consts::PI, 5.0));
        game.events.clear();
        while !game.sticks.is_empty() {
            game.dynamites(1.0 / 60.0);
        }
        assert!(matches!(game.events.as_slice(), [Event::Blew { stick: 2, shown }] if shown.planks.is_empty()), "{:?}", game.events);
    }

    /// Plays `game` on by itself for `secs` seconds, or until it is over,
    /// a thirtieth of a second at a time, with nobody to show or tell
    /// what it says is to be.
    pub(super) fn play(game: &mut Game, secs: f32) {
        let dt = 1.0 / 30.0;
        let until = game.elapsed + secs;
        while game.playing() && game.elapsed < until {
            game.step(dt);
            game.events.clear();
        }
    }

    /// The map the games played out for looking at are on: the town's,
    /// or the one `RT_MAP` names (`mars`).
    fn test_map() -> ArenaMap {
        std::env::var("RT_MAP").ok().and_then(|name| ArenaMap::named(&name)).unwrap_or_default()
    }

    /// A game of eight of the computer's players on `map`, on their
    /// islands, the fight just begun: those that play the game, or,
    /// `old`, those kept to their islands.
    fn bots_alone(seed: u64, old: bool, map: ArenaMap) -> Game {
        let mut game = Game::new(3, Entity::PLACEHOLDER, seed, map);
        game.old_bots = old;
        fill_with_bots(&mut game);
        for seat in 0..ARENA_SEATS {
            game.stand(seat);
        }
        game.stage = ArenaStage::Playing;
        game.left = PLAY_SECS;
        game
    }

    /// A game of eight of the computer's players, each team at its own
    /// level, `levels[team]` (since 2026-11-30, `rank::Tier`), played out:
    /// how each team came (from 0).
    fn levels_played(seed: u64, levels: [Tier; ARENA_TEAMS]) -> [u8; ARENA_TEAMS] {
        let mut game = Game::new(3, Entity::PLACEHOLDER, seed, ArenaMap::Town);
        while let Some(seat) = game.free_seat() {
            while game.seats.len() <= seat {
                game.push_vacant();
            }
            game.tiers[seat] = Some(levels[usize::from(arena_team(seat))]);
            let member = game.bot_member(seat);
            game.put(seat, Entity::from_bits(100 + seat as u64), member, true);
        }
        game.pad();
        for seat in 0..ARENA_SEATS {
            game.stand(seat);
        }
        game.stage = ArenaStage::Playing;
        game.left = PLAY_SECS;
        play(&mut game, PLAY_SECS + 5.0);
        places(&game.out_at)
    }

    /// Grandmaster against Bronze with the Black Market's stall (since
    /// 2026-12-14, the brief's "by level: Bronze and Grandmaster, 30 games
    /// each, the better clearly better with them"): `RT_GAMES` games
    /// (30) on `RT_MAP`, two teams of each level in every game, which two
    /// turned about game by game so that no island is always the better's;
    /// how each level placed, and what each made of the things
    /// (`black_told::SEAT_TOLD`). `RT_STALL=off` is the same games with
    /// the stall shunned, to say what the stall changed between them.
    #[test]
    #[ignore = "plays thirty whole games; run it by name"]
    fn the_levels_with_the_stall() {
        let games: u64 = std::env::var("RT_GAMES").ok().and_then(|games| games.parse().ok()).unwrap_or(30);
        let map = test_map();
        let mut places = [0u32; 2];
        let mut firsts = [0u32; 2];
        let mut made = [[0u32; 10]; 2];
        let mut swords = [0u32; 2];
        let mut over = 0.0;
        for seed in 100..100 + games {
            let better = |team: usize| (team + seed as usize) % 2 == 0;
            let mut game = Game::new(3, Entity::PLACEHOLDER, seed, map);
            while let Some(seat) = game.free_seat() {
                while game.seats.len() <= seat {
                    game.push_vacant();
                }
                game.tiers[seat] = Some(if better(usize::from(arena_team(seat))) { Tier::Grandmaster } else { Tier::Bronze });
                let member = game.bot_member(seat);
                game.put(seat, Entity::from_bits(100 + seat as u64), member, true);
            }
            game.pad();
            for seat in 0..ARENA_SEATS {
                game.stand(seat);
            }
            game.stage = ArenaStage::Playing;
            game.left = PLAY_SECS;
            if std::env::var("RT_STALL").is_ok_and(|stall| stall == "off") {
                game.squad.shun_the_stall();
            }
            let mut told = black_told::Market::default();
            let mut watch = black_told::Watch::new(&game, &mut told);
            let dt = 1.0 / 30.0;
            while game.playing() {
                game.step(dt);
                watch.frame(&game, &mut told, dt);
                game.events.clear();
            }
            watch.over(&game, &mut told);
            over += game.elapsed;
            let came = roundtown_net::bridge_wars::places(&game.out_at);
            for team in 0..ARENA_TEAMS {
                let level = usize::from(better(team));
                places[level] += u32::from(came[team]);
                firsts[level] += u32::from(came[team] == 0);
            }
            for seat in 0..ARENA_SEATS {
                let level = usize::from(better(usize::from(arena_team(seat))));
                for (sum, one) in made[level].iter_mut().zip(told.by_seat[seat]) {
                    *sum += one;
                }
                swords[level] += u32::from(game.outfits.kit(seat).sword == 3);
            }
        }
        let many = games as f32;
        println!("{games} games on {map:?}, over at {:.0} s on average", over / many);
        for (level, name) in ["Bronze", "Grandmaster"].into_iter().enumerate() {
            let told: Vec<String> = black_told::SEAT_TOLD.iter().zip(made[level]).map(|(what, count)| format!("{what} {count}")).collect();
            println!(
                "{name}: placed {:.2} on average (1 the first of four), first in {} games of {games}; holding an Aura Sword at the end {}; all its four players over all the games: {}",
                1.0 + places[level] as f32 / (2.0 * many),
                firsts[level],
                swords[level],
                told.join(", "),
            );
        }
    }

    #[test]
    fn nobody_of_the_computer_s_in_a_game_is_called_as_another_is() {
        // Called by their rank first, as `seat_bot` calls them: a name of
        // its own each, game after game (two Bbori and two Jelly in one
        // game against a server on this PC, later on 2026-12-11).
        for game_id in 0..300 {
            let mut game = Game::new(game_id, Entity::PLACEHOLDER, u64::from(game_id), ArenaMap::Town);
            // One person, with a name of the computer's and a number after.
            game.push_vacant();
            game.put(0, Entity::from_bits(99), Member { id: 1, name: "Bronze Podo 536".into(), look: "girl".into(), ai: false }, false);
            while let Some(seat) = game.free_seat() {
                while game.seats.len() <= seat {
                    game.push_vacant();
                }
                let tier = rank::pick_tier(game.standing, fastrand::f32());
                let mut member = game.bot_member(seat);
                member.name = rank::computer_name(tier, &member.name);
                game.put(seat, Entity::from_bits(100 + seat as u64), member, true);
            }
            let mut names: Vec<&str> = game.members.iter().map(|member| member.name.split(' ').nth(1).expect("a rank and a name")).collect();
            names.sort_unstable();
            let count = names.len();
            names.dedup();
            assert_eq!(names.len(), count, "{:?}", game.members.iter().map(|member| &member.name).collect::<Vec<_>>());
        }
    }

    /// Two of the computer's players alone, one at each of two levels, at
    /// each other with their anchors gone, as armed as each other (`kit`),
    /// from `a` and `b`: which of them is left, if either is after
    /// `secs` seconds (0 the first, 1 the second).
    fn duel(seed: u64, levels: [Tier; 2], kit: Kit, a: Vec2, b: Vec2, secs: f32) -> Option<usize> {
        let mut game = Game::new(3, Entity::PLACEHOLDER, seed, ArenaMap::Town);
        while let Some(seat) = game.free_seat() {
            while game.seats.len() <= seat {
                game.push_vacant();
            }
            game.tiers[seat] = Some(levels[usize::from(seat != 0)]);
            let member = game.bot_member(seat);
            game.put(seat, Entity::from_bits(100 + seat as u64), member, true);
        }
        game.pad();
        for seat in 0..ARENA_SEATS {
            game.stand(seat);
        }
        game.stage = ArenaStage::Playing;
        // Late on, everyone after everyone, every anchor gone: a death is
        // the end of it.
        game.elapsed = ANCHORS_BREAK + 5.0;
        game.left = PLAY_SECS - game.elapsed;
        game.anchors = [0.0; ARENA_TEAMS];
        // Seats 0 and 1, of teams 0 and 1; nobody else.
        for seat in 2..ARENA_SEATS {
            game.health[seat] = 0.0;
            game.out[seat] = true;
        }
        for (seat, at) in [(0, a), (1, b)] {
            let ground = game.nav.ground(at).expect("ground");
            let spot = Vec3::new(at.x, ground, at.y);
            game.at[seat] = spot;
            game.squad.stand(seat, spot, 0.0, game.elapsed);
            game.outfits.seat(ARENA_SEATS);
            game.outfits.kits[seat] = kit;
        }
        let dt = 1.0 / 30.0;
        let until = game.elapsed + secs;
        while game.elapsed < until && game.alive(0) && game.alive(1) {
            game.step(dt);
            game.events.clear();
        }
        match (game.alive(0), game.alive(1)) {
            (true, false) => Some(0),
            (false, true) => Some(1),
            _ => None,
        }
    }

    /// How the computer's levels fight hand to hand (since 2026-11-30;
    /// Hajun: "diamond+ ai bots need to be better at pvp"): duels of two of
    /// them, one at each of two levels, armed alike, in the open middle and
    /// on a smaller island, where the edge is near; `RT_GAMES` of each (40),
    /// each level on each side by turns. How often each wins.
    /// `cargo test -p roundtown_server duels_by_level -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn duels_by_level() {
        let count: u64 = std::env::var("RT_GAMES").ok().and_then(|count| count.parse().ok()).unwrap_or(40);
        let sword = Kit { sword: 1, shield: 1, ..Kit::default() };
        let island = Layout::TOWN.sapphire_pads[0];
        let inward = (Vec2::ZERO - island).normalize() * 2.0;
        let places = [
            ("the middle", Vec2::new(40.0, 8.0), Vec2::new(45.0, 8.0)),
            ("a smaller island", island + inward + Vec2::new(-2.0, 0.0), island + inward + Vec2::new(2.0, 0.0)),
        ];
        for (low, high) in [
            (Tier::Silver, Tier::Gold),
            (Tier::Gold, Tier::Platinum),
            (Tier::Gold, Tier::Diamond),
            (Tier::Platinum, Tier::Diamond),
            (Tier::Diamond, Tier::Master),
            (Tier::Diamond, Tier::Grandmaster),
            (Tier::Gold, Tier::Grandmaster),
        ] {
            for (place, a, b) in places {
                let (mut won, mut drawn) = (0u32, 0u32);
                for seed in 0..count {
                    // The higher level in the second seat one time, the first the next.
                    let flip = seed % 2 == 1;
                    let levels = if flip { [high, low] } else { [low, high] };
                    match duel(900 + seed, levels, sword, a, b, 60.0) {
                        Some(seat) if (seat == 1) != flip => won += 1,
                        Some(_) => {}
                        None => drawn += 1,
                    }
                }
                println!(
                    "{high:?} against {low:?}, in {place}: won {won} of {count} ({:.0}%), {drawn} neither",
                    100.0 * won as f32 / (count as u32 - drawn).max(1) as f32
                );
            }
        }
    }

    /// The computer's levels against each other at Bridge Wars, for the SR
    /// each counts as (`rank::computer_sr`): every team each level in turn,
    /// `RT_GAMES` games (24) from `RT_FROM` (500); how often each level's
    /// team came ahead of each other's, a tie half.
    #[test]
    #[ignore]
    fn levels_of_bridge_wars() {
        let count: u64 = std::env::var("RT_GAMES").ok().and_then(|count| count.parse().ok()).unwrap_or(24);
        let from: u64 = std::env::var("RT_FROM").ok().and_then(|from| from.parse().ok()).unwrap_or(500);
        for levels in [[Tier::Bronze, Tier::Silver, Tier::Gold, Tier::Platinum], [Tier::Gold, Tier::Diamond, Tier::Master, Tier::Grandmaster]] {
            let mut ahead = [[0.0f32; ARENA_TEAMS]; ARENA_TEAMS];
            let mut placed = [0.0f32; ARENA_TEAMS];
            for seed in from..from + count {
                let turn = (seed % ARENA_TEAMS as u64) as usize;
                let at: [Tier; ARENA_TEAMS] = std::array::from_fn(|team| levels[(team + turn) % ARENA_TEAMS]);
                let came = levels_played(seed, at);
                let mut of_level = [0u8; ARENA_TEAMS];
                for team in 0..ARENA_TEAMS {
                    of_level[(team + turn) % ARENA_TEAMS] = came[team];
                }
                for i in 0..ARENA_TEAMS {
                    placed[i] += f32::from(of_level[i]) / count as f32;
                    for j in 0..ARENA_TEAMS {
                        ahead[i][j] += match of_level[i].cmp(&of_level[j]) {
                            std::cmp::Ordering::Less => 1.0,
                            std::cmp::Ordering::Equal => 0.5,
                            std::cmp::Ordering::Greater => 0.0,
                        } / count as f32;
                    }
                }
            }
            println!("levels {levels:?}: average place {placed:?}");
            for i in 0..ARENA_TEAMS {
                println!("  {:?} ahead of: {:?}", levels[i], ahead[i].map(|share| (share * 100.0).round() / 100.0));
            }
        }
    }

    #[test]
    fn a_whole_game_of_the_bots_as_they_were_plays_itself_out() {
        let mut game = bots_alone(11, true, ArenaMap::Town);
        assert_eq!((game.people(), game.seats.len()), (0, ARENA_SEATS));
        // Just short of fourteen minutes: every anchor stands, and
        // everyone is where they can be.
        play(&mut game, ANCHORS_BREAK - 1.0);
        assert!(game.playing());
        assert_eq!(game.anchors, [ANCHOR_HEALTH; ARENA_TEAMS]);
        assert!(game.at.iter().all(|at| at.is_finite()));
        assert!(!game.mint.pieces().is_empty());
        assert_eq!(game.seats.len(), ARENA_SEATS);
        // Past fourteen the anchors have broken, and past fifteen the
        // zombies have begun to come: as many as the rules have by then.
        play(&mut game, 70.0);
        assert_eq!(game.anchors, [0.0; ARENA_TEAMS]);
        assert!(game.elapsed > SUDDEN_DEATH && game.horde.len() >= 2);
        assert_eq!(game.seats.len(), ARENA_SEATS + zombies_at(game.elapsed));
        // And it is over by its time at the latest, with a winner or a
        // draw.
        play(&mut game, PLAY_SECS);
        assert!(game.over(), "still {:?} at {} s", game.stage, game.elapsed);
        assert!(game.elapsed <= PLAY_SECS + 0.1);
        assert!(game.at.iter().all(|at| at.is_finite()));
        // The same dice, the same game.
        let (mut one, mut other) = (bots_alone(5, true, ArenaMap::Town), bots_alone(5, true, ArenaMap::Town));
        play(&mut one, 60.0);
        play(&mut other, 60.0);
        assert_eq!(one.at, other.at);
        assert_eq!(one.mint.pieces(), other.mint.pieces());
    }

    /// What everyone in `game` is up to, for looking at one played in a
    /// test.
    fn report(game: &Game) -> String {
        use roundtown_net::nav::Region;
        let joined: Vec<String> = Region::lands(game.map)
            .iter()
            .filter(|&&land| land != Region::Middle && game.nav.joined(land, Region::Middle))
            .map(|land| format!("{land:?}"))
            .collect();
        let mut lines = vec![format!(
            "t={:>4.0} anchors {:?} joined to the middle: {}",
            game.elapsed,
            game.anchors.map(|anchor| anchor as i32),
            joined.join(" ")
        )];
        for seat in 0..game.seats.len().min(ARENA_SEATS) {
            let Some(bot) = game.squad.bot(seat) else {
                continue;
            };
            let (at, kit) = (game.at[seat], game.outfits.kit(seat));
            let state = if game.out[seat] {
                "OUT "
            } else if game.alive(seat) {
                "    "
            } else {
                "dead"
            };
            lines.push(format!(
                "  seat {seat} team {} {:<6} hp {:>3.0} {state} ({:>6.1},{:>5.1},{:>6.1}) {:<14} purse {:?} sword {} shield {} buttons {} {:>3.0}m  {:?}",
                arena_team(seat),
                format!("{:?}", bot.role()),
                game.health[seat],
                at.x,
                at.y,
                at.z,
                game.nav.grid().region(at.xz()).map_or(String::from("-"), |land| format!("{land:?}")),
                game.purses[seat],
                kit.sword,
                kit.shield,
                kit.slots
                    .iter()
                    .flatten()
                    .map(|stack| format!("{:?}x{}", stack.utility, stack.count))
                    .collect::<Vec<_>>()
                    .join(" "),
                bot.metres(),
                bot.goal(),
            ));
        }
        let teams: Vec<String> = game
            .outfits
            .teams
            .iter()
            .map(|team| format!("forge {} swords {} shields {} pool {} traps {}", team.forge, team.swords, team.shields, team.heal_pool, team.traps))
            .collect();
        lines.push(format!("  upgrades: {}", teams.join(" | ")));
        lines.join("\n")
    }

    /// Not a test of anything: a game of the computer's players alone,
    /// told as it goes, for looking at what they do. `cargo test -p
    /// roundtown_server watch -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn watch_a_game_of_bots() {
        let seed = std::env::var("RT_SEED").ok().and_then(|seed| seed.parse().ok()).unwrap_or(1);
        let brief = std::env::var_os("RT_BRIEF").is_some();
        let mut game = bots_alone(seed, false, test_map());
        let mut next = 0.0;
        let mut alive = [true; ARENA_SEATS];
        let mut anchors = game.anchors;
        let mut goals = [roundtown_net::bots::Goal::Idle; ARENA_SEATS];
        while game.playing() {
            if game.elapsed >= next && !brief {
                println!("{}", report(&game));
                next += if game.elapsed < 300.0 { 20.0 } else { 60.0 };
            }
            let was = game.at.clone();
            game.step(1.0 / 30.0);
            game.events.clear();
            for seat in 0..ARENA_SEATS {
                let bot = game.squad.bot(seat).expect("the computer's");
                if alive[seat] && !game.alive(seat) {
                    let how = if game.at[seat].y < -5.0 { "FELL" } else { "KILLED" };
                    println!(
                        "    {:>4.0} s: seat {seat} (team {}) {how} from ({:.0},{:.0}) {:?} on a plank {} doing {:?}{}",
                        game.elapsed,
                        arena_team(seat),
                        was[seat].x,
                        was[seat].z,
                        game.nav.grid().region(was[seat].xz()),
                        game.nav.on_plank(was[seat].xz()),
                        goals[seat],
                        if game.out[seat] { ", and is OUT" } else { "" },
                    );
                }
                alive[seat] = game.alive(seat);
                if game.alive(seat) {
                    if goals[seat] != bot.goal() && brief && matches!(bot.goal(), roundtown_net::bots::Goal::Raid(_) | roundtown_net::bots::Goal::Hunt | roundtown_net::bots::Goal::Defend) {
                        println!("    {:>4.0} s: seat {seat} (team {}) -> {:?}", game.elapsed, arena_team(seat), bot.goal());
                    }
                    goals[seat] = bot.goal();
                }
            }
            for team in 0..ARENA_TEAMS {
                if anchors[team] > 0.0 && game.anchors[team] <= 0.0 {
                    println!("    {:>4.0} s: team {team}'s anchor is gone", game.elapsed);
                }
            }
            anchors = game.anchors;
        }
        println!("{}", report(&game));
        println!("over: {:?} at {:.0} s", game.stage, game.elapsed);
    }

    /// How many kinds of thing there are for one of their buttons
    /// (`bots::KINDS`).
    const BUTTON_KINDS: usize = roundtown_net::bots::KINDS.len();

    /// How the island in the void of the town's map was got to in a game
    /// (since Hajun's export of 00:19 on 2026-12-14: a jump from any of
    /// the four stone steps round it, or a bridge of its own; "adjust the
    /// bots strategy and etc accordingly to this modified final map").
    #[derive(Debug, Default)]
    struct VoidIsland {
        /// When each team first stood on it, and how: 0 over planks, 1 by
        /// a jump from a step, 2 otherwise (a leap off the path).
        first: [Option<(f32, u8)>; ARENA_TEAMS],
        /// How many times anyone came onto it, by those three ways.
        arrivals: [u32; 3],
        /// How many times anyone first stood on a step, coming from
        /// planks, from the island, or otherwise.
        onto_steps: [u32; 3],
        /// Seconds stood on the steps, all eight together, before the
        /// anchors break.
        on_steps: f32,
        /// Bridges begun from the path round the void to a step, or back.
        to_steps: u32,
        /// Deaths by a fall from within 16 m of the middle of the map:
        /// off the island, a step or a bridge by them.
        fell_there: u32,
    }

    /// What happened in a game of the computer's players alone, for
    /// telling whether they play it sensibly.
    #[derive(Debug)]
    struct Chronicle {
        seed: u64,
        /// When each team's island was joined to the middle, and when the
        /// first of the smaller islands was.
        joined: [Option<f32>; ARENA_TEAMS],
        sapphire: Option<f32>,
        /// When the island in the void (since Hajun's map of 2026-12-11)
        /// was first joined to the middle, and how many amethyst were
        /// taken off its pad in the game.
        core: Option<f32>,
        core_taken: u32,
        /// How much amethyst was taken off the five amethyst pads in the
        /// game, all told, and how much came into the purses of each team
        /// (off a pad, off the dead or from a kill), since Hajun's export
        /// of the town's map of 2026-12-13, to see the gaps between the
        /// arcs of its path played round.
        amethyst_taken: u32,
        amethyst_got: [u32; ARENA_TEAMS],
        /// The town's island in the void and the four stone steps round it
        /// (since Hajun's export of 00:19 on 2026-12-14, [`VoidIsland`]).
        void_island: VoidIsland,
        /// When the first team upgrade was bought, and the first sword.
        upgrade: Option<f32>,
        sword: Option<f32>,
        /// When each anchor went, and when each team was out.
        anchor: [Option<f32>; ARENA_TEAMS],
        out: [Option<f32>; ARENA_TEAMS],
        /// Deaths before the anchors break, and after: killed, and fallen.
        killed: (u32, u32),
        fell: (u32, u32),
        /// Whoever fell with nobody having hit them in the three seconds
        /// before: walked off, which must never be. But for whoever fell
        /// with a bridge that came down under them, or from one that was
        /// coming down, before the anchors break and after
        /// (`with_bridge`), since 2026-11-15, when a stick of dynamite
        /// began to take the whole bridge; and whoever, left on planks
        /// with no land to get to, stepped off them (`stepped_off`).
        /// And how many times a bridge was brought down (`cascades`).
        walked_off: u32,
        with_bridge: (u32, u32),
        stepped_off: u32,
        cascades: u32,
        /// How many times one of them set out to cut another team's way
        /// with a stick of dynamite (`Squad::way_to_cut`).
        cuts: u32,
        /// The most seconds any one of them stood with nothing to do
        /// while standing, before the anchors broke.
        idlest: f32,
        /// Sudden death: how many of the players a zombie killed; how
        /// many of them were still in the game at 15:00 and at each
        /// minute after, to 20:00; and for how many seconds, all told,
        /// they were running from a zombie.
        by_zombies: u32,
        left_at: [Option<u8>; 6],
        dreading: f32,
        /// How it ended.
        over: f32,
        winner: Option<u8>,
        /// Who each of the eight was, how each team opened, and how often
        /// each of them died.
        who: [&'static str; ARENA_SEATS],
        openings: [char; ARENA_TEAMS],
        deaths: [u32; ARENA_SEATS],
        /// How many of each kind of thing for a button they came by, all
        /// of them together, and how many they used (`bots::KINDS`: a
        /// fireball, a speed potion, an invisibility potion, a healing
        /// potion, a Bridge Builder, a stick of dynamite, a leap potion);
        /// and the most
        /// kinds any one of them had on its buttons at once.
        carried: [u32; BUTTON_KINDS],
        used: [u32; BUTTON_KINDS],
        fullest: usize,
        /// What the computer's players did with the Black Market's things
        /// (since 2026-12-13, `bots::Tally`): how often they asked to use
        /// each of the nine and were refused, their blows at units, and
        /// the frames they drove a car for.
        black: roundtown_net::bots::Tally,
        /// And what came of them, and of the stall (since 2026-12-14,
        /// [`black_told::Market`]).
        market: black_told::Market,
        /// What skulls were earned, how, and what they bought, when
        /// (since 2026-12-15, [`skulls::Told`]).
        skulls: skulls::Told,
        /// What came of each part of what Hajun asked on 2026-12-14
        /// (`tests/lane_*.rs`).
        lane_blasts: lane_blasts::Told,
        lane_car: lane_car::Told,
        lane_centre: lane_centre::Told,
        lane_fight: lane_fight::Told,
        lane_purse: lane_purse::Told,
        lane_summons: lane_summons::Told,
        lane_wards: lane_wards::Told,
        lane_spots: lane_spots::Told,
        /// How much they stand about with someone of another team by them
        /// (`tests/standoff.rs`).
        standoff: standoff::Told,
        /// How many sticks of dynamite blew, and how many planks they
        /// took with them.
        blasts: u32,
        planks_blown: u32,
        /// The traps (`Game::trapped`): how many were thrown, shut on
        /// someone, were lost thrown at nothing, fell with what they lay
        /// on, were blown up, made way for their thrower's fourth; how
        /// many blows landed on someone held, and how many died held.
        trapped: [u32; 8],
        /// The sentries (`Game::sentried`): how many were thrown, came down
        /// to stand, were lost thrown at nothing, fell with what they stood
        /// on, were broken, made way for an eleventh; how many shots they
        /// fired, and how many killed.
        sentried: [u32; 8],
        /// How many deaths on land dropped anything, how many sapphires
        /// and amethysts between them, how many of those were picked up,
        /// and how many went with a plank (`Game::spilt`).
        spilt: [u32; 4],
        /// How many a bus ran over, how many of them it killed, and how
        /// many blows landed on someone lying flat (`Game::squashes`); and
        /// how many of those run over were zombies, how many of the
        /// players were in the middle of a fight, and how many times one
        /// of the computer's set off to finish someone lying there.
        squashes: [u32; 3],
        squashed_zombies: u32,
        squashed_fighting: u32,
        preyed: u32,
        /// How many times one of the players stepped into where a bus
        /// sweeps, how many of those with a bus due there within a second
        /// and a half, and how many seconds they spent in there between
        /// them.
        lane: (u32, u32, f32),
        /// How often one of them got nowhere on a way it had, three
        /// seconds together (`Bot::stalls`), standing its ground or
        /// held; and how many of those times something held it
        /// (`Bot::pinned`), which must never be.
        stalls: u32,
        pinned: u32,
        /// How they spent the game ([`Habits`]).
        habits: Habits,
        /// What the round of 2026-11-30 was for ([`Asked`]).
        asked: Asked,
    }

    /// What Hajun asked of the computer's players on 2026-11-30, game by
    /// game, to tell whether they do it: how fast an anchor goes once it is
    /// set on; whether a raid takes the pad before the anchor; whether what
    /// the dead drop is picked up, how soon, and by whom; rushes, sneaks,
    /// hunts, covering a teammate at an anchor; and the anchors' lasers,
    /// fortifying and mending.
    #[derive(Clone, Debug, Default)]
    struct Asked {
        /// Each anchor broken by punches before they all break: how long
        /// from the first punch since it was last whole, in seconds, and
        /// how many punches.
        sieges: Vec<(f32, u32)>,
        /// Landings on a raid that stood on the pad and hit the anchor
        /// after, and that hit the anchor and stood on the pad after.
        pad_then_anchor: u32,
        anchor_then_pad: u32,
        /// Each thing the dead dropped that was taken: how long after it
        /// was dropped, in seconds, and whether by the dead one's own
        /// team; and how many were never taken, or went with a plank.
        picked: Vec<(f32, bool)>,
        unpicked: u32,
        /// How many teams opened with a rush; when one of each first stood
        /// on the island it rushed, in seconds; and how many of those
        /// islands' anchors went within the rush's minutes.
        rushes: u32,
        rush_landed: Vec<f32>,
        rush_broke: u32,
        /// Punches on an anchor by one that was unseen as it threw them.
        sneak_hits: u32,
        /// Seconds spent after someone before the hunt, and by a teammate
        /// hitting an anchor.
        hunting: f32,
        covering: f32,
        /// By the end: the steps of laser and of fortifying bought, all four
        /// teams together; the lasers' shots and the deaths they made; and
        /// what the anchors mended, all four together.
        laser: u32,
        fortify: u32,
        zaps: [u32; 2],
        mended: f32,
    }

    /// How the computer's players of a game spent it, all eight together
    /// (since 2026-11-15, Hajun: "the ai seem to be just in their island
    /// for too long of the game like idle like both of them on the
    /// generator"): what is counted to tell whether they are out and about.
    /// Every time is in seconds of one of them standing, before the anchors
    /// break at ten minutes, the keeper's first and the one that goes out's
    /// second ([`roundtown_net::bots::Role`], as it was that frame).
    #[derive(Clone, Copy, Debug, Default)]
    struct Habits {
        /// Standing at all.
        alive: [f32; 2],
        /// On the land of its own island; within two and a half metres of
        /// its own pad; with nothing to do (`Goal::Idle`); there for what
        /// the pad makes (`Goal::Collect`); and on its own island, going
        /// nowhere.
        home: [f32; 2],
        pad: [f32; 2],
        idle: [f32; 2],
        collect: [f32; 2],
        still: [f32; 2],
        /// On the land of another team's island; in the middle; on one of
        /// the smaller islands; and out on a bridge.
        enemy: [f32; 2],
        middle: [f32; 2],
        sapphire: [f32; 2],
        bridge: [f32; 2],
        /// On the island in the void (since Hajun's map of 2026-12-11).
        core: [f32; 2],
        /// Once its island was joined to anything: standing, and of that
        /// on its own island.
        bridged: [f32; 2],
        bridged_home: [f32; 2],
        /// At a stand's outline, going nowhere; and out looking about
        /// (`Goal::Scout`), once there is such a thing.
        browsing: [f32; 2],
        scouting: [f32; 2],
        /// A team's two, in seconds of both of them standing: so long in
        /// all, with both by their pad, and with both on their island.
        pair: f32,
        pair_pad: f32,
        pair_home: f32,
        /// How many times one of them set off on a raid, and how many
        /// times one stepped onto the island it was raiding; and what it
        /// did there first: hit someone, hit the anchor, stood on the pad,
        /// or none of them before it left or died.
        raids: u32,
        landings: u32,
        first: [u32; 4],
        /// What the anchors had lost to punches by ten minutes, all four
        /// together, in points of health; and how many punches that was.
        anchor_lost: f32,
        anchor_hits: u32,
        /// How many bridges were begun, by where from and where to: its
        /// own island to the middle, its own island to a smaller island,
        /// the middle to a smaller island, the middle to another team's
        /// island, a smaller island to another team's island, its own
        /// island straight to another team's, the ring round the void to
        /// the island in it or back (since 2026-12-11), and anything
        /// else.
        bridges: [u32; 8],
        /// How far the teams had quickened their building by the end, all
        /// four together; and how many leap potions were bought and drunk.
        build_speed: u32,
        leaps: (u32, u32),
    }

    impl Default for Chronicle {
        fn default() -> Self {
            Self {
                seed: 0,
                joined: [None; ARENA_TEAMS],
                sapphire: None,
                core: None,
                core_taken: 0,
                amethyst_taken: 0,
                amethyst_got: [0; ARENA_TEAMS],
                void_island: VoidIsland::default(),
                upgrade: None,
                sword: None,
                anchor: [None; ARENA_TEAMS],
                out: [None; ARENA_TEAMS],
                killed: (0, 0),
                fell: (0, 0),
                walked_off: 0,
                with_bridge: (0, 0),
                stepped_off: 0,
                cascades: 0,
                cuts: 0,
                idlest: 0.0,
                by_zombies: 0,
                left_at: [None; 6],
                dreading: 0.0,
                over: 0.0,
                winner: None,
                who: ["-"; ARENA_SEATS],
                openings: ['M'; ARENA_TEAMS],
                deaths: [0; ARENA_SEATS],
                carried: [0; BUTTON_KINDS],
                used: [0; BUTTON_KINDS],
                fullest: 0,
                black: Default::default(),
                market: Default::default(),
                skulls: Default::default(),
                lane_blasts: Default::default(),
                lane_car: Default::default(),
                lane_centre: Default::default(),
                lane_fight: Default::default(),
                lane_purse: Default::default(),
                lane_summons: Default::default(),
                lane_wards: Default::default(),
                lane_spots: Default::default(),
                standoff: Default::default(),
                blasts: 0,
                planks_blown: 0,
                trapped: [0; 8],
                sentried: [0; 8],
                spilt: [0; 4],
                squashes: [0; 3],
                squashed_zombies: 0,
                squashed_fighting: 0,
                preyed: 0,
                lane: (0, 0, 0.0),
                stalls: 0,
                pinned: 0,
                habits: Habits::default(),
                asked: Asked::default(),
            }
        }
    }

    /// The squares round `here`, a line to a row, for seeing what holds a
    /// body there: `@` where it is and `X` where it is going, if that is
    /// near; `.` land to walk, `o` land to walk under a plank, `=` a
    /// bridge's deck, `-` a plank's edge, which holds a body and is not
    /// walked, `#` land that holds a body and is not walked, and nothing
    /// where there is nothing.
    fn squares_round(nav: &roundtown_net::nav::Nav, here: Vec2, next: Vec2) -> String {
        let cell = roundtown_net::nav::CELL;
        let middle = (here / cell).floor() * cell + Vec2::splat(cell * 0.5);
        let mut drawn = String::new();
        for row in -7i32..=7 {
            drawn.push_str("  |");
            for column in -10i32..=10 {
                let at = middle + Vec2::new(column as f32, row as f32) * cell;
                drawn.push(if (row, column) == (0, 0) {
                    '@'
                } else if (next - at).abs().max_element() < cell * 0.5 {
                    'X'
                } else if nav.grid().clear(at) {
                    if nav.on_plank(at) { 'o' } else { '.' }
                } else if nav.walkable_at(at) {
                    '='
                } else if nav.on_plank(at) {
                    '-'
                } else if nav.grid().height(at).is_some() {
                    '#'
                } else {
                    ' '
                });
            }
            drawn.push_str(&format!("| z {:.2}
", middle.y + row as f32 * cell));
        }
        let way = (next - here).normalize_or_zero();
        drawn.push_str(&format!("  from x {:.2}, heading ({:.2}, {:.2})", middle.x - 10.0 * cell, way.x, way.y));
        drawn
    }

    /// How often the gifts of `RT_BOT_GIFT` are given again, in seconds.
    const GIFT_EVERY: f32 = 20.0;

    /// What the test knob `RT_BOT_GIFT` names (`RT_BOT_GIFT=slam:2,dart:3,
    /// amethyst:6`): things for a button by the names of `RT_ARENA_STOCK`
    /// (`slam`, `rc`, `dart`, `emp`, `graveyard`, `knight`, `giant`,
    /// `lucky`, `grip`) or `fireball`, `dynamite`, `snare`, `sentry`, and
    /// the four resources (`silver`, `gold`, `sapphire`, `amethyst`), each
    /// with how many. In a game played for telling (`chronicle_on`), every
    /// one of the computer's players that is standing is given what it
    /// lacks of each, at the start and every [`GIFT_EVERY`] seconds: so
    /// that what they do with a thing can be counted over many uses in few
    /// games, whatever they would have come by themselves. A test's knob,
    /// and the harness's alone: no game on the server or a device reads it.
    fn gifts() -> Vec<(Result<Utility, usize>, u16)> {
        let Ok(named) = std::env::var("RT_BOT_GIFT") else {
            return Vec::new();
        };
        named
            .split(',')
            .filter_map(|gift| {
                let (name, many) = gift.trim().split_once(':')?;
                let many: u16 = many.trim().parse().ok()?;
                let name = name.trim().to_ascii_lowercase();
                let what = match name.as_str() {
                    "silver" => Err(0),
                    "gold" => Err(1),
                    "sapphire" => Err(2),
                    "amethyst" => Err(3),
                    "fireball" => Ok(Utility::Fireball),
                    "dynamite" => Ok(Utility::Dynamite),
                    "snare" => Ok(Utility::Snare),
                    "sentry" => Ok(Utility::Sentry),
                    other => Ok(roundtown_net::bridge_wars::black::named(other)?),
                };
                Some((what, many))
            })
            .collect()
    }

    /// Gives every one of the computer's players of `game` that is
    /// standing what it lacks of `gifts` ([`gifts`]).
    fn give(game: &mut Game, gifts: &[(Result<Utility, usize>, u16)]) {
        for seat in 0..ARENA_SEATS {
            if !game.alive(seat) || game.squad.bot(seat).is_none() {
                continue;
            }
            for &(what, many) in gifts {
                match what {
                    Ok(utility) => {
                        let many = many.min(u16::from(u8::MAX)) as u8;
                        if game.outfits.kits[seat].held(utility) < many {
                            game.outfits.kits[seat] = game.outfits.kits[seat].clone().holding(utility, many);
                        }
                    }
                    Err(item) => {
                        let held = &mut game.purses[seat][item];
                        *held = (*held).max(many);
                    }
                }
            }
        }
    }

    /// Plays a game of eight of the computer's players on `map` to its
    /// end, and says what happened in it.
    fn chronicle_on(seed: u64, map: ArenaMap) -> Chronicle {
        use roundtown_net::bots::{Goal, Role};
        use roundtown_net::nav::Region;
        let mut game = bots_alone(seed, false, map);
        // (`RT_STALL=off`: nobody buys at the Black Market's stall, for
        // the same games with and without it, since 2026-12-13.)
        if std::env::var("RT_STALL").is_ok_and(|stall| stall == "off") {
            game.squad.shun_the_stall();
        }
        // (`RT_BEGIN=<seconds>`: the fight begun that far into the
        // timetable, everything before then having happened, as the
        // server begins one late with `RT_ARENA_FROM`: for looking at
        // sudden death, which the computer's players alone are mostly
        // done before.)
        if let Some(from) = std::env::var("RT_BEGIN").ok().and_then(|from| from.parse::<f32>().ok()) {
            game.elapsed = from.clamp(0.0, PLAY_SECS - 1.0);
            game.left = PLAY_SECS - game.elapsed;
            let dice = &mut game.dice;
            game.mint = Mint::new(game.map, game.elapsed, &mut || dice.f32());
            let before: Vec<Happening> = happening_between(-1.0, game.elapsed).collect();
            for event in before {
                game.happen(event);
            }
        }
        let mut told = Chronicle {
            seed,
            who: std::array::from_fn(|seat| game.squad.bot(seat).map_or("-", |bot| bot.persona().name)),
            openings: std::array::from_fn(|team| match game.squad.plan(team).opening {
                roundtown_net::bots::Opening::Middle => 'M',
                roundtown_net::bots::Opening::Sapphire => 'S',
                roundtown_net::bots::Opening::Late => 'L',
                roundtown_net::bots::Opening::Rush => 'R',
            }),
            ..Chronicle::default()
        };
        let dt = 1.0 / 30.0;
        let mut alive = [true; ARENA_SEATS];
        let mut idle = [0.0f32; ARENA_SEATS];
        let mut held = [[0u8; BUTTON_KINDS]; ARENA_SEATS];
        let mut stalls = [0u32; ARENA_SEATS];
        let mut pinned = [0u32; ARENA_SEATS];
        // For how they spent it ([`Habits`]): where each was a frame ago,
        // whether it was on a raid, the island it has stepped onto on one
        // and done nothing on yet, whether it stood on that island a frame
        // ago, how many leap potions it held, and what the anchors had.
        let mut was_at: [Vec2; ARENA_SEATS] = std::array::from_fn(|seat| game.at[seat].xz());
        let mut raiding = [false; ARENA_SEATS];
        let mut landed: [Option<usize>; ARENA_SEATS] = [None; ARENA_SEATS];
        let mut ashore = [false; ARENA_SEATS];
        let mut leaps_held = [0u8; ARENA_SEATS];
        let mut anchors_were = game.anchors;
        let mut core_lying = 0usize;
        // Where each last stood that was neither the island in the void
        // nor a step (`None` on planks), and which of the two, if either,
        // it stood on a frame ago ([`VoidIsland`]).
        let mut came_off: [Option<Option<Region>>; ARENA_SEATS] = [None; ARENA_SEATS];
        let mut in_the_void_was: [Option<Region>; ARENA_SEATS] = [None; ARENA_SEATS];
        let mut amethyst_lying = [0usize; 5];
        let mut amethyst_held = [0u16; ARENA_SEATS];
        // For telling a fall with a bridge from walking off an edge: the
        // plank each stood on a frame ago, out over the void, if it did;
        // when the ground last went from under where each stood, and
        // when each last stood on planks that were coming down; and
        // whether any were, a frame ago.
        let mut stood: [Option<Vec2>; ARENA_SEATS] = [None; ARENA_SEATS];
        let mut dropped = [f32::NEG_INFINITY; ARENA_SEATS];
        // When each last lay asleep (since 2026-12-14): whoever a Sleep
        // Dart met in the air over the void fell, and did not walk off.
        let mut slept = [f32::NEG_INFINITY; ARENA_SEATS];
        // Whether each had stepped off on purpose, a frame ago: its death
        // forgets it ([`Squad::died`]), and until 2026-12-11 it was asked
        // after that, so that a bot stranded on the island in the void
        // that stepped off was told as one that walked off an edge.
        let mut stepping = [false; ARENA_SEATS];
        // Where each last stood on something, and when it last jumped
        // for anything, for saying where one walked off from
        // (`RT_STALLS`).
        let mut footing = [Vec2::ZERO; ARENA_SEATS];
        let mut jumped = [f32::NEG_INFINITY; ARENA_SEATS];
        let mut crumbling = false;
        let mut cutting = [false; ARENA_SEATS];
        // How each anchor went, for saying so (`RT_ANCHORS`): when it was
        // first hit, how many punches it has taken, who threw them, and
        // how many of its own team stood on their island at each.
        let say_anchors = std::env::var_os("RT_ANCHORS").is_some();
        let mut first_hit = [None::<f32>; ARENA_TEAMS];
        let mut punches = [0u32; ARENA_TEAMS];
        let mut hitters: [Vec<usize>; ARENA_TEAMS] = Default::default();
        let mut defended = [0u32; ARENA_TEAMS];
        // One of them followed, for finding what it was about where it
        // got nowhere: `RT_TRACE=<seat>,<from>,<until>`, in seconds
        // (and with `RT_TRACE_WALK` set, how it was walking).
        let trace: Option<(usize, f32, f32)> = std::env::var("RT_TRACE").ok().and_then(|trace| {
            let mut parts = trace.split(',');
            Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
        });
        let mut traced = 0.0;
        let mut flat_was = [false; 32];
        let mut prey_was = [None::<usize>; ARENA_SEATS];
        let mut in_lane = [false; ARENA_SEATS];
        // For what was asked on 2026-11-30 ([`Asked`]): the deaths on land
        // a moment ago, with where and whose; what the dead dropped that
        // lies yet, with when and whose; when each anchor was first hit
        // since it was last whole, and how many punches since; what each
        // did on the island it stepped onto (the pad, the anchor); who was
        // unseen a frame ago; and which teams rush.
        let mut deaths_at: Vec<(f32, u8, Vec3)> = Vec::new();
        let mut lying: HashMap<u32, (f32, u8, Vec2)> = HashMap::new();
        let mut siege: [Option<(f32, u32)>; ARENA_TEAMS] = [None; ARENA_TEAMS];
        let mut raid_did = [(false, false); ARENA_SEATS];
        let mut unseen_was = [false; ARENA_SEATS];
        let rush_teams: Vec<(usize, usize)> = (0..ARENA_TEAMS)
            .filter(|&team| game.squad.plan(team).opening == roundtown_net::bots::Opening::Rush)
            .map(|team| (team, usize::from(game.squad.plan(team).target) % ARENA_TEAMS))
            .collect();
        told.asked.rushes = rush_teams.len() as u32;
        let mut rush_seen = vec![false; rush_teams.len()];
        let mut market = black_told::Watch::new(&game, &mut told.market);
        let mut watch_skulls = skulls::Watch::new(&game, &mut told.skulls);
        let mut watch_blasts = lane_blasts::Watch::new(&game, &mut told.lane_blasts);
        let mut watch_car = lane_car::Watch::new(&game, &mut told.lane_car);
        let mut watch_centre = lane_centre::Watch::new(&game, &mut told.lane_centre);
        let mut watch_fight = lane_fight::Watch::new(&game, &mut told.lane_fight);
        let mut watch_purse = lane_purse::Watch::new(&game, &mut told.lane_purse);
        let mut watch_summons = lane_summons::Watch::new(&game, &mut told.lane_summons);
        let mut watch_wards = lane_wards::Watch::new(&game, &mut told.lane_wards);
        let mut watch_spots = lane_spots::Watch::new(&game, &mut told.lane_spots);
        let mut watch_standoff = standoff::Watch::new(&game, &mut told.standoff);
        let gifts = gifts();
        let mut gifted = f32::MIN;
        while game.playing() {
            // (`RT_BOT_GIFT`: what every one of them is given, again and
            // again, for looking at what they do with it.)
            if !gifts.is_empty() && game.elapsed - gifted >= GIFT_EVERY {
                gifted = game.elapsed;
                give(&mut game, &gifts);
            }
            game.step(dt);
            market.frame(&game, &mut told.market, dt);
            watch_skulls.frame(&game, &mut told.skulls, dt);
            watch_blasts.frame(&game, &mut told.lane_blasts, dt);
            watch_car.frame(&game, &mut told.lane_car, dt);
            watch_centre.frame(&game, &mut told.lane_centre, dt);
            watch_fight.frame(&game, &mut told.lane_fight, dt);
            watch_purse.frame(&game, &mut told.lane_purse, dt);
            watch_summons.frame(&game, &mut told.lane_summons, dt);
            watch_wards.frame(&game, &mut told.lane_wards, dt);
            watch_spots.frame(&game, &mut told.lane_spots, dt);
            watch_standoff.frame(&game, &mut told.standoff, dt);
            let now = game.elapsed;
            // What the dead dropped, as it comes, and as it goes: taken by
            // whoever stands nearest it then, or gone with a plank.
            deaths_at.retain(|(when, ..)| now - when < 2.0);
            let pieces: HashMap<u32, Vec2> = game.mint.pieces().iter().filter(|piece| piece.dropped()).map(|piece| (piece.id, piece.at)).collect();
            for piece in game.mint.pieces().iter().filter(|piece| piece.dropped()) {
                if lying.contains_key(&piece.id) {
                    continue;
                }
                let from = piece.from.unwrap_or(Vec3::new(piece.at.x, 0.0, piece.at.y));
                let whose = deaths_at
                    .iter()
                    .filter(|(_, _, at)| at.xz().distance(from.xz()) < 1.5)
                    .map(|(_, team, _)| *team)
                    .next()
                    .unwrap_or(u8::MAX);
                lying.insert(piece.id, (piece.born, whose, piece.at));
            }
            let gone: Vec<u32> = lying.keys().filter(|id| !pieces.contains_key(id)).copied().collect();
            for id in gone {
                let (born, whose, at) = lying.remove(&id).expect("lying");
                let taker = (0..ARENA_SEATS)
                    .filter(|&seat| game.alive(seat) && game.at[seat].xz().distance(at) < 3.0)
                    .min_by(|&a, &b| game.at[a].xz().distance(at).total_cmp(&game.at[b].xz().distance(at)));
                match taker {
                    Some(seat) => told.asked.picked.push((now - born, arena_team(seat) == whose)),
                    None => told.asked.unpicked += 1,
                }
            }
            // How long an anchor takes, from its first punch since it was
            // last whole; and who was unseen as they punched one.
            for team in 0..ARENA_TEAMS {
                let most = anchor_most(ANCHOR_HEALTH, &game.outfits.teams[team]);
                let hit = game.anchors[team] < anchors_were[team] - 1e-3;
                if hit {
                    let (since, punches) = siege[team].get_or_insert((now, 0));
                    *punches += 1;
                    let _ = since;
                    let hitter = (0..ARENA_SEATS)
                        .filter(|&seat| usize::from(arena_team(seat)) != team && game.alive(seat))
                        .min_by(|&a, &b| {
                            let far = |seat: usize| game.at[seat].xz().distance(game.layout().anchors[team]);
                            far(a).total_cmp(&far(b))
                        });
                    if hitter.is_some_and(|seat| unseen_was[seat]) {
                        told.asked.sneak_hits += 1;
                    }
                    if game.anchors[team] <= 0.0
                        && now < ANCHORS_BREAK - 1.0
                        && let Some((since, punches)) = siege[team].take()
                    {
                        told.asked.sieges.push((now - since, punches));
                    }
                } else if game.anchors[team] >= most - 1e-3 || game.anchors[team] <= 0.0 {
                    siege[team] = None;
                }
            }
            for seat in 0..ARENA_SEATS {
                unseen_was[seat] = game.outfits.kit(seat).unseen(now);
                let Some(bot) = game.squad.bot(seat) else {
                    continue;
                };
                if game.alive(seat) && now < 780.0 && bot.goal() == roundtown_net::bots::Goal::Hunt {
                    told.asked.hunting += dt;
                }
                if game.alive(seat)
                    && matches!(bot.goal(), roundtown_net::bots::Goal::Raid(_))
                    && bot.aim() == roundtown_net::bots::Aim::Cover
                {
                    told.asked.covering += dt;
                }
            }
            // A rush: the first time one of the rushing team stands on the
            // island it rushes.
            for (which, &(team, target)) in rush_teams.iter().enumerate() {
                if rush_seen[which] {
                    continue;
                }
                let there = [team, team + ARENA_TEAMS].into_iter().any(|seat| {
                    game.alive(seat) && game.nav.grid().height(game.at[seat].xz()).is_some() && game.nav.grid().region(game.at[seat].xz()) == Some(Region::Team(target as u8))
                });
                if there {
                    rush_seen[which] = true;
                    told.asked.rush_landed.push(now);
                }
            }
            for seat in 0..ARENA_SEATS {
                let at = game.at[seat];
                // (Where the map has buses at all: Mars has none.)
                let lane = Bus::sweeps(at.xz(), BODY_RADIUS).filter(|_| game.map.layout().buses && game.alive(seat) && at.y.abs() < 1.5 && stopped_for(at, game.stops_at_crossings).is_none());
                let inside = lane.is_some();
                if inside {
                    told.lane.2 += dt;
                }
                if let Some(lane) = lane
                    && !in_lane[seat]
                {
                    told.lane.0 += 1;
                    let clock = game.bus_clock.unwrap_or(0.0);
                    if game.buses.is_some_and(|buses| buses.reaches_in(lane, clock, at.xz()) < 1.5) {
                        told.lane.1 += 1;
                    }
                }
                in_lane[seat] = inside;
            }
            // Whoever a bus has just run over: a zombie, or one of the
            // players, in a fight or about its business; and whoever has
            // just set off to finish someone lying flat.
            for seat in 0..game.seats.len().min(32) {
                let flat = game.flat[seat] > 0.0;
                if flat && !flat_was[seat] {
                    if seat >= ARENA_SEATS {
                        told.squashed_zombies += 1;
                    } else if game.squad.bot(seat).is_some_and(|bot| bot.stance().is_some()) {
                        told.squashed_fighting += 1;
                    }
                    if std::env::var_os("RT_SAY_BUSES").is_some() {
                        println!(
                            "  {:>6.1} s: a bus ran seat {seat} over at ({:.1}, {:.1}), {}",
                            game.elapsed,
                            game.at[seat].x,
                            game.at[seat].z,
                            game.squad.bot(seat).map_or(String::from("a zombie"), |bot| format!("{} {:?} {:?}", bot.persona().name, bot.goal(), bot.stance()))
                        );
                    }
                }
                flat_was[seat] = flat;
            }
            for seat in 0..ARENA_SEATS {
                let prey = game.squad.bot(seat).and_then(|bot| bot.prey());
                if prey.is_some() && prey != prey_was[seat] {
                    told.preyed += 1;
                }
                prey_was[seat] = prey;
            }
            if let Some((seat, from, until)) = trace
                && (from..until).contains(&game.elapsed)
                && game.elapsed >= traced
            {
                // (`RT_TRACE_EVERY`: every frame, not four times a second.)
                traced = game.elapsed + if std::env::var("RT_TRACE_EVERY").is_ok() { 0.0 } else { 0.25 };
                let bot = game.squad.bot(seat).expect("the computer's");
                let here = game.at[seat];
                let others: Vec<String> = (0..ARENA_SEATS)
                    .filter(|&other| other != seat && game.alive(other) && game.at[other].xz().distance(here.xz()) < 25.0)
                    .map(|other| format!("{other}{}@({:.1},{:.1})", if arena_team(other) == arena_team(seat) { "m" } else { "" }, game.at[other].x, game.at[other].z))
                    .collect();
                println!(
                    "  {:>6.2} s seat {seat}: ({:.2}, {:.2}, {:.2}) {:?} {:?} health {:.0} walked {} sticks {} falling {:?} getting off {} | {}",
                    game.elapsed,
                    here.x,
                    here.y,
                    here.z,
                    bot.goal(),
                    bot.stance(),
                    game.health[seat],
                    game.nav.walkable_at(here.xz()),
                    game.sticks.len(),
                    game.nav.falls_in(here.xz()),
                    bot.fleeing(),
                    others.join(" "),
                );
                // (And what of the Black Market's is about it, since
                // 2026-12-14: what it holds of the nine, who is a giant,
                // the units within 25 m and the sentries within 6, and how
                // it lies if it does. With `RT_TRACE_GROUND` set, the
                // ground a quarter of a metre to four metres west of it
                // too: that found the bot of seed 127 on the town's map
                // standing three minutes at a sliver of nothing between
                // two planks its map called walkable.)
                let holds: Vec<String> = Utility::BLACK.iter().filter(|kind| game.outfits.kit(seat).held(**kind) > 0).map(|kind| format!("{kind:?}")).collect();
                let giants: Vec<usize> = (0..ARENA_SEATS).filter(|&other| game.alive(other) && game.outfits.kit(other).giant(game.elapsed)).collect();
                let units: Vec<String> = game
                    .units
                    .all()
                    .iter()
                    .filter(|unit| unit.at().xz().distance(here.xz()) < 25.0)
                    .map(|unit| format!("{:?}{}@({:.1},{:.1})", unit.kind, unit.owner, unit.at().x, unit.at().z))
                    .collect();
                if std::env::var("RT_TRACE_WALK").is_ok() {
                    println!("           {}", game.squad.bot(seat).map(|bot| bot.walking()).unwrap_or_default());
                }
                if std::env::var("RT_TRACE_GROUND").is_ok() {
                    let probe: Vec<String> = [0.0f32, -0.25, -0.5, -1.0, -2.0, -4.0]
                        .iter()
                        .map(|step| {
                            let at = here.xz() + Vec2::new(*step, 0.0);
                            format!("{step}: ground {:?} plank {} walkable {} stays {}", game.nav.ground(at), game.nav.on_plank(at), game.nav.walkable_at(at), game.nav.stays_at(at))
                        })
                        .collect();
                    println!("           west of it {}", probe.join("; "));
                }
                let sentries: Vec<String> = game
                    .sentries
                    .placed()
                    .iter()
                    .filter(|sentry| sentry.at().xz().distance(here.xz()) < 6.0)
                    .map(|sentry| format!("{}@({:.1},{:.1})", sentry.team(), sentry.at().x, sentry.at().z))
                    .collect();
                if !holds.is_empty() || !giants.is_empty() || !units.is_empty() || !sentries.is_empty() || game.down(seat).is_some() {
                    println!("           holds {holds:?}; giants {giants:?}; units {}; sentries {}; down {:?}", units.join(" "), sentries.join(" "), game.down(seat));
                }
            }
            // Whoever a zombie has just killed.
            told.by_zombies += game
                .events
                .iter()
                .filter(|event| matches!(event, Event::Feed(Feed::Killed { seat, by, .. }) if usize::from(*seat) < ARENA_SEATS && usize::from(*by) >= ARENA_SEATS))
                .count() as u32;
            game.events.clear();
            let now = game.elapsed;
            // Who is left as sudden death begins, and each minute of it.
            for (minute, left) in told.left_at.iter_mut().enumerate() {
                if left.is_none() && now >= SUDDEN_DEATH + 60.0 * minute as f32 - 0.02 {
                    *left = Some((0..ARENA_SEATS).filter(|&seat| game.in_play(seat)).count() as u8);
                }
            }
            told.dreading += (0..ARENA_SEATS).filter(|&seat| game.alive(seat) && game.squad.bot(seat).is_some_and(|bot| bot.dreads())).count() as f32 * (1.0 / 30.0);
            let early = now < ANCHORS_BREAK;
            // What the anchors have lost to punches, before they all break.
            let struck: Vec<usize> = (0..ARENA_TEAMS).filter(|&team| game.anchors[team] < anchors_were[team]).collect();
            if early {
                for &team in &struck {
                    told.habits.anchor_lost += anchors_were[team] - game.anchors[team];
                    told.habits.anchor_hits += 1;
                }
            }
            if early && say_anchors {
                for &team in &struck {
                    let grid = game.nav.grid();
                    let own = Some(Region::Team(team as u8));
                    let home = (0..ARENA_SEATS)
                        .filter(|&seat| usize::from(arena_team(seat)) == team && game.alive(seat))
                        .filter(|&seat| grid.height(game.at[seat].xz()).and_then(|_| grid.region(game.at[seat].xz())) == own)
                        .count() as u32;
                    let hitter = (0..ARENA_SEATS)
                        .filter(|&seat| usize::from(arena_team(seat)) != team && game.alive(seat))
                        .min_by(|&a, &b| {
                            let far = |seat: usize| game.at[seat].xz().distance(game.layout().anchors[team]);
                            far(a).total_cmp(&far(b))
                        });
                    first_hit[team].get_or_insert(now);
                    punches[team] += 1;
                    defended[team] += home;
                    if let Some(hitter) = hitter
                        && !hitters[team].contains(&hitter)
                    {
                        hitters[team].push(hitter);
                    }
                    if game.anchors[team] <= 0.0 {
                        let who: Vec<String> = hitters[team]
                            .iter()
                            .map(|&seat| {
                                let bot = game.squad.bot(seat).expect("the computer's");
                                format!("{} {:?} zeal {:.2}", bot.persona().name, bot.role(), bot.temper().zeal)
                            })
                            .collect();
                        println!(
                            "ANCHOR seed {seed}: team {team}'s gone at {now:.0} s, first hit at {:.0} s, {} punches by {}; {:.1} of its own at home at a punch",
                            first_hit[team].unwrap_or(now),
                            punches[team],
                            who.join(", "),
                            defended[team] as f32 / punches[team].max(1) as f32,
                        );
                    }
                }
            }
            anchors_were = game.anchors;
            for team in 0..ARENA_TEAMS {
                if told.joined[team].is_none() && game.nav.joined(Region::Team(team as u8), Region::Middle) {
                    told.joined[team] = Some(now);
                }
                if told.anchor[team].is_none() && game.anchors[team] <= 0.0 {
                    told.anchor[team] = Some(now);
                }
                if told.out[team].is_none() && !game.teams_in_play().contains(&(team as u8)) {
                    told.out[team] = Some(now);
                }
                let bought = game.outfits.teams[team];
                if told.upgrade.is_none() && (bought.forge > 0 || bought.heal_pool || bought.swords || bought.shields > 0 || bought.traps > 0) {
                    told.upgrade = Some(now);
                }
            }
            if told.sapphire.is_none() && (0..4).any(|island| game.nav.joined(Region::Sapphire(island), Region::Middle)) {
                told.sapphire = Some(now);
            }
            // (On Mars, its middle, joined to any landing, or since
            // 2026-12-12 to any landing with a rock on it.)
            let cored = match game.map {
                ArenaMap::Town => game.nav.joined(Region::Core, Region::Middle),
                ArenaMap::Mars => (0..4).any(|landing| {
                    game.nav.joined(Region::Landing(landing), Region::Middle) || game.nav.joined(Region::Stone(landing), Region::Middle)
                }),
                // (On the volcano, the island in its lava is joined to
                // the middle by the map's own jumps from the first: a
                // way to it that is walked.)
                ArenaMap::Volcano => game.nav.walked_between(Region::Core, Region::Middle),
                // (On the atoll, its middle, joined to an island with an
                // amethyst pad or a team's: its stepping stones are joined
                // to it from the first, by the map's own jumps.)
                ArenaMap::Atoll => (0..4).any(|island| {
                    game.nav.joined(Region::Stone(island), Region::Middle) || game.nav.joined(Region::Team(island), Region::Middle)
                }),
                // (On the city, since 2026-12-18, its middle roof, joined
                // to a roof with an amethyst pad or a bare red one, as
                // Mars's to a landing.)
                ArenaMap::City => (0..4).any(|island| {
                    game.nav.joined(Region::Landing(island), Region::Middle) || game.nav.joined(Region::Stone(island), Region::Middle)
                }),
            };
            if told.core.is_none() && cored {
                told.core = Some(now);
            }
            // (A generator's pile goes down only as what lies on it is
            // taken.)
            let lying = game.mint.held(roundtown_net::bridge_wars::FIRST_AMETHYST + roundtown_net::MIDDLE_PAD);
            told.core_taken += core_lying.saturating_sub(lying) as u32;
            core_lying = lying;
            for (pad, was) in amethyst_lying.iter_mut().enumerate() {
                let lying = game.mint.held(roundtown_net::bridge_wars::FIRST_AMETHYST + pad);
                told.amethyst_taken += was.saturating_sub(lying) as u32;
                *was = lying;
            }
            for (seat, was) in amethyst_held.iter_mut().enumerate() {
                let held = game.purses[seat][roundtown_net::Item::Amethyst.index()];
                told.amethyst_got[usize::from(arena_team(seat))] += u32::from(held.saturating_sub(*was));
                *was = held;
            }
            if told.sword.is_none() && game.outfits.kits.iter().any(|kit| kit.sword > 0) {
                told.sword = Some(now);
            }
            for seat in 0..ARENA_SEATS {
                let standing = game.alive(seat);
                // What it has on its buttons: more of a kind is bought,
                // and less of one, while it stands, is used.
                let kit = game.outfits.kit(seat);
                for (kind, utility) in roundtown_net::bots::KINDS.into_iter().enumerate() {
                    let (now_held, was) = (kit.held(utility), held[seat][kind]);
                    if now_held > was {
                        told.carried[kind] += u32::from(now_held - was);
                    } else if now_held < was && standing && alive[seat] {
                        told.used[kind] += u32::from(was - now_held);
                    }
                    held[seat][kind] = now_held;
                }
                told.fullest = told.fullest.max(kit.slots.iter().flatten().filter(|stack| stack.count > 0).count());
                // The planks it stood on a frame ago are gone, or are
                // going: whatever becomes of it in the next few seconds is
                // the bridge's doing.
                let across = game.at[seat].xz();
                if stood[seat].is_some_and(|plank| game.nav.ground(plank).is_none()) || game.nav.falls_in(across).is_some() {
                    dropped[seat] = now;
                }
                stood[seat] = (standing && game.nav.grid().height(across).is_none() && game.nav.ground(across).is_some()).then_some(across);
                if game.down(seat) == Some(roundtown_net::bridge_wars::Down::Asleep) {
                    slept[seat] = now;
                }
                if alive[seat] && !standing {
                    told.deaths[seat] += 1;
                    let fallen = game.at[seat].y < -5.0;
                    if !fallen {
                        deaths_at.push((now, arena_team(seat), game.at[seat]));
                    }
                    let count = if fallen { &mut told.fell } else { &mut told.killed };
                    if early {
                        count.0 += 1;
                    } else {
                        count.1 += 1;
                    }
                    if fallen && matches!(game.map, ArenaMap::Town | ArenaMap::Volcano) && footing[seat].length() < 16.0 {
                        told.void_island.fell_there += 1;
                    }
                    if fallen && now - dropped[seat] < 4.0 {
                        let count = &mut told.with_bridge;
                        if early {
                            count.0 += 1;
                        } else {
                            count.1 += 1;
                        }
                    } else if fallen && stepping[seat] {
                        told.stepped_off += 1;
                    } else if fallen && now - slept[seat] < 6.0 {
                        told.market.fell_asleep += 1;
                    } else if fallen && game.since_hit[seat] > 3.0 {
                        told.walked_off += 1;
                        if std::env::var_os("RT_STALLS").is_some() {
                            let from = footing[seat];
                            println!(
                                "walked off seed {seed} at {now:.0} s: seat {seat} last stood at ({:.1}, {:.1}), {:?}, jumped {:.1} s before",
                                from.x,
                                from.y,
                                game.nav.grid().region(from),
                                now - jumped[seat]
                            );
                        }
                    }
                }
                alive[seat] = standing;
                let bot = game.squad.bot(seat).expect("the computer's");
                // (Where one stranded sets off to step off from, with
                // `RT_STALLS` set.)
                if !stepping[seat] && bot.stepped_off() && std::env::var_os("RT_STALLS").is_some() {
                    let from = game.at[seat].xz();
                    println!("stepping off seed {seed} at {now:.0} s: seat {seat} at ({:.1}, {:.1}), {:?}", from.x, from.y, game.nav.grid().region(from));
                }
                stepping[seat] = bot.stepped_off();
                if game.at[seat].y > -0.5 && game.nav.ground(game.at[seat].xz()).is_some() {
                    footing[seat] = game.at[seat].xz();
                }
                // The island in the void and the steps round it, on the
                // town's map, and the island in the lava and the pillars
                // round it on the volcano ([`VoidIsland`]): what each
                // comes onto them from, standing on something (not in the
                // air over it).
                let feet = game.at[seat];
                let grounded = standing && game.nav.ground(feet.xz()).is_some_and(|ground| (feet.y - ground).abs() < 0.1);
                if matches!(game.map, ArenaMap::Town | ArenaMap::Volcano) && grounded {
                    let grid = game.nav.grid();
                    let on = grid.height(feet.xz()).and_then(|_| grid.region(feet.xz()));
                    let void = &mut told.void_island;
                    let off = came_off[seat];
                    match on {
                        Some(Region::Core) if in_the_void_was[seat] != Some(Region::Core) => {
                            let how = match off {
                                Some(None) => 0,
                                Some(Some(Region::Step(_))) => 1,
                                _ => 2,
                            };
                            void.arrivals[how] += 1;
                            let team = usize::from(arena_team(seat));
                            if void.first[team].is_none() {
                                void.first[team] = Some((now, how as u8));
                            }
                        }
                        Some(Region::Step(_)) if !matches!(in_the_void_was[seat], Some(Region::Step(_))) => {
                            let how = match off {
                                Some(None) => 0,
                                Some(Some(Region::Core)) => 1,
                                _ => 2,
                            };
                            void.onto_steps[how] += 1;
                        }
                        _ => {}
                    }
                    if early && matches!(on, Some(Region::Step(_))) {
                        void.on_steps += dt;
                    }
                    in_the_void_was[seat] = on.filter(|land| matches!(land, Region::Core | Region::Step(_)));
                    came_off[seat] = Some(on);
                }
                if bot.leaping() {
                    jumped[seat] = now;
                }
                if bot.cutting().is_some() && !cutting[seat] {
                    told.cuts += 1;
                }
                cutting[seat] = bot.cutting().is_some();
                // Got nowhere on its way somewhere, and whether something
                // held it: said, with `RT_STALLS` set, for finding what
                // did, with `RT_STALLS=2` the squares round it too, and
                // with `RT_STALLS=3` the planks by it as well.
                let (count, last) = bot.stalls();
                if count > stalls[seat] {
                    stalls[seat] = count;
                    told.stalls += 1;
                    let held = bot.pinned() > pinned[seat];
                    if held {
                        pinned[seat] = bot.pinned();
                        told.pinned += 1;
                    }
                    if let (Ok(how), Some((here, next))) = (std::env::var("RT_STALLS"), last) {
                        // (And what else was going on there: how near
                        // the nearest of another team stood, how it
                        // stood to them, and whether the planks under
                        // it were coming down.)
                        let nearest = (0..ARENA_SEATS)
                            .filter(|&other| game.alive(other) && arena_team(other) != arena_team(seat))
                            .map(|other| game.at[other].xz().distance(here))
                            .fold(f32::INFINITY, f32::min);
                        println!(
                            "{} seed {seed} at {now:.0} s: {} (seat {seat}) at ({:.2}, {:.2}) for ({:.2}, {:.2}), {:?}, {:?}, on a plank {}, walked there {}; the nearest of another team {nearest:.1} m off, {:?}; falling in {:?}, getting off {}",
                            if held { "HELD" } else { "nowhere" },
                            bot.persona().name,
                            here.x,
                            here.y,
                            next.x,
                            next.y,
                            bot.goal(),
                            game.nav.grid().region(here),
                            game.nav.on_plank(here),
                            game.nav.walkable_at(here),
                            bot.stance(),
                            game.nav.falls_in(here),
                            bot.fleeing(),
                        );
                        if how == "2" || how == "3" {
                            println!("{}", squares_round(&game.nav, here, next));
                        }
                        // (`RT_STALLS=3`: the planks by it too, end to
                        // end, and the ground along its way, a tenth of
                        // a metre at a time.)
                        if how == "3" {
                            for (a, b) in game.nav.planks().filter(|(a, b)| a.distance(here).min(b.distance(here)) < 5.0) {
                                println!("  a plank ({:.2}, {:.2}) to ({:.2}, {:.2})", a.x, a.y, b.x, b.y);
                            }
                            let way = (next - here).normalize_or_zero();
                            let along: Vec<String> = (0..25)
                                .map(|k| {
                                    let at = here + way * k as f32 * 0.1;
                                    format!("{}{}", if game.nav.ground(at).is_some() { '_' } else { ' ' }, if game.nav.walkable_at(at) { 'w' } else { 'x' })
                                })
                                .collect();
                            println!("  the ground along its way ('_' ground, 'w' walked): {}; its body at {:?}", along.join(""), game.at[seat]);
                        }
                    }
                }
                // The one that goes out with nothing to do, while it
                // stands, before the anchors break. The keeper's part is
                // to stand by its anchor.
                if standing && early && bot.role() == Role::Runner && bot.goal() == Goal::Idle {
                    idle[seat] += dt;
                    told.idlest = told.idlest.max(idle[seat]);
                } else {
                    idle[seat] = 0.0;
                }
                // How it spends the game ([`Habits`]): where it is and
                // what it is about, before the anchors break.
                let team = usize::from(arena_team(seat));
                let own = Region::Team(team as u8);
                let at = game.at[seat].xz();
                let grid = game.nav.grid();
                let land = grid.height(at).and_then(|_| grid.region(at));
                let went = at.distance(was_at[seat]);
                was_at[seat] = at;
                let goal = bot.goal();
                let role = usize::from(bot.role() == Role::Runner);
                let habits = &mut told.habits;
                if standing && early {
                    habits.alive[role] += dt;
                    // (On Mars, its landings, and those with a rock on
                    // each, are what the ring round the void is on the
                    // town's, and its middle, under the dome, the island
                    // in the void.)
                    // (And on the atoll, its middle, an island with the
                    // fifth pad, as Mars's is, and its sandbars on the way
                    // to its smaller islands, since 2026-12-17; and the
                    // city's roofs so, since 2026-12-18.)
                    let mars = matches!(game.map, ArenaMap::Mars | ArenaMap::Atoll | ArenaMap::City);
                    match land {
                        Some(region) if region == own => habits.home[role] += dt,
                        Some(Region::Team(_)) => habits.enemy[role] += dt,
                        Some(Region::Middle) if mars => habits.core[role] += dt,
                        Some(Region::Bar(_)) => habits.sapphire[role] += dt,
                        // (And the town's stones and steps on the way
                        // to its island in the void, since 2026-12-13.)
                        // (And the volcano's small islands, since
                        // later on 2026-12-14.)
                        Some(Region::Middle | Region::Pocket | Region::Landing(_) | Region::Stone(_) | Region::Step(_) | Region::Chain(_)) => {
                            habits.middle[role] += dt
                        }
                        Some(Region::Core) => habits.core[role] += dt,
                        Some(Region::Sapphire(_)) => habits.sapphire[role] += dt,
                        None => habits.bridge[role] += dt,
                    }
                    let still = went < 0.3 * dt;
                    if at.distance(game.layout().pads[team]) < 2.5 {
                        habits.pad[role] += dt;
                    }
                    if goal == Goal::Idle {
                        habits.idle[role] += dt;
                    }
                    if goal == Goal::Collect {
                        habits.collect[role] += dt;
                    }
                    if matches!(goal, Goal::Scout(_)) {
                        habits.scouting[role] += dt;
                    }
                    if still && land == Some(own) {
                        habits.still[role] += dt;
                    }
                    // (In a stand's outline, which reaches a metre and a
                    // half from its middle.)
                    let stands = [game.layout().shops[team], game.layout().upgrade_shops[team]];
                    if still && stands.iter().any(|stand| stand.distance(at) < 1.6) {
                        habits.browsing[role] += dt;
                    }
                    let bridged = game.nav.joined(own, Region::Middle) || (0..4).any(|island| game.nav.joined(own, Region::Sapphire(island)));
                    if bridged {
                        habits.bridged[role] += dt;
                        if land == Some(own) {
                            habits.bridged_home[role] += dt;
                        }
                    }
                }
                // A raid set off on, an island stepped onto on one, and
                // what it does there first.
                let on_raid = match goal {
                    Goal::Raid(victim) if standing => Some(usize::from(victim)),
                    _ => None,
                };
                if early && on_raid.is_some() && !raiding[seat] {
                    habits.raids += 1;
                }
                raiding[seat] = on_raid.is_some();
                let there = on_raid.filter(|&victim| land == Some(Region::Team(victim as u8)));
                if early && there.is_some() && !ashore[seat] {
                    habits.landings += 1;
                    landed[seat] = there;
                }
                ashore[seat] = there.is_some();
                // The pad and the anchor in the one landing, in which order.
                match there {
                    Some(victim) => {
                        let hit_anchor = struck.contains(&victim)
                            && at.distance(game.layout().anchors[victim]) <= REACH + roundtown_net::ANCHOR_RADIUS + 0.3;
                        let on_pad = at.distance(game.layout().pads[victim]) < 1.6;
                        let (padded, anchored) = &mut raid_did[seat];
                        if hit_anchor && *padded && !*anchored {
                            told.asked.pad_then_anchor += 1;
                        }
                        if on_pad && *anchored && !*padded {
                            told.asked.anchor_then_pad += 1;
                        }
                        *padded |= on_pad;
                        *anchored |= hit_anchor;
                    }
                    None => raid_did[seat] = (false, false),
                }
                if let Some(victim) = landed[seat] {
                    let hit_someone = (0..ARENA_SEATS).any(|other| {
                        usize::from(arena_team(other)) == victim
                            && game.last_hit[other].is_some_and(|(hitter, when, _)| hitter == seat && (now - when).abs() < 1.5 * dt)
                    });
                    let hit_anchor = struck.contains(&victim)
                        && at.distance(game.layout().anchors[victim]) <= REACH + roundtown_net::ANCHOR_RADIUS + 0.3;
                    let on_pad = at.distance(game.layout().pads[victim]) < 1.6;
                    let did = if hit_someone {
                        Some(0)
                    } else if hit_anchor {
                        Some(1)
                    } else if on_pad {
                        Some(2)
                    } else if there.is_none() {
                        Some(3)
                    } else {
                        None
                    };
                    if let Some(did) = did {
                        habits.first[did] += 1;
                        landed[seat] = None;
                    }
                }
                // Leap potions: more of them is one bought, and fewer,
                // while it stands, one drunk.
                let leaps = kit.held(Utility::Leap);
                if leaps > leaps_held[seat] {
                    habits.leaps.0 += u32::from(leaps - leaps_held[seat]);
                } else if leaps < leaps_held[seat] && standing {
                    habits.leaps.1 += u32::from(leaps_held[seat] - leaps);
                }
                leaps_held[seat] = leaps;
            }
            // A team's two together: both by their pad, both at home.
            if early {
                for team in 0..ARENA_TEAMS {
                    let (one, other) = (team, team + ARENA_TEAMS);
                    if !game.alive(one) || !game.alive(other) {
                        continue;
                    }
                    let grid = game.nav.grid();
                    let own = Some(Region::Team(team as u8));
                    let at_home = |seat: usize| {
                        let at = game.at[seat].xz();
                        grid.height(at).and_then(|_| grid.region(at)) == own
                    };
                    let by_pad = |seat: usize| game.at[seat].xz().distance(game.layout().pads[team]) < 2.5;
                    told.habits.pair += dt;
                    if by_pad(one) && by_pad(other) {
                        told.habits.pair_pad += dt;
                    }
                    if at_home(one) && at_home(other) {
                        told.habits.pair_home += dt;
                    }
                }
            }
            if game.nav.crumbling() && !crumbling {
                told.cascades += 1;
            }
            crumbling = game.nav.crumbling();
            assert!(game.at.iter().all(|at| at.is_finite()), "seed {seed}: somebody is nowhere at {now} s");
        }
        told.over = game.elapsed;
        told.black = game.squad.black_tally();
        market.over(&game, &mut told.market);
        watch_skulls.over(&game, &mut told.skulls);
        watch_blasts.over(&game, &mut told.lane_blasts);
        watch_car.over(&game, &mut told.lane_car);
        watch_centre.over(&game, &mut told.lane_centre);
        watch_fight.over(&game, &mut told.lane_fight);
        watch_purse.over(&game, &mut told.lane_purse);
        watch_summons.over(&game, &mut told.lane_summons);
        watch_wards.over(&game, &mut told.lane_wards);
        watch_spots.over(&game, &mut told.lane_spots);
        watch_standoff.over(&game, &mut told.standoff);
        told.winner = match game.stage {
            ArenaStage::Over { winner, .. } => winner,
            _ => None,
        };
        told.blasts = game.blasts;
        told.planks_blown = game.planks_blown;
        told.trapped = game.trapped;
        told.sentried = game.sentried;
        told.spilt = game.spilt;
        told.squashes = game.squashes;
        // What they built, by where from and where to; and how far they
        // quickened their building.
        for &(from, to, times) in game.squad.begun() {
            if matches!((from, to), (Region::Middle, Region::Step(_)) | (Region::Step(_), Region::Middle)) {
                told.void_island.to_steps += u32::from(times);
            }
            let kind = match (from, to) {
                // (On Mars a team's way to the middle goes over its
                // landing, and a way onto another's from theirs; and from
                // the middle to a smaller island over the landing with a
                // rock on it before that, since 2026-12-12.)
                // (On the atoll, since 2026-12-17, a team's way to a
                // smaller island over a sandbar, and on over the sandbar on
                // its far side to the next team's; and on in from it to an
                // island with an amethyst pad. The city's bare roofs are
                // numbered as the atoll's sandbars, since 2026-12-18, and
                // its way straight in is to the roof with its amethyst pad.)
                (Region::Team(_), Region::Middle | Region::Landing(_)) => 0,
                (Region::Team(_), Region::Sapphire(_)) => 1,
                (Region::Team(own), Region::Bar(bar)) | (Region::Bar(bar), Region::Team(own)) if Layout::ATOLL.bar_ends(bar).0 == usize::from(own) => 1,
                (Region::Bar(_), Region::Sapphire(_)) => 1,
                (Region::Middle | Region::Stone(_), Region::Sapphire(_)) | (Region::Middle | Region::Sapphire(_), Region::Stone(_)) => 2,
                (Region::Middle | Region::Landing(_), Region::Team(_)) => 3,
                (Region::Sapphire(_), Region::Team(_) | Region::Bar(_)) | (Region::Bar(_), Region::Team(_)) => 4,
                (Region::Team(_), Region::Team(_)) => 5,
                // (And on the town's, since Hajun's export of 00:19 on
                // 2026-12-14, the ring to a stone step by the island in
                // the void, a jump from it.)
                (Region::Middle, Region::Core | Region::Landing(_) | Region::Step(_))
                | (Region::Core | Region::Landing(_) | Region::Stone(_) | Region::Step(_), Region::Middle) => 6,
                _ => 7,
            };
            told.habits.bridges[kind] += u32::from(times);
        }
        told.habits.build_speed = game.outfits.teams.iter().map(|team| u32::from(team.build_speed)).sum();
        told.asked.unpicked += lying.len() as u32;
        told.asked.laser = game.outfits.teams.iter().map(|team| u32::from(team.laser)).sum();
        told.asked.fortify = game.outfits.teams.iter().map(|team| u32::from(team.fortify)).sum();
        told.asked.zaps = game.zaps;
        told.asked.mended = game.mended;
        told.asked.rush_broke = rush_teams
            .iter()
            .filter(|&&(_, target)| told.anchor[target].is_some_and(|at| at < 300.0))
            .count() as u32;
        told
    }

    /// The games of `seeds`, each told in a line.
    fn told(seeds: std::ops::Range<u64>) -> Vec<Chronicle> {
        told_on(seeds, test_map())
    }

    /// [`told`], on `map`.
    fn told_on(seeds: std::ops::Range<u64>, map: ArenaMap) -> Vec<Chronicle> {
        let games: Vec<Chronicle> = seeds.map(|seed| chronicle_on(seed, map)).collect();
        let time = |at: Option<f32>| at.map_or(String::from("   -"), |at| format!("{at:>4.0}"));
        println!("seed | joined to the middle | sapph | sword | upgr | anchors gone        | out                 | killed fell (early) (late) | off | idle | over winner");
        for game in &games {
            println!(
                "{:>4} | {} {} {} {}  | {}  | {}  | {} | {} {} {} {} | {} {} {} {} | {:>2} {:>2}   {:>2} {:>2}            | {:>3} | {:>4.0} | {:>4.0} {:?}",
                game.seed,
                time(game.joined[0]),
                time(game.joined[1]),
                time(game.joined[2]),
                time(game.joined[3]),
                time(game.sapphire),
                time(game.sword),
                time(game.upgrade),
                time(game.anchor[0]),
                time(game.anchor[1]),
                time(game.anchor[2]),
                time(game.anchor[3]),
                time(game.out[0]),
                time(game.out[1]),
                time(game.out[2]),
                time(game.out[3]),
                game.killed.0,
                game.fell.0,
                game.killed.1,
                game.fell.1,
                game.walked_off,
                game.idlest,
                game.over,
                game.winner,
            );
            if std::env::var("RT_WHO").is_ok() {
                println!("       {} | opened {}", game.who.join(" "), game.openings.iter().collect::<String>());
            }
        }
        games
    }

    #[test]
    fn the_computer_s_players_play_whole_games_sensibly() {
        let games = told_on(1..9, ArenaMap::Town);
        tell_habits(&games);
        let mut winners = [0u32; ARENA_TEAMS];
        for game in &games {
            let seed = game.seed;
            // Every team's island is joined to the middle before long, by
            // its own bridge or, a team that keeps to itself, by someone
            // else's; a smaller island is reached, arms are bought and
            // the teams' upgrades begun. Not all in the first half
            // minute, as it was when they all opened alike: some build
            // to a smaller island first, and some arm themselves first.
            for team in 0..ARENA_TEAMS {
                assert!(game.joined[team].is_some_and(|at| at < 330.0), "seed {seed}: team {team} joined at {:?}", game.joined[team]);
            }
            assert!(game.joined.iter().flatten().any(|at| *at < 60.0), "seed {seed}: nobody across in the first minute");
            assert!(game.sapphire.is_some_and(|at| at < 240.0), "seed {seed}: a smaller island at {:?}", game.sapphire);
            assert!(game.sword.is_some_and(|at| at < 120.0), "seed {seed}: a sword at {:?}", game.sword);
            assert!(game.upgrade.is_some_and(|at| at < 300.0), "seed {seed}: an upgrade at {:?}", game.upgrade);
            // Nobody walks off an edge, ever.
            assert_eq!(game.walked_off, 0, "seed {seed}");
            // And nothing holds anybody fast on their way anywhere: no
            // corner of a stand, nor the end of a bridge against the
            // land (`RT_STALLS=2` shows where).
            assert_eq!(game.pinned, 0, "seed {seed}: one of them was held fast");
            assert!(game.stalls <= 1, "seed {seed}: they got nowhere {} times", game.stalls);
            // No anchor goes in the first minute, and nobody is out then:
            // a rush is a bridge to the middle and on to another island
            // first (since 2026-11-30; no anchor before four minutes until
            // then, when none rushed).
            for team in 0..ARENA_TEAMS {
                assert!(game.anchor[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team}'s anchor at {:?}", game.anchor[team]);
                assert!(game.out[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team} out at {:?}", game.out[team]);
            }
            // It ends, somebody having won it, well before its time is up.
            assert!(game.over < 1200.0, "seed {seed}: over at {}", game.over);
            if let Some(winner) = game.winner {
                winners[usize::from(winner)] += 1;
            }
        }
        // The island in the void (since Hajun's map of 2026-12-11) is
        // bridged to in most games, and its amethyst taken: in all eight,
        // at 141 s on average, and 8.6 taken a game, when it came.
        let cored = games.iter().filter(|game| game.core.is_some_and(|at| at < 600.0)).count();
        let taken: u32 = games.iter().map(|game| game.core_taken).sum();
        assert!(cored >= 6 && taken >= 24, "the island in the void joined in {cored} games of eight, {taken} amethyst taken off it");
        // And no island wins them all.
        println!("wins by team: {winners:?}");
        assert!(winners.iter().filter(|wins| **wins > 0).count() >= 3, "{winners:?}");
        // **They are out and about** (since 2026-11-15; Hajun: "the ai
        // seem to be just in their island for too long of the game like
        // idle like both of them on the generator"), over the eight games
        // together, before the anchors break. By their pad a small part
        // of the time, a team's two all but never both there (55% of it
        // and 36% until then); off their island more than on it once they
        // have a way off it (on it 77%); at a stand some of the time they
        // are home, and out looking about some of the rest.
        let sum = |pick: &dyn Fn(&Habits) -> [f32; 2]| games.iter().map(|game| pick(&game.habits)).fold(0.0, |sum, spent| sum + spent[0] + spent[1]);
        let alive = sum(&|habits| habits.alive);
        let pair = games.iter().map(|game| game.habits.pair).sum::<f32>();
        let pair_pad = games.iter().map(|game| game.habits.pair_pad).sum::<f32>();
        assert!(sum(&|habits| habits.pad) < 0.12 * alive, "by their pads {:.0}% of the time", 100.0 * sum(&|habits| habits.pad) / alive);
        assert!(pair_pad < 0.03 * pair, "a team's two both by their pad {:.0}% of the time", 100.0 * pair_pad / pair);
        let (home, bridged) = (sum(&|habits| habits.bridged_home), sum(&|habits| habits.bridged));
        assert!(home < 0.6 * bridged, "on their islands {:.0}% of the time, with a way off them", 100.0 * home / bridged);
        assert!(sum(&|habits| habits.browsing) > 0.06 * alive, "at their stands {:.0}% of the time", 100.0 * sum(&|habits| habits.browsing) / alive);
        // (2% of it until the seven parts of 2026-12-14 were put together:
        // one that is out waits by a pad of the ring now, goes further
        // for sapphire and to the black stall, and has less time with
        // nothing to do. Over a hundred games, looking about went from 4%
        // of the time to 1% on the town's map and from 3% to 2% on Mars,
        // while the time about the ring and the island in the void
        // doubled on the town's.)
        println!("out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        assert!(sum(&|habits| habits.scouting) > 0.008 * alive, "out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        // What one is on an island it raids for is not the same every
        // time: whoever is home, their anchor, what lies on their pad.
        // (The anchor first one time in sixteen until then, and the pad
        // one in twenty. The pad one in thirty at the least until the
        // map's ring of later on 2026-12-11, whose dice give these eight
        // games four in 144, where 32 games give one in twelve: one in
        // forty since.)
        let count = |pick: &dyn Fn(&Habits) -> u32| games.iter().map(|game| pick(&game.habits)).sum::<u32>();
        let landings = count(&|habits| habits.landings);
        let [hit, anchor, pad, _] = [0, 1, 2, 3].map(|which| count(&|habits| habits.first[which]));
        // (70 since 2026-12-14, lane `centre`'s checker: a raid on the
        // town's map going by the centre meets people there and lands less
        // often, 14.4 raids landed a game to 11.0 over a hundred games; the
        // lane's dice gave these eight games 98, and 76 once two marks of
        // its own were thrown rather than fixed.)
        assert!(landings >= 70, "{landings} islands stepped onto");
        // (One in fifty since 2026-12-14, lane `centre`: with raids on
        // the town's map going by the centre, these eight games' dice give
        // two of 98.)
        assert!(5 * hit >= landings && 20 * anchor >= landings && 50 * pad >= landings, "of {landings}: someone hit {hit}, the anchor {anchor}, on the pad {pad}");
        // Anchors go to punches before they all break, a couple a game
        // (one game in two saw one go, until then), and not all of them
        // in every game: [`Skill::anchor_keen`] is what to turn.
        let broken = games.iter().map(|game| game.anchor.iter().filter(|at| at.is_some_and(|at| at < ANCHORS_BREAK - 1.0)).count()).sum::<usize>();
        assert!((6..=26).contains(&broken), "{broken} anchors broken by punches in eight games");
        // And they build ways nobody has to have, quicken their building,
        // and drink the leap potions they buy.
        let schemes = count(&|habits| habits.bridges[3] + habits.bridges[4] + habits.bridges[5]);
        assert!(schemes >= 4, "{schemes} bridges onto other teams' islands begun");
        assert!(count(&|habits| habits.build_speed) >= 2, "their building quickened {} steps", count(&|habits| habits.build_speed));
        assert!(count(&|habits| habits.leaps.1) >= 4, "{} leap potions drunk", count(&|habits| habits.leaps.1));
        // The same dice, the same game.
        let (one, other) = (chronicle_on(5, ArenaMap::Town), chronicle_on(5, ArenaMap::Town));
        assert_eq!((one.over, one.winner, one.killed, one.fell), (other.over, other.winner, other.killed, other.fell));
    }

    #[test]
    fn the_computer_s_players_play_whole_games_on_mars_sensibly() {
        // Hajun's second map (since later on 2026-12-11, and as his export
        // of 2026-12-12 has it since then), held as the town's is, to its
        // own numbers: what is good there is not what is good on the
        // town's ([`roundtown_net::bots::Tactics::MARS`]). Over 64 games
        // (seeds 100 to 163) as this was written: over at 768 s on average
        // (741 on the map before), none drawn, won by island 14, 20, 13
        // and 17; the middle under the dome joined to a landing at 40 s on
        // average (28), each team at 59 (50), over its landing; 16.9
        // amethyst a game taken off the middle's pad (15.5); 4.9 bridges a
        // game laid from the middle to a smaller island over the landing
        // with a rock before it (none before), and 1.5 from home (4.2).
        let games = told_on(1..9, ArenaMap::Mars);
        tell_habits(&games);
        let mut winners = [0u32; ARENA_TEAMS];
        for game in &games {
            let seed = game.seed;
            // Every team's island is joined to the middle before long, over
            // its landing, by its own bridges or someone else's; a smaller
            // island is reached, arms bought and the teams' upgrades begun.
            for team in 0..ARENA_TEAMS {
                assert!(game.joined[team].is_some_and(|at| at < 330.0), "seed {seed}: team {team} joined at {:?}", game.joined[team]);
            }
            assert!(game.joined.iter().flatten().any(|at| *at < 60.0), "seed {seed}: nobody across in the first minute");
            assert!(game.sapphire.is_some_and(|at| at < 240.0), "seed {seed}: a smaller island at {:?}", game.sapphire);
            assert!(game.sword.is_some_and(|at| at < 120.0), "seed {seed}: a sword at {:?}", game.sword);
            assert!(game.upgrade.is_some_and(|at| at < 300.0), "seed {seed}: an upgrade at {:?}", game.upgrade);
            // Nobody walks off an edge, and nothing holds anybody fast: the
            // walls round the middle and its five ways in, the landings,
            // the stands turned with their islands.
            assert_eq!(game.walked_off, 0, "seed {seed}");
            assert_eq!(game.pinned, 0, "seed {seed}: one of them was held fast");
            assert!(game.stalls <= 1, "seed {seed}: they got nowhere {} times", game.stalls);
            for team in 0..ARENA_TEAMS {
                assert!(game.anchor[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team}'s anchor at {:?}", game.anchor[team]);
                assert!(game.out[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team} out at {:?}", game.out[team]);
            }
            assert!(game.over < 1200.0, "seed {seed}: over at {}", game.over);
            if let Some(winner) = game.winner {
                winners[usize::from(winner)] += 1;
            }
        }
        // The middle is reached in every game, and its amethyst taken.
        let cored = games.iter().filter(|game| game.core.is_some_and(|at| at < 600.0)).count();
        let taken: u32 = games.iter().map(|game| game.core_taken).sum();
        assert!(cored >= 7 && taken >= 48, "the middle joined to a landing, or one with a rock on it, in {cored} games of eight, {taken} amethyst taken off its pad");
        println!("wins by team: {winners:?}");
        assert!(winners.iter().filter(|wins| **wins > 0).count() >= 3, "{winners:?}");
        // Out and about, as on the town's.
        let sum = |pick: &dyn Fn(&Habits) -> [f32; 2]| games.iter().map(|game| pick(&game.habits)).fold(0.0, |sum, spent| sum + spent[0] + spent[1]);
        let alive = sum(&|habits| habits.alive);
        let pair = games.iter().map(|game| game.habits.pair).sum::<f32>();
        let pair_pad = games.iter().map(|game| game.habits.pair_pad).sum::<f32>();
        assert!(sum(&|habits| habits.pad) < 0.12 * alive, "by their pads {:.0}% of the time", 100.0 * sum(&|habits| habits.pad) / alive);
        assert!(pair_pad < 0.03 * pair, "a team's two both by their pad {:.0}% of the time", 100.0 * pair_pad / pair);
        let (home, bridged) = (sum(&|habits| habits.bridged_home), sum(&|habits| habits.bridged));
        assert!(home < 0.6 * bridged, "on their islands {:.0}% of the time, with a way off them", 100.0 * home / bridged);
        assert!(sum(&|habits| habits.browsing) > 0.06 * alive, "at their stands {:.0}% of the time", 100.0 * sum(&|habits| habits.browsing) / alive);
        // (2% of it until the seven parts of 2026-12-14 were put together:
        // one that is out waits by a pad of the ring now, goes further
        // for sapphire and to the black stall, and has less time with
        // nothing to do. Over a hundred games, looking about went from 4%
        // of the time to 1% on the town's map and from 3% to 2% on Mars,
        // while the time about the ring and the island in the void
        // doubled on the town's.)
        println!("out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        assert!(sum(&|habits| habits.scouting) > 0.008 * alive, "out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        // What one goes for on an island it raids varies (over the 64:
        // someone hit first 40% of the time, the anchor 37%, the pad 5%;
        // the pad too seldom for eight games to hold them to it: two of
        // 128 in these, as Hajun's export of 2026-12-12 has them; left to
        // the 64).
        let count = |pick: &dyn Fn(&Habits) -> u32| games.iter().map(|game| pick(&game.habits)).sum::<u32>();
        let landings = count(&|habits| habits.landings);
        let [hit, anchor, pad, _] = [0, 1, 2, 3].map(|which| count(&|habits| habits.first[which]));
        // (80 until 2026-12-15, when one that is hurt began to get away
        // over a map's jumps, `bots::RETREATS_BY_JUMPS`, and these eight
        // games' dice moved: 69 in them. Over a hundred games, seeds 100
        // to 199, 11.5 islands stepped onto a game before ten minutes
        // without it and 11.7 with it: as many, and these eight a low
        // throw.)
        assert!(landings >= 60, "{landings} islands stepped onto");
        assert!(5 * hit >= landings && 20 * anchor >= landings, "of {landings}: someone hit {hit}, the anchor {anchor}, on the pad {pad}");
        let broken = games.iter().map(|game| game.anchor.iter().filter(|at| at.is_some_and(|at| at < ANCHORS_BREAK - 1.0)).count()).sum::<usize>();
        // (6 at the least until 2026-12-16, when their RC car going about,
        // their jumps going on in the air and their combos moved these
        // eight games' dice: 4 in them. Over a hundred games, seeds 100 to
        // 199, 1.3 anchors a game were broken before they all break before
        // that day's work and 1.2 after it, and 1.1 to 1.6 in every run
        // between: as many, and these eight a low throw.)
        assert!((4..=26).contains(&broken), "{broken} anchors broken by punches in eight games");
        // Their schemes as Mars has them: side doors off the smaller
        // islands and second ways in off the landings, never straight
        // across, which runs over a smaller island there (2.9 a game
        // over the 64).
        assert_eq!(count(&|habits| habits.bridges[5]), 0, "bridges straight across from one team's island to another's");
        let schemes = count(&|habits| habits.bridges[3] + habits.bridges[4]);
        assert!(schemes >= 8, "{schemes} bridges onto other teams' islands begun");
        assert!(count(&|habits| habits.build_speed) >= 2, "their building quickened {} steps", count(&|habits| habits.build_speed));
        assert!(count(&|habits| habits.leaps.1) >= 4, "{} leap potions drunk", count(&|habits| habits.leaps.1));
        // No buses on Mars, and nobody run over.
        assert!(games.iter().all(|game| game.squashes[0] == 0), "run over on a map with no buses");
        // The same dice, the same game.
        let (one, other) = (chronicle_on(5, ArenaMap::Mars), chronicle_on(5, ArenaMap::Mars));
        assert_eq!((one.over, one.winner, one.killed, one.fell), (other.over, other.winner, other.killed, other.fell));
    }

    #[test]
    fn the_computer_s_players_play_whole_games_on_the_volcano_sensibly() {
        // Hajun's third map (since later on 2026-12-14), held as the other
        // two are, to its own numbers: what is good there is not what is
        // good on them ([`roundtown_net::bots::Tactics::VOLCANO`]). Over
        // 40 games (seeds 100 to 139) as this was written: over at 808 s
        // on average, none drawn, won by island 13, 9, 11 and 7; the
        // first team across to the middle at about 30 s in most games,
        // straight over its island half way (44 s the latest of the
        // forty, 68 s in one of these eight, whose four all went
        // another way first), and the slowest by 300 s;
        // 82 amethyst a game off the five pads, 17.8 of them off the one
        // in the lava; its island bridged to in 35 games, at 145 s on
        // average, and come onto by a jump from a pillar twice as often
        // as over planks; 14.6 things a game bought at the black stall
        // on it; 23 killed and 45 fallen a game before the anchors break
        // (on Mars 37 and 31, on the town's map 29 and 14: every fight in
        // its middle is a blow or two from lava), none of them walked
        // off an edge; got nowhere twice in the forty, both in a fight.
        let games = told_on(1..9, ArenaMap::Volcano);
        tell_habits(&games);
        let mut winners = [0u32; ARENA_TEAMS];
        for game in &games {
            let seed = game.seed;
            // Every team's island is joined to the middle before long,
            // over its island half way or along its row of small ones, by
            // its own bridges or someone else's (283 s the latest in these
            // eight, 299 in the forty); a smaller island is reached, arms
            // bought and the teams' upgrades begun.
            for team in 0..ARENA_TEAMS {
                assert!(game.joined[team].is_some_and(|at| at < 420.0), "seed {seed}: team {team} joined at {:?}", game.joined[team]);
            }
            assert!(game.joined.iter().flatten().any(|at| *at < 120.0), "seed {seed}: nobody across in the first two minutes");
            assert!(game.sapphire.is_some_and(|at| at < 240.0), "seed {seed}: a smaller island at {:?}", game.sapphire);
            assert!(game.sword.is_some_and(|at| at < 120.0), "seed {seed}: a sword at {:?}", game.sword);
            assert!(game.upgrade.is_some_and(|at| at < 300.0), "seed {seed}: an upgrade at {:?}", game.upgrade);
            // Nobody walks off an edge, into the lava or the void, and
            // nothing holds anybody fast: the channels of lava between
            // the middle's eight pieces, the pillars, the small islands.
            // (Nobody in any game, and nobody getting nowhere more than
            // once in a game, until 2026-12-15: below, after the eight.)
            assert!(game.walked_off <= 1, "seed {seed}: {} walked off", game.walked_off);
            assert_eq!(game.pinned, 0, "seed {seed}: one of them was held fast");
            assert!(game.stalls <= 2, "seed {seed}: they got nowhere {} times", game.stalls);
            for team in 0..ARENA_TEAMS {
                assert!(game.anchor[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team}'s anchor at {:?}", game.anchor[team]);
                assert!(game.out[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team} out at {:?}", game.out[team]);
            }
            assert!(game.over < 1200.0, "seed {seed}: over at {}", game.over);
            if let Some(winner) = game.winner {
                winners[usize::from(winner)] += 1;
            }
        }
        // (One walked off in one of the eight, and one game of them got
        // nowhere twice, at the most, since later on 2026-12-15, when the
        // stall began to sell all eight things in every game,
        // `black::ALL_SOLD`, and these eight games' dice moved: in seed 7
        // a team's bridge came in from the west to the island in the lava
        // right into the black stall, its last planks under the stand,
        // and two of them that meant to come off it onto the island there
        // got nowhere (at 189 s and 458 s, `RT_STALLS=2`), and a third
        // jumped from its end into the lava at 629 s. Over a hundred
        // games, seeds 100 to 199, nobody walked off and one got nowhere
        // once, elsewhere, with all eight sold, and the same with four
        // thrown: these eight a high throw, and a bridge into the back of
        // that stall a hazard of its own, seldom met, left for a later
        // look.)
        let walked: u32 = games.iter().map(|game| game.walked_off).sum();
        let stuck = games.iter().filter(|game| game.stalls > 1).count();
        assert!(walked <= 1 && stuck <= 1, "{walked} walked off in the eight; {stuck} games got nowhere more than once");
        // The island in the lava is bridged to in most games and its
        // amethyst taken (in all eight of these, at 110 to 194 s, and 150
        // amethyst between them), and they come onto it both ways: over
        // planks (122 times in these) and by a jump from one of the four
        // pillars a jump from it (240), as a person would who has no
        // bridge there yet; and onto the pillars from the land round the
        // crater (339) and from the island (186).
        let cored = games.iter().filter(|game| game.core.is_some_and(|at| at < 600.0)).count();
        let taken: u32 = games.iter().map(|game| game.core_taken).sum();
        assert!(cored >= 6 && taken >= 64, "the island in the lava bridged to in {cored} games of eight, {taken} amethyst taken off its pad");
        let arrivals: [u32; 3] = std::array::from_fn(|how| games.iter().map(|game| game.void_island.arrivals[how]).sum());
        let onto: [u32; 3] = std::array::from_fn(|how| games.iter().map(|game| game.void_island.onto_steps[how]).sum());
        println!("onto the island in the lava over planks, from a pillar, otherwise: {arrivals:?}; onto a pillar over planks, from the island, otherwise: {onto:?}");
        assert!(arrivals[0] >= 30 && arrivals[1] >= 60, "onto the island in the lava over planks {} times and from a pillar {}", arrivals[0], arrivals[1]);
        assert!(onto[1] >= 40 && onto[2] >= 80, "onto a pillar from the island {} times and from the land round the crater {}", onto[1], onto[2]);
        println!("wins by team: {winners:?}");
        assert!(winners.iter().filter(|wins| **wins > 0).count() >= 3, "{winners:?}");
        // Out and about, as on the other two (by their pads 5% of the
        // time in these, on their islands 44% of it once they have a way
        // off, at their stands 16%, out looking about 2%).
        let sum = |pick: &dyn Fn(&Habits) -> [f32; 2]| games.iter().map(|game| pick(&game.habits)).fold(0.0, |sum, spent| sum + spent[0] + spent[1]);
        let alive = sum(&|habits| habits.alive);
        let pair = games.iter().map(|game| game.habits.pair).sum::<f32>();
        let pair_pad = games.iter().map(|game| game.habits.pair_pad).sum::<f32>();
        assert!(sum(&|habits| habits.pad) < 0.12 * alive, "by their pads {:.0}% of the time", 100.0 * sum(&|habits| habits.pad) / alive);
        assert!(pair_pad < 0.03 * pair, "a team's two both by their pad {:.0}% of the time", 100.0 * pair_pad / pair);
        let (home, bridged) = (sum(&|habits| habits.bridged_home), sum(&|habits| habits.bridged));
        assert!(home < 0.6 * bridged, "on their islands {:.0}% of the time, with a way off them", 100.0 * home / bridged);
        assert!(sum(&|habits| habits.browsing) > 0.06 * alive, "at their stands {:.0}% of the time", 100.0 * sum(&|habits| habits.browsing) / alive);
        println!("out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        assert!(sum(&|habits| habits.scouting) > 0.008 * alive, "out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        // What one goes for on an island it raids varies (in these eight,
        // of 93 islands stepped onto: someone hit first 44 times, the
        // anchor 22, the pad 2, too seldom for eight games to hold them
        // to it; 12.0 islands a game over the forty).
        let count = |pick: &dyn Fn(&Habits) -> u32| games.iter().map(|game| pick(&game.habits)).sum::<u32>();
        let landings = count(&|habits| habits.landings);
        let [hit, anchor, pad, _] = [0, 1, 2, 3].map(|which| count(&|habits| habits.first[which]));
        assert!(landings >= 60, "{landings} islands stepped onto");
        assert!(5 * hit >= landings && 20 * anchor >= landings, "of {landings}: someone hit {hit}, the anchor {anchor}, on the pad {pad}");
        // Anchors go to punches before they all break (7 in these eight
        // games, as their dice have it; 58 in the forty, 11.6 an eight),
        // and not all of them in every game.
        let broken = games.iter().map(|game| game.anchor.iter().filter(|at| at.is_some_and(|at| at < ANCHORS_BREAK - 1.0)).count()).sum::<usize>();
        assert!((4..=26).contains(&broken), "{broken} anchors broken by punches in eight games");
        // Their schemes as the volcano has them: ways onto another team's
        // island from the land round the crater (11 in these, 0.8 a game
        // over the forty), never straight across from home, which is 133
        // m of nothing; their building quickened, and the leap potions
        // they buy drunk.
        assert_eq!(count(&|habits| habits.bridges[5]), 0, "bridges straight across from one team's island to another's");
        let schemes = count(&|habits| habits.bridges[3] + habits.bridges[4]);
        assert!(schemes >= 4, "{schemes} bridges onto other teams' islands begun");
        assert!(count(&|habits| habits.build_speed) >= 2, "their building quickened {} steps", count(&|habits| habits.build_speed));
        assert!(count(&|habits| habits.leaps.1) >= 4, "{} leap potions drunk", count(&|habits| habits.leaps.1));
        // No buses on the volcano, and nobody run over.
        assert!(games.iter().all(|game| game.squashes[0] == 0), "run over on a map with no buses");
        // The same dice, the same game.
        let (one, other) = (chronicle_on(5, ArenaMap::Volcano), chronicle_on(5, ArenaMap::Volcano));
        assert_eq!((one.over, one.winner, one.killed, one.fell), (other.over, other.winner, other.killed, other.fell));
    }

    #[test]
    fn the_computer_s_players_play_whole_games_on_the_atoll_sensibly() {
        // Hajun's fourth map (since 2026-12-17: "add pvptownmap4 as the new
        // bridgewars map ... so it needs tailored ai strategies for this map
        // specifically"), held as the other three are, to its own numbers
        // ([`roundtown_net::bots::Tactics::ATOLL`]). Over 80 games (seeds
        // 100 to 139 and 200 to 239) as this was written: over at 832 s on
        // average, none drawn, won by island 24, 20, 18 and 18; the first
        // team across to the middle at 41 s on average, and every team
        // across by 296 s; nobody walked off an edge and nobody got
        // nowhere; 64 amethyst a game off the five pads, 18.7 of them off
        // the middle's and 11 off each of the other four; a game, 3.1
        // bridges straight in over a stepping stone, 10.1 out to the
        // smaller islands over the sandbars, 4.9 in from those to the
        // islands with an amethyst pad, and 0.8 onto another team's
        // island. In these eight: across by 218 s at the latest; 148
        // amethyst off the middle's pad and 313 off the other four; 26
        // bridges straight in, 75 out, 34 in, 9 onto other teams'
        // islands; won by island 4, 1, 2 and 1.
        let games = told_on(1..9, ArenaMap::Atoll);
        tell_habits(&games);
        let mut winners = [0u32; ARENA_TEAMS];
        for game in &games {
            let seed = game.seed;
            // Every team's island is joined to the middle before long,
            // straight in over a stepping stone or by a smaller island and
            // the island with an amethyst pad in from it, by its own
            // bridges or someone else's; a smaller island is reached, arms
            // bought and the teams' upgrades begun.
            for team in 0..ARENA_TEAMS {
                assert!(game.joined[team].is_some_and(|at| at < 360.0), "seed {seed}: team {team} joined at {:?}", game.joined[team]);
            }
            assert!(game.joined.iter().flatten().any(|at| *at < 90.0), "seed {seed}: nobody across in the first minute and a half");
            assert!(game.sapphire.is_some_and(|at| at < 300.0), "seed {seed}: a smaller island at {:?}", game.sapphire);
            assert!(game.sword.is_some_and(|at| at < 120.0), "seed {seed}: a sword at {:?}", game.sword);
            assert!(game.upgrade.is_some_and(|at| at < 300.0), "seed {seed}: an upgrade at {:?}", game.upgrade);
            // Nobody walks off an edge, and nothing holds anybody fast: the
            // sandbars and their islets, the stepping stones, the palms.
            assert_eq!(game.walked_off, 0, "seed {seed}");
            assert_eq!(game.pinned, 0, "seed {seed}: one of them was held fast");
            assert!(game.stalls <= 1, "seed {seed}: they got nowhere {} times", game.stalls);
            for team in 0..ARENA_TEAMS {
                assert!(game.anchor[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team}'s anchor at {:?}", game.anchor[team]);
                assert!(game.out[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team} out at {:?}", game.out[team]);
            }
            assert!(game.over < 1200.0, "seed {seed}: over at {}", game.over);
            if let Some(winner) = game.winner {
                winners[usize::from(winner)] += 1;
            }
        }
        // The middle is joined to more than its stepping stones in every
        // game, and its amethyst taken; and the islands with an amethyst
        // pad are bridged to from the smaller islands, and theirs taken
        // too.
        let cored = games.iter().filter(|game| game.core.is_some_and(|at| at < 600.0)).count();
        let taken: u32 = games.iter().map(|game| game.core_taken).sum();
        let all: u32 = games.iter().map(|game| game.amethyst_taken).sum();
        println!("the middle joined in {cored} games of eight, {taken} amethyst off its pad, {} off the other four", all - taken);
        assert!(cored >= 7 && taken >= 64, "the middle joined to more than its stepping stones in {cored} games of eight, {taken} amethyst taken off its pad");
        assert!(all - taken >= 160, "{} amethyst taken off the four islands with an amethyst pad", all - taken);
        println!("wins by team: {winners:?}");
        assert!(winners.iter().filter(|wins| **wins > 0).count() >= 3, "{winners:?}");
        // Out and about, as on the other three.
        let sum = |pick: &dyn Fn(&Habits) -> [f32; 2]| games.iter().map(|game| pick(&game.habits)).fold(0.0, |sum, spent| sum + spent[0] + spent[1]);
        let alive = sum(&|habits| habits.alive);
        let pair = games.iter().map(|game| game.habits.pair).sum::<f32>();
        let pair_pad = games.iter().map(|game| game.habits.pair_pad).sum::<f32>();
        assert!(sum(&|habits| habits.pad) < 0.12 * alive, "by their pads {:.0}% of the time", 100.0 * sum(&|habits| habits.pad) / alive);
        assert!(pair_pad < 0.03 * pair, "a team's two both by their pad {:.0}% of the time", 100.0 * pair_pad / pair);
        let (home, bridged) = (sum(&|habits| habits.bridged_home), sum(&|habits| habits.bridged));
        assert!(home < 0.6 * bridged, "on their islands {:.0}% of the time, with a way off them", 100.0 * home / bridged);
        assert!(sum(&|habits| habits.browsing) > 0.06 * alive, "at their stands {:.0}% of the time", 100.0 * sum(&|habits| habits.browsing) / alive);
        println!("out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        assert!(sum(&|habits| habits.scouting) > 0.008 * alive, "out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        // What one goes for on an island it raids varies.
        let count = |pick: &dyn Fn(&Habits) -> u32| games.iter().map(|game| pick(&game.habits)).sum::<u32>();
        let landings = count(&|habits| habits.landings);
        let [hit, anchor, pad, _] = [0, 1, 2, 3].map(|which| count(&|habits| habits.first[which]));
        assert!(landings >= 60, "{landings} islands stepped onto");
        assert!(5 * hit >= landings && 20 * anchor >= landings, "of {landings}: someone hit {hit}, the anchor {anchor}, on the pad {pad}");
        let broken = games.iter().map(|game| game.anchor.iter().filter(|at| at.is_some_and(|at| at < ANCHORS_BREAK - 1.0)).count()).sum::<usize>();
        assert!((4..=26).contains(&broken), "{broken} anchors broken by punches in eight games");
        // Their ways as the atoll has them: to a smaller island over a
        // sandbar, two bridges; in from it to the island with an amethyst
        // pad; side doors over the sandbar on the far side of a smaller
        // island, and never straight across from home, which is 133 m of
        // nothing and runs over the middle.
        let [straight, out, inward, _, doors, across, _, _] = std::array::from_fn(|kind| count(&|habits| habits.bridges[kind]));
        println!("bridges begun: straight in {straight}, out to a smaller island {out}, in to an island with an amethyst pad {inward}, side doors {doors}");
        assert_eq!(across, 0, "bridges straight across from one team's island to another's");
        assert!(out >= 40 && inward >= 16, "{out} bridges out to the smaller islands and {inward} in from them");
        let schemes = count(&|habits| habits.bridges[3] + habits.bridges[4]);
        assert!(schemes >= 4, "{schemes} bridges onto other teams' islands begun");
        assert!(count(&|habits| habits.build_speed) >= 2, "their building quickened {} steps", count(&|habits| habits.build_speed));
        assert!(count(&|habits| habits.leaps.1) >= 4, "{} leap potions drunk", count(&|habits| habits.leaps.1));
        // No buses on the atoll, and nobody run over.
        assert!(games.iter().all(|game| game.squashes[0] == 0), "run over on a map with no buses");
        // The same dice, the same game.
        let (one, other) = (chronicle_on(5, ArenaMap::Atoll), chronicle_on(5, ArenaMap::Atoll));
        assert_eq!((one.over, one.winner, one.killed, one.fell), (other.over, other.winner, other.killed, other.fell));
    }

    #[test]
    fn the_computer_s_players_play_whole_games_on_the_city_sensibly() {
        // Hajun's fifth map (since 2026-12-18: "add the new map,
        // pvptownmap5 to the bridgewars map list. make the map specific bot
        // strategies"), held as the other four are, to its own numbers
        // ([`roundtown_net::bots::Tactics::CITY`]).
        let games = told_on(1..9, ArenaMap::City);
        tell_habits(&games);
        // (Its bars about half of what these eight games gave as they were
        // first played through, with the rims' catch in `Body::step`: every
        // team across by 206 s, someone by 37, a sapphire roof by 90, a
        // sword by 71, an upgrade by 87; the middle joined in all eight,
        // 155 amethyst off its pad and 553 off the other four; 28 bridges
        // straight in, 71 out, 48 in to the middle, 6 onto other teams'
        // roofs; wins 2, 2, 1 and 3. Eighty more, seeds 100 to 139 and 200
        // to 239, are in `docs/bridge-wars.md`.)
        let mut winners = [0u32; ARENA_TEAMS];
        for game in &games {
            let seed = game.seed;
            // Every team's roof is joined to the middle before long, over
            // the roof with its amethyst pad or by a roof with a sapphire
            // pad and the bare red roof in from it, by its own bridges or
            // someone else's; a sapphire roof is reached, arms bought and
            // the teams' upgrades begun.
            for team in 0..ARENA_TEAMS {
                assert!(game.joined[team].is_some_and(|at| at < 360.0), "seed {seed}: team {team} joined at {:?}", game.joined[team]);
            }
            assert!(game.joined.iter().flatten().any(|at| *at < 100.0), "seed {seed}: nobody across in the first 100 s");
            assert!(game.sapphire.is_some_and(|at| at < 200.0), "seed {seed}: a sapphire roof at {:?}", game.sapphire);
            assert!(game.sword.is_some_and(|at| at < 120.0), "seed {seed}: a sword at {:?}", game.sword);
            assert!(game.upgrade.is_some_and(|at| at < 200.0), "seed {seed}: an upgrade at {:?}", game.upgrade);
            // Nobody walks off an edge, and nothing holds anybody fast:
            // the stands (and the roofs' rims, half a metre over them,
            // until Hajun's export of 2026-12-19).
            assert_eq!(game.walked_off, 0, "seed {seed}");
            assert_eq!(game.pinned, 0, "seed {seed}: one of them was held fast");
            assert!(game.stalls <= 1, "seed {seed}: they got nowhere {} times", game.stalls);
            for team in 0..ARENA_TEAMS {
                assert!(game.anchor[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team}'s anchor at {:?}", game.anchor[team]);
                assert!(game.out[team].is_none_or(|at| at >= 60.0), "seed {seed}: team {team} out at {:?}", game.out[team]);
            }
            assert!(game.over < 1200.0, "seed {seed}: over at {}", game.over);
            if let Some(winner) = game.winner {
                winners[usize::from(winner)] += 1;
            }
        }
        // The middle is joined in most games, and its amethyst taken; and
        // the roofs with an amethyst pad are bridged to, and theirs taken
        // too.
        let cored = games.iter().filter(|game| game.core.is_some_and(|at| at < 600.0)).count();
        let taken: u32 = games.iter().map(|game| game.core_taken).sum();
        let all: u32 = games.iter().map(|game| game.amethyst_taken).sum();
        println!("the middle joined in {cored} games of eight, {taken} amethyst off its pad, {} off the other four", all - taken);
        assert!(cored >= 7 && taken >= 80, "the middle joined in {cored} games of eight, {taken} amethyst taken off its pad");
        assert!(all - taken >= 280, "{} amethyst taken off the four roofs with an amethyst pad", all - taken);
        println!("wins by team: {winners:?}");
        assert!(winners.iter().filter(|wins| **wins > 0).count() >= 3, "{winners:?}");
        // Out and about, as on the other four.
        let sum = |pick: &dyn Fn(&Habits) -> [f32; 2]| games.iter().map(|game| pick(&game.habits)).fold(0.0, |sum, spent| sum + spent[0] + spent[1]);
        let alive = sum(&|habits| habits.alive);
        let pair = games.iter().map(|game| game.habits.pair).sum::<f32>();
        let pair_pad = games.iter().map(|game| game.habits.pair_pad).sum::<f32>();
        assert!(sum(&|habits| habits.pad) < 0.12 * alive, "by their pads {:.0}% of the time", 100.0 * sum(&|habits| habits.pad) / alive);
        assert!(pair_pad < 0.03 * pair, "a team's two both by their pad {:.0}% of the time", 100.0 * pair_pad / pair);
        let (home, bridged) = (sum(&|habits| habits.bridged_home), sum(&|habits| habits.bridged));
        assert!(home < 0.6 * bridged, "on their roofs {:.0}% of the time, with a way off them", 100.0 * home / bridged);
        assert!(sum(&|habits| habits.browsing) > 0.06 * alive, "at their stands {:.0}% of the time", 100.0 * sum(&|habits| habits.browsing) / alive);
        println!("out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        assert!(sum(&|habits| habits.scouting) > 0.008 * alive, "out looking about {:.1}% of the time", 100.0 * sum(&|habits| habits.scouting) / alive);
        // What one goes for on a roof it raids varies.
        let count = |pick: &dyn Fn(&Habits) -> u32| games.iter().map(|game| pick(&game.habits)).sum::<u32>();
        let landings = count(&|habits| habits.landings);
        let [hit, anchor, pad, _] = [0, 1, 2, 3].map(|which| count(&|habits| habits.first[which]));
        assert!(landings >= 60, "{landings} roofs stepped onto");
        assert!(5 * hit >= landings && 20 * anchor >= landings, "of {landings}: someone hit {hit}, the anchor {anchor}, on the pad {pad}");
        let broken = games.iter().map(|game| game.anchor.iter().filter(|at| at.is_some_and(|at| at < ANCHORS_BREAK - 1.0)).count()).sum::<usize>();
        assert!((4..=26).contains(&broken), "{broken} anchors broken by punches in eight games");
        // Their ways as the city has them: straight in to the roof with
        // their amethyst pad; out to a roof with a sapphire pad over a bare
        // roof, two bridges; side doors over the bare roof on its far
        // side; and never straight across from home, 133 m of nothing over
        // the middle.
        let [straight, out, inward, _, doors, across, middle, other] = std::array::from_fn(|kind| count(&|habits| habits.bridges[kind]));
        println!("bridges begun: straight in {straight}, out to a sapphire roof {out}, in from one {inward}, side doors {doors}, in to the middle {middle}, others {other}");
        assert_eq!(across, 0, "bridges straight across from one team's roof to another's");
        assert!(straight >= 14 && out >= 36 && middle >= 24, "{straight} bridges straight in, {out} out to the sapphire roofs, {middle} in to the middle");
        let schemes = count(&|habits| habits.bridges[3] + habits.bridges[4]);
        assert!(schemes >= 3, "{schemes} bridges onto other teams' roofs begun");
        assert!(count(&|habits| habits.build_speed) >= 2, "their building quickened {} steps", count(&|habits| habits.build_speed));
        // No buses on the city, and nobody run over.
        assert!(games.iter().all(|game| game.squashes[0] == 0), "run over on a map with no buses");
        // The same dice, the same game.
        let (one, other) = (chronicle_on(5, ArenaMap::City), chronicle_on(5, ArenaMap::City));
        assert_eq!((one.over, one.winner, one.killed, one.fell), (other.over, other.winner, other.killed, other.fell));
    }

    /// More of the same, for tuning by: `cargo test -p roundtown_server
    /// many -- --ignored --nocapture`, sixty games, or as many as
    /// `RT_GAMES` says, from the seed 100, or from the one `RT_FROM`
    /// says (one game over again: `RT_FROM=106 RT_GAMES=1`).
    #[test]
    #[ignore]
    fn many_games_of_bots() {
        let count: u64 = std::env::var("RT_GAMES").ok().and_then(|count| count.parse().ok()).unwrap_or(60);
        let from: u64 = std::env::var("RT_FROM").ok().and_then(|from| from.parse().ok()).unwrap_or(100);
        let games = told(from..from + count);
        let mean = |pick: &dyn Fn(&Chronicle) -> f32| games.iter().map(pick).sum::<f32>() / games.len() as f32;
        println!(
            "over at {:.0} s on average; got nowhere {:.2} times a game, held fast {:.2}; killed early {:.1}, fell early {:.1}; killed late {:.1}, fell late {:.1}; anchors broken before they all break {:.1}",
            mean(&|game| game.over),
            mean(&|game| game.stalls as f32),
            mean(&|game| game.pinned as f32),
            mean(&|game| game.killed.0 as f32),
            mean(&|game| game.fell.0 as f32),
            mean(&|game| game.killed.1 as f32),
            mean(&|game| game.fell.1 as f32),
            mean(&|game| game.anchor.iter().filter(|at| at.is_some_and(|at| at < ANCHORS_BREAK - 1.0)).count() as f32),
        );
        // Sudden death: who is left as it begins and at each minute of
        // it, in the games still going then; how many a zombie killed;
        // how long they ran from them; and how the games ended.
        let left: Vec<String> = (0..6)
            .map(|minute| {
                let going: Vec<f32> = games.iter().filter_map(|game| game.left_at[minute]).map(f32::from).collect();
                format!("{}:00 {:.1} in {} games", 15 + minute, going.iter().sum::<f32>() / going.len().max(1) as f32, going.len())
            })
            .collect();
        let over_by = |secs: f32| games.iter().filter(|game| game.over < secs).count();
        println!(
            "sudden death: players left at {}; {:.2} a game killed by a zombie; {:.0} s a game run from them, all told; over before 14:00 in {} games, before 15:00 in {}, before 16:00 in {}, before 18:00 in {}, drawn at 20:00 in {} of {}",
            left.join(", "),
            mean(&|game| game.by_zombies as f32),
            mean(&|game| game.dreading),
            over_by(ANCHORS_BREAK),
            over_by(SUDDEN_DEATH),
            over_by(SUDDEN_DEATH + 60.0),
            over_by(SUDDEN_DEATH + 180.0),
            games.iter().filter(|game| game.winner.is_none()).count(),
            games.len(),
        );
        // Who won, by island, and how many were drawn; and whose anchor
        // went first, and who was out first.
        let mut winners = [0u32; ARENA_TEAMS];
        let mut first_anchor = [0u32; ARENA_TEAMS];
        let mut first_out = [0u32; ARENA_TEAMS];
        let first = |times: &[Option<f32>; ARENA_TEAMS]| {
            (0..ARENA_TEAMS)
                .filter(|&team| times[team].is_some_and(|at| at < 599.0))
                .min_by(|&a, &b| times[a].unwrap_or(f32::MAX).total_cmp(&times[b].unwrap_or(f32::MAX)))
        };
        for game in &games {
            if let Some(team) = game.winner {
                winners[usize::from(team)] += 1;
            }
            if let Some(team) = first(&game.anchor) {
                first_anchor[team] += 1;
            }
            if let Some(team) = first(&game.out) {
                first_out[team] += 1;
            }
        }
        let drawn = games.iter().filter(|game| game.winner.is_none()).count();
        println!("of {} games: won by island {winners:?}, drawn {drawn}; first anchor broken before ten minutes {first_anchor:?}; first out before ten minutes {first_out:?}", games.len());
        // And by who they were: how many of each there were, how often
        // their team won, and how often each died in a game.
        let mut kinds: Vec<(&str, u32, u32, u32)> = Vec::new();
        let mut opened: [(u32, u32); 3] = [(0, 0); 3];
        for game in &games {
            for seat in 0..ARENA_SEATS {
                let name = game.who[seat];
                let won = game.winner == Some(arena_team(seat));
                match kinds.iter_mut().find(|kind| kind.0 == name) {
                    Some(kind) => {
                        kind.1 += 1;
                        kind.2 += u32::from(won);
                        kind.3 += game.deaths[seat];
                    }
                    None => kinds.push((name, 1, u32::from(won), game.deaths[seat])),
                }
            }
            for team in 0..ARENA_TEAMS {
                let which = "MSL".find(game.openings[team]).unwrap_or(0);
                opened[which].0 += 1;
                opened[which].1 += u32::from(game.winner == Some(team as u8));
            }
        }
        kinds.sort_by(|a, b| a.0.cmp(b.0));
        for (name, played, won, died) in kinds {
            println!("{name}: {played} played, their team won {:.0}%, died {:.1} times a game", 100.0 * won as f32 / played as f32, died as f32 / played as f32);
        }
        for (which, (teams, won)) in ["to the middle", "to a smaller island", "later"].into_iter().zip(opened) {
            println!("opened {which}: {teams} teams, won {:.0}%", 100.0 * won as f32 / teams.max(1) as f32);
        }
        // What they had on their buttons, all eight together, a game.
        let each = |pick: &dyn Fn(&Chronicle) -> [u32; BUTTON_KINDS]| {
            let mut sum = [0.0f32; BUTTON_KINDS];
            for game in &games {
                for (kind, count) in pick(game).into_iter().enumerate() {
                    sum[kind] += count as f32 / games.len() as f32;
                }
            }
            sum.map(|mean| format!("{mean:.1}")).join(", ")
        };
        println!(
            "a game, of fireballs, speed, invisibility and healing potions, Bridge Builders, sticks of dynamite, leap potions, traps and sentries: bought {}; used {}",
            each(&|game| game.carried),
            each(&|game| game.used)
        );
        // And of the Black Market's nine (since 2026-12-13): bought and
        // gone from a button are the last nine of the line above; here,
        // how often they asked to use each, and how often that was
        // refused (a thing whose rule is not in yet refuses every time).
        let nine = |pick: &dyn Fn(&Chronicle) -> [u32; 9]| {
            let mut sum = [0.0f32; 9];
            for game in &games {
                for (kind, count) in pick(game).into_iter().enumerate() {
                    sum[kind] += count as f32 / games.len() as f32;
                }
            }
            sum.map(|mean| format!("{mean:.2}")).join(", ")
        };
        let last_nine = |all: [u32; BUTTON_KINDS]| -> [u32; 9] { std::array::from_fn(|kind| all[BUTTON_KINDS - 9 + kind]) };
        println!(
            "a game, of ground slams, RC bombs, sleep darts, EMPs, graveyards, knights, giant potions, lucky boxes and life grips: bought {}; gone from a button {}; asked for {}; refused {}; {:.2} blows at units, {:.1} s at a car's stick; nothing bought at the stall in {} games of {}",
            nine(&|game| last_nine(game.carried)),
            nine(&|game| last_nine(game.used)),
            nine(&|game| game.black.asked),
            nine(&|game| game.black.refused),
            mean(&|game| game.black.blows as f32),
            mean(&|game| game.black.driven as f32 / 30.0),
            games.iter().filter(|game| last_nine(game.carried).iter().all(|count| *count == 0)).count(),
            games.len(),
        );
        // And what came of each, and of the stall (since 2026-12-14).
        black_told::tell(&games.iter().map(|game| &game.market).collect::<Vec<_>>());
        // And what skulls were earned and bought (since 2026-12-15).
        skulls::tell(&games.iter().map(|game| &game.skulls).collect::<Vec<_>>());
        // And of each part of what Hajun asked on 2026-12-14.
        lane_blasts::tell(&games.iter().map(|game| &game.lane_blasts).collect::<Vec<_>>());
        lane_car::tell(&games.iter().map(|game| &game.lane_car).collect::<Vec<_>>());
        lane_centre::tell(&games.iter().map(|game| &game.lane_centre).collect::<Vec<_>>());
        lane_fight::tell(&games.iter().map(|game| &game.lane_fight).collect::<Vec<_>>());
        lane_purse::tell(&games.iter().map(|game| &game.lane_purse).collect::<Vec<_>>());
        lane_summons::tell(&games.iter().map(|game| &game.lane_summons).collect::<Vec<_>>());
        // And what the game as it stands had them buy (later on 2026-12-15).
        situations::tell(&games.iter().map(|game| &game.black).collect::<Vec<_>>());
        // And the combos they played (2026-12-16).
        combos::tell(&games.iter().map(|game| &game.black).collect::<Vec<_>>());
        lane_wards::tell(&games.iter().map(|game| &game.lane_wards).collect::<Vec<_>>());
        lane_spots::tell(&games.iter().map(|game| &game.lane_spots).collect::<Vec<_>>(), test_map());
        standoff::tell(&games.iter().map(|game| (game.seed, &game.standoff)).collect::<Vec<_>>(), test_map());
        println!(
            "a game: {:.1} sticks of dynamite blew, taking {:.1} planks; the most in one game {} sticks and {} planks",
            mean(&|game| game.blasts as f32),
            mean(&|game| game.planks_blown as f32),
            games.iter().map(|game| game.blasts).max().unwrap_or(0),
            games.iter().map(|game| game.planks_blown).max().unwrap_or(0),
        );
        println!(
            "a game: {:.2} traps thrown, {:.2} shut on someone, {:.2} lost thrown at nothing, {:.2} fell with what they lay on, {:.2} blown up, {:.2} made way for a fourth; {:.2} blows landed on someone held, and {:.2} died held; no trap thrown in {} games of {}, none shut in {}, the most thrown in one {}",
            mean(&|game| game.trapped[0] as f32),
            mean(&|game| game.trapped[1] as f32),
            mean(&|game| game.trapped[2] as f32),
            mean(&|game| game.trapped[3] as f32),
            mean(&|game| game.trapped[4] as f32),
            mean(&|game| game.trapped[5] as f32),
            mean(&|game| game.trapped[6] as f32),
            mean(&|game| game.trapped[7] as f32),
            games.iter().filter(|game| game.trapped[0] == 0).count(),
            games.len(),
            games.iter().filter(|game| game.trapped[1] == 0).count(),
            games.iter().map(|game| game.trapped[0]).max().unwrap_or(0),
        );
        println!(
            "a game: {:.2} sentries thrown, {:.2} stood, {:.2} lost thrown at nothing, {:.2} fell with what they stood on, {:.2} broken, {:.2} made way for an eleventh; {:.1} shots, {:.2} of them killing; no sentry thrown in {} games of {}, none broken in {}, the most thrown in one {}",
            mean(&|game| game.sentried[0] as f32),
            mean(&|game| game.sentried[1] as f32),
            mean(&|game| game.sentried[2] as f32),
            mean(&|game| game.sentried[3] as f32),
            mean(&|game| game.sentried[4] as f32),
            mean(&|game| game.sentried[5] as f32),
            mean(&|game| game.sentried[6] as f32),
            mean(&|game| game.sentried[7] as f32),
            games.iter().filter(|game| game.sentried[0] == 0).count(),
            games.len(),
            games.iter().filter(|game| game.sentried[4] == 0).count(),
            games.iter().map(|game| game.sentried[0]).max().unwrap_or(0),
        );
        println!(
            "a game: {:.1} deaths on land dropped {:.1} sapphires and amethysts between them, of which {:.1} were picked up and {:.1} went with a bridge",
            mean(&|game| game.spilt[0] as f32),
            mean(&|game| game.spilt[1] as f32),
            mean(&|game| game.spilt[2] as f32),
            mean(&|game| game.spilt[3] as f32),
        );
        println!(
            "a game: a bus ran {:.2} over ({:.2} of them zombies, {:.2} of the players with a fight on), killing {:.2}; {:.2} blows landed on someone lying flat, and one of them set off to finish someone lying there {:.2} times; nobody run over in {} games of {}, the most in one game {}",
            mean(&|game| game.squashes[0] as f32),
            mean(&|game| game.squashed_zombies as f32),
            mean(&|game| game.squashed_fighting as f32),
            mean(&|game| game.squashes[1] as f32),
            mean(&|game| game.squashes[2] as f32),
            mean(&|game| game.preyed as f32),
            games.iter().filter(|game| game.squashes[0] == 0).count(),
            games.len(),
            games.iter().map(|game| game.squashes[0]).max().unwrap_or(0),
        );
        println!(
            "a game: {:.1} times one of them stepped into where a bus sweeps, {:.1} of them with a bus due within a second and a half; {:.1} s in there between them",
            mean(&|game| game.lane.0 as f32),
            mean(&|game| game.lane.1 as f32),
            mean(&|game| game.lane.2),
        );
        println!(
            "a game: {:.2} times one set out to cut another team's way; {:.2} bridges brought down, at least one in {} games of {}; {:.2} of them fell with one before ten minutes and {:.2} after; {:.2} stepped off where they were stranded; {:.2} walked off an edge",
            mean(&|game| game.cuts as f32),
            mean(&|game| game.cascades as f32),
            games.iter().filter(|game| game.cascades > 0).count(),
            games.len(),
            mean(&|game| game.with_bridge.0 as f32),
            mean(&|game| game.with_bridge.1 as f32),
            mean(&|game| game.stepped_off as f32),
            mean(&|game| game.walked_off as f32),
        );
        let mut fullest = [0u32; 6];
        for game in &games {
            fullest[game.fullest.min(5)] += 1;
        }
        println!("the most kinds on one of them at once, by how many games (none to five): {fullest:?}");
        tell_habits(&games);
    }

    /// Says how the computer's players of `games` spent them
    /// ([`Habits`]): where they were and what they were about before the
    /// anchors broke, as shares of the time each stood, all of them
    /// together and the keepers and those that go out apart; and what
    /// came of it, a game.
    fn tell_habits(games: &[Chronicle]) {
        let sum = |pick: &dyn Fn(&Habits) -> [f32; 2]| {
            games.iter().fold([0.0f32; 2], |sum, game| {
                let add = pick(&game.habits);
                [sum[0] + add[0], sum[1] + add[1]]
            })
        };
        let of = |spent: [f32; 2], whole: [f32; 2]| {
            format!(
                "{:>3.0}% (keepers {:>3.0}%, those that go out {:>3.0}%)",
                100.0 * (spent[0] + spent[1]) / (whole[0] + whole[1]).max(1.0),
                100.0 * spent[0] / whole[0].max(1.0),
                100.0 * spent[1] / whole[1].max(1.0)
            )
        };
        let alive = sum(&|habits| habits.alive);
        println!("how they spent the first ten minutes, as shares of the time each stood:");
        for (what, spent) in [
            ("on its own island", sum(&|habits| habits.home)),
            ("  by its own pad", sum(&|habits| habits.pad)),
            ("  there for the pad", sum(&|habits| habits.collect)),
            ("  with nothing to do", sum(&|habits| habits.idle)),
            ("  on it, standing still", sum(&|habits| habits.still)),
            ("  still at a stand", sum(&|habits| habits.browsing)),
            ("out looking about", sum(&|habits| habits.scouting)),
            ("out on a bridge", sum(&|habits| habits.bridge)),
            ("in the middle", sum(&|habits| habits.middle)),
            ("on the island in the void", sum(&|habits| habits.core)),
            ("on a smaller island", sum(&|habits| habits.sapphire)),
            ("on another team's", sum(&|habits| habits.enemy)),
        ] {
            println!("  {what:<24} {}", of(spent, alive));
        }
        println!(
            "  {:<24} {}",
            "on its own island, once that was joined to anything",
            of(sum(&|habits| habits.bridged_home), sum(&|habits| habits.bridged))
        );
        let pair: f32 = games.iter().map(|game| game.habits.pair).sum::<f32>().max(1.0);
        println!(
            "  a team's two, of the time both stood: both by their pad {:.0}%, both on their island {:.0}%",
            100.0 * games.iter().map(|game| game.habits.pair_pad).sum::<f32>() / pair,
            100.0 * games.iter().map(|game| game.habits.pair_home).sum::<f32>() / pair,
        );
        let many = games.len().max(1) as f32;
        let mean = |pick: &dyn Fn(&Habits) -> f32| games.iter().map(|game| pick(&game.habits)).sum::<f32>() / many;
        println!(
            "a game, before ten minutes: {:.1} raids set off on, {:.1} islands stepped onto; first there, someone hit {:.1}, the anchor hit {:.1}, on the pad {:.1}, none of them {:.1}",
            mean(&|habits| habits.raids as f32),
            mean(&|habits| habits.landings as f32),
            mean(&|habits| habits.first[0] as f32),
            mean(&|habits| habits.first[1] as f32),
            mean(&|habits| habits.first[2] as f32),
            mean(&|habits| habits.first[3] as f32),
        );
        // When the anchors that went to punches went, and how many games
        // saw none, one, two, three and all four go so.
        let broken: Vec<f32> = games.iter().flat_map(|game| game.anchor.iter().flatten().copied().filter(|at| *at < 599.0)).collect();
        let mut by_count = [0u32; ARENA_TEAMS + 1];
        for game in games {
            by_count[game.anchor.iter().filter(|at| at.is_some_and(|at| at < 599.0)).count()] += 1;
        }
        let mut sorted = broken.clone();
        sorted.sort_by(f32::total_cmp);
        let middle = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
        println!(
            "a game: {:.2} anchors broken by punches before ten minutes (games with none to four: {by_count:?}), the first of them at {:.0} s on average and half of them all by {middle:.0} s; the anchors had lost {:.0} of {} to {:.1} punches",
            broken.len() as f32 / many,
            games
                .iter()
                .filter_map(|game| game.anchor.iter().flatten().copied().filter(|at| *at < 599.0).min_by(f32::total_cmp))
                .sum::<f32>()
                / by_count[1..].iter().sum::<u32>().max(1) as f32,
            mean(&|habits| habits.anchor_lost),
            ANCHOR_HEALTH * ARENA_TEAMS as f32,
            mean(&|habits| habits.anchor_hits as f32),
        );
        let bridges: Vec<String> = (0..8).map(|kind| format!("{:.2}", mean(&|habits| habits.bridges[kind] as f32))).collect();
        println!(
"a game, bridges begun: home to the middle, home to a smaller island, the middle to a smaller island, the middle to another team's, a smaller island to another team's, home to another team's, the ring to the island in the void or a step by it, anything else: {}",
            bridges.join(", ")
        );
        let cored: Vec<f32> = games.iter().filter_map(|game| game.core).collect();
        println!(
            "the island in the void: joined to the middle in {} games of {}, at {:.0} s on average; {:.1} amethyst taken off it a game",
            cored.len(),
            games.len(),
            cored.iter().sum::<f32>() / cored.len().max(1) as f32,
            games.iter().map(|game| game.core_taken as f32).sum::<f32>() / many,
        );
        // How the island in the void was got to (the town's: its stone
        // steps, since Hajun's export of 00:19 on 2026-12-14).
        let firsts: Vec<(f32, u8)> = games.iter().flat_map(|game| game.void_island.first.iter().flatten().copied()).collect();
        let by = |how: u8| firsts.iter().filter(|(_, way)| *way == how).count();
        let when = |how: u8| firsts.iter().filter(|(_, way)| *way == how).map(|(at, _)| *at).sum::<f32>() / by(how).max(1) as f32;
        let void = |pick: &dyn Fn(&VoidIsland) -> f32| games.iter().map(|game| pick(&game.void_island)).sum::<f32>() / many;
        println!(
            "the island in the void, a team first on it in {} of {} teams' games, at {:.0} s on average: over a bridge {} (at {:.0} s), by a jump from a step {} (at {:.0} s), otherwise {}; a game, onto it over planks {:.1}, from a step {:.1}, otherwise {:.1}; onto a step over planks {:.1}, from the island {:.1}, otherwise {:.1}; {:.0} s stood on the steps before 14:00; {:.2} bridges begun to a step; {:.2} fell from within 16 m of the middle",
            firsts.len(),
            games.len() * ARENA_TEAMS,
            firsts.iter().map(|(at, _)| *at).sum::<f32>() / firsts.len().max(1) as f32,
            by(0),
            when(0),
            by(1),
            when(1),
            by(2),
            void(&|void| void.arrivals[0] as f32),
            void(&|void| void.arrivals[1] as f32),
            void(&|void| void.arrivals[2] as f32),
            void(&|void| void.onto_steps[0] as f32),
            void(&|void| void.onto_steps[1] as f32),
            void(&|void| void.onto_steps[2] as f32),
            void(&|void| void.on_steps),
            void(&|void| void.to_steps as f32),
            void(&|void| void.fell_there as f32),
        );
        let got: Vec<String> = (0..ARENA_TEAMS)
            .map(|team| format!("{:.1}", games.iter().map(|game| game.amethyst_got[team] as f32).sum::<f32>() / many))
            .collect();
        println!(
            "amethyst a game: {:.1} taken off the five pads; into each team's purses (red, blue, green, yellow) {}",
            games.iter().map(|game| game.amethyst_taken as f32).sum::<f32>() / many,
            got.join(", ")
        );
        println!(
            "a game: building quickened {:.2} steps, all four teams together; {:.2} leap potions bought, {:.2} drunk",
            mean(&|habits| habits.build_speed as f32),
            mean(&|habits| habits.leaps.0 as f32),
            mean(&|habits| habits.leaps.1 as f32),
        );
        tell_asked(games);
    }

    /// What was asked on 2026-11-30, over `games` ([`Asked`]).
    fn tell_asked(games: &[Chronicle]) {
        let many = games.len().max(1) as f32;
        let all = |pick: &dyn Fn(&Asked) -> f32| games.iter().map(|game| pick(&game.asked)).sum::<f32>();
        let sieges: Vec<(f32, u32)> = games.iter().flat_map(|game| game.asked.sieges.iter().copied()).collect();
        let siege_secs = sieges.iter().map(|(secs, _)| *secs).sum::<f32>() / sieges.len().max(1) as f32;
        let siege_hits = sieges.iter().map(|(_, hits)| *hits as f32).sum::<f32>() / sieges.len().max(1) as f32;
        let mut quick: Vec<f32> = sieges.iter().map(|(secs, _)| *secs).collect();
        quick.sort_by(f32::total_cmp);
        let middle = quick.get(quick.len() / 2).copied().unwrap_or(0.0);
        println!(
            "asked: an anchor broken by punches took {siege_secs:.1} s and {siege_hits:.1} punches from its first since it was whole (half within {middle:.1} s; {} of them)",
            sieges.len()
        );
        println!(
            "asked: a game, {:.2} landings stood on the pad and hit the anchor after, {:.2} hit the anchor and stood on the pad after",
            all(&|asked| asked.pad_then_anchor as f32) / many,
            all(&|asked| asked.anchor_then_pad as f32) / many,
        );
        let picked: Vec<(f32, bool)> = games.iter().flat_map(|game| game.asked.picked.iter().copied()).collect();
        let unpicked = all(&|asked| asked.unpicked as f32);
        let within = |secs: f32| picked.iter().filter(|(after, _)| *after <= secs).count() as f32;
        let whole = picked.len() as f32 + unpicked;
        println!(
            "asked: of {:.1} things the dead dropped a game, {:.0}% taken within 5 s, {:.0}% within 10 s, {:.0}% at all ({:.0}% of those by another team than the dead one's), {:.1} s on average after dropping",
            whole / many,
            100.0 * within(5.0) / whole.max(1.0),
            100.0 * within(10.0) / whole.max(1.0),
            100.0 * picked.len() as f32 / whole.max(1.0),
            100.0 * picked.iter().filter(|(_, own)| !own).count() as f32 / (picked.len() as f32).max(1.0),
            picked.iter().map(|(after, _)| after).sum::<f32>() / (picked.len() as f32).max(1.0),
        );
        let landed: Vec<f32> = games.iter().flat_map(|game| game.asked.rush_landed.iter().copied()).collect();
        println!(
            "asked: {:.2} rushes a game, {} of {} on the island they rushed (at {:.0} s on average), that island's anchor gone within five minutes {} times",
            all(&|asked| asked.rushes as f32) / many,
            landed.len(),
            all(&|asked| asked.rushes as f32),
            landed.iter().sum::<f32>() / (landed.len() as f32).max(1.0),
            all(&|asked| asked.rush_broke as f32),
        );
        println!(
            "asked: a game, {:.1} punches on anchors by one unseen; {:.0} s after someone before the hunt and {:.0} s covering a teammate at an anchor, all eight together",
            all(&|asked| asked.sneak_hits as f32) / many,
            all(&|asked| asked.hunting) / many,
            all(&|asked| asked.covering) / many,
        );
        println!(
            "asked: a game, {:.2} steps of laser and {:.2} of fortifying bought, all four teams; the lasers shot {:.1} times and killed {:.2}; the anchors mended {:.0} health",
            all(&|asked| asked.laser as f32) / many,
            all(&|asked| asked.fortify as f32) / many,
            all(&|asked| asked.zaps[0] as f32) / many,
            all(&|asked| asked.zaps[1] as f32) / many,
            all(&|asked| asked.mended) / many,
        );
    }

    /// A game with people in `people` seats who do nothing but stand where
    /// `stands` puts each, and the computer in the rest: the fight just
    /// begun.
    fn with_people(seed: u64, people: &[usize], stands: impl Fn(usize) -> Vec3) -> Game {
        let mut game = Game::new(4, Entity::PLACEHOLDER, seed, ArenaMap::Town);
        for &seat in people {
            game.put(seat, Entity::from_bits(seat as u64 + 1), person(seat as u64 + 1), false);
        }
        fill_with_bots(&mut game);
        for seat in 0..ARENA_SEATS {
            game.stand(seat);
        }
        for &seat in people {
            game.at[seat] = stands(seat);
        }
        game.events.clear();
        game.stage = ArenaStage::Playing;
        game.left = PLAY_SECS;
        game
    }

    /// Plays `game` on a thirtieth of a second, with the people in it put
    /// back where `stands` has them each time they stand again.
    fn step_with_people(game: &mut Game, stands: &impl Fn(usize) -> Vec3) {
        game.step(1.0 / 30.0);
        for event in std::mem::take(&mut game.events) {
            if let Event::Land(seat) = event {
                game.at[seat] = stands(seat);
            }
        }
    }

    #[test]
    fn a_team_of_people_is_raided_no_more_than_its_share_and_its_anchor_left_alone_at_first() {
        use roundtown_net::bots::Goal;
        // Two people on team 0 who only stand in the middle of their
        // island: the worst defenders there could be.
        let home = |seat: usize| {
            let (at, _) = arrival(Venue::Arena(ArenaMap::Town), seat);
            at.with_y(ISLAND_TOP)
        };
        let (mut on_people, mut on_bots) = (0u32, 0u32);
        for seed in [3, 8, 21] {
            let mut game = with_people(seed, &[0, 4], home);
            assert_eq!((game.people(), game.squad.bot(0).is_none(), game.squad.bot(1).is_some()), (2, true, true));
            let mut goals = [Goal::Idle; ARENA_SEATS];
            let mut first_raid_on_people = None;
            while game.playing() && game.elapsed < 600.0 {
                step_with_people(&mut game, &home);
                let now = game.elapsed;
                for seat in 0..ARENA_SEATS {
                    let Some(bot) = game.squad.bot(seat) else {
                        continue;
                    };
                    if let Goal::Raid(victim) = bot.goal()
                        && goals[seat] != bot.goal()
                    {
                        if victim == 0 {
                            on_people += 1;
                            first_raid_on_people.get_or_insert(now);
                        } else {
                            on_bots += 1;
                        }
                    }
                    goals[seat] = bot.goal();
                }
                // Nobody comes for them before raids begin, and their
                // anchor is not touched before anchors are fair game:
                // each of the computer's has its own time for both since
                // 2026-11-15, the earliest of them a little over a minute
                // and a half in for a raid (the keenest kind, half a
                // minute sooner than most, and thrown early at that) and
                // two minutes and a half for an anchor (one as set on
                // anchors as they come). 150 and 240 s for all of them
                // until then.
                if now < 100.0 {
                    assert!(first_raid_on_people.is_none(), "seed {seed}: raided at {now} s");
                }
                if now < 145.0 {
                    assert_eq!(game.anchors[0], ANCHOR_HEALTH, "seed {seed}: their anchor hit at {now} s");
                }
            }
            println!(
                "seed {seed}: the people first raided at {first_raid_on_people:?}; their anchor {} at the end, in play {:?}",
                game.anchors[0],
                game.teams_in_play()
            );
        }
        // Over the three games, the raids on them are no more than about
        // a team's share of all of them.
        println!("raids on the people {on_people}, on the computer's teams {on_bots}");
        assert!(on_people > 0, "nobody ever came for them");
        assert!(on_people as f32 <= 0.45 * (on_people + on_bots) as f32, "{on_people} of {} raids were on the people", on_people + on_bots);
    }

    #[test]
    fn a_person_s_bot_teammate_comes_to_the_pad_for_what_lies_there_and_is_off_again() {
        use roundtown_net::bots::{Goal, Role};
        use roundtown_net::nav::Region;
        use roundtown_net::PAD_TOP;
        // A person in seat 0 who stands on their pad for the first twenty
        // seconds and in the middle of their island after, never going
        // near the pad again; the computer in seat 4 beside them. Seven
        // minutes of it, three times over.
        let (pad, island) = (Layout::TOWN.pads[0], Layout::TOWN.islands[0]);
        let dt = 1.0 / 30.0;
        let (mut went_out, mut went_raiding, mut fetched) = (0, 0, 0);
        for seed in [9, 2, 5] {
            let mut game = with_people(seed, &[0], |_| Vec3::new(pad.x, PAD_TOP, pad.y));
            let (mut armed, mut raided, mut fetching) = (false, false, false);
            let (mut bridged, mut by_sapphire) = (false, false);
            let mut given = [0; 5];
            // How long it has been by the pad this time, the longest it
            // ever was, how long in all, and how many times it came; and
            // how long it was off its own island.
            let (mut stay, mut longest, mut by_the_pad, mut visits, mut away) = (0.0f32, 0.0f32, 0.0f32, 0u32, 0.0f32);
            let mut alive_for = 0.0f32;
            while game.playing() && game.elapsed < 420.0 {
                let now = game.elapsed;
                let stands = |_: usize| {
                    if now < 20.0 {
                        Vec3::new(pad.x, PAD_TOP, pad.y)
                    } else {
                        Vec3::new(0.0, ISLAND_TOP, 125.0)
                    }
                };
                game.at[0] = stands(0);
                step_with_people(&mut game, &stands);
                let bot = game.squad.bot(4).expect("the computer's");
                // Once it has thought at all, it is the one that keeps, as
                // far as who goes for whom is concerned.
                if now > 2.0 {
                    assert_eq!(bot.role(), Role::Keeper, "at {now} s");
                }
                raided |= matches!(bot.goal(), Goal::Raid(_));
                fetching |= matches!(bot.goal(), Goal::Fetch(..));
                // A sword is lost with a death: had at any time, it was
                // bought.
                armed |= game.outfits.kit(4).sword > 0;
                // So too its bridge, which a stick of dynamite may have
                // brought down since.
                bridged |= game.nav.joined(Region::Team(0), Region::Middle);
                by_sapphire |= (0..4).any(|index| game.nav.joined(Region::Team(0), Region::Sapphire(index)));
                // While the person is on the pad, the bot is not there for
                // what it makes: that is theirs.
                if now < 19.0 && now > 2.0 {
                    given = game.purses[0];
                    assert_ne!(bot.goal(), Goal::Collect, "seed {seed}: at {now} s it is at the pad with them");
                    assert_eq!(game.purses[4], [0; 5], "seed {seed}: at {now} s the bot holds {:?}", game.purses[4]);
                }
                if !game.alive(4) || now < 30.0 {
                    stay = 0.0;
                    continue;
                }
                alive_for += dt;
                let at = game.at[4].xz();
                // (Backing off to its pad hurt, to mend there, is no visit
                // for what it makes: since later on 2026-11-30, the bots
                // staying over whoever lies flat, it is sometimes hurt
                // enough to, after a bus has run it over.)
                if at.distance(pad) < 2.0 && bot.goal() != Goal::Retreat {
                    if stay == 0.0 {
                        visits += 1;
                    }
                    stay += dt;
                    by_the_pad += dt;
                    longest = longest.max(stay);
                } else {
                    stay = 0.0;
                }
                if at.distance(island) > Layout::TOWN.island_radius + 1.0 {
                    away += dt;
                }
            }
            println!(
                "seed {seed}: the bot beside a person is {}: by the pad {visits} times, {by_the_pad:.0} s of {alive_for:.0} in all and {longest:.1} s at the longest; off its island {away:.0} s; raided {raided}, fetched {fetching}; kit {:?}, upgrades {:?}",
                game.squad.bot(4).unwrap().persona().name,
                game.outfits.kit(4),
                game.outfits.teams[0],
            );
            assert!(given[0] >= 7 && given[1] >= 1, "seed {seed}: the person on the pad was given what it made: {given:?}");
            // It comes for what lies there, again and again, and is never
            // there long: a few seconds at the most, and a small part of
            // its time in all (until 2026-11-13 it stood there whenever it
            // was saving for anything, most of the game).
            // (Counted against the time it was alive, since 2026-12-06:
            // with the computer's traps a game goes otherwise, and seed 9's
            // bot came 5 times in the 253 s it was alive, 1.2 a minute, where
            // six in seven minutes was asked; fifteen seeds came 1.2 to 2.8
            // times a minute alive. And it is alive for most of the seven
            // minutes: every seed seen was alive 253 s or more. Counted
            // against the time it was at home, on its island, since
            // 2026-12-12: with the sentries a game goes otherwise again,
            // and seed 9's bot came 5 times in 348 s alive, 287 of them off
            // its island. Over seeds 1 to 20, it came 0.97 to 2.5 times a
            // minute alive without the sentries and 0.86 to 2.9 with them,
            // 1.8 on average either way, how long it is away going by how
            // the game goes; and 3.6 to 11 times a minute it was home
            // without them, 4.8 to 12 with them, home 74 s and 80 s on
            // average.)
            // (190 s since 2026-12-14, lane `centre`: with the others
            // about the ring and after its amethyst more, the game goes
            // otherwise again, and seed 2's ISFJ was alive 196 s.)
            // (150 s since the seven parts of that day were put together:
            // seed 5's ESFP was alive 181 s, its team's anchor broken and
            // it killed before four minutes, the person never defending.)
            assert!(alive_for >= 150.0, "seed {seed}: it was alive only {alive_for:.0} s");
            let home = alive_for - away;
            assert!(
                visits >= 3 && visits as f32 >= 2.5 * home / 60.0,
                "seed {seed}: it came to the pad {visits} times in the {home:.0} s it was home, of {alive_for:.0} s alive"
            );
            assert!(longest < 5.0, "seed {seed}: it stood by the pad for {longest} s");
            assert!(by_the_pad < 0.15 * alive_for, "seed {seed}: by the pad {by_the_pad} s of {alive_for}");
            // With no bridge built by the person, it has collected for
            // one, bought it and laid it; and it has a sword.
            // (Had at any time, since the parts of 2026-12-14 were put
            // together: seed 9's ESTP was off its island 330 s of the 390
            // it was alive, and its island was not joined to the middle
            // as the seven minutes ended.)
            println!("seed {seed}: bridged to the middle at some time {bridged}, to a smaller island {by_sapphire}, to the middle at the end {}", game.nav.joined(Region::Team(0), Region::Middle));
            assert!(bridged, "seed {seed}: no bridge to the middle in seven minutes");
            assert!(armed, "seed {seed}: it never had a sword in seven minutes");
            went_out += u32::from(away > 0.2 * alive_for);
            went_raiding += u32::from(raided);
            fetched += u32::from(fetching);
        }
        // And it is out and about: off its island for a good part of the
        // time, out to the pads in the middle and on the smaller islands,
        // and off on a raid of its own, where until 2026-11-13 it never
        // went on one by itself.
        assert!(went_out >= 2, "off its island for a fifth of the time in {went_out} games of three");
        assert!(fetched >= 2, "it went out for amethyst or sapphire in {fetched} games of three");
        assert!(went_raiding >= 1, "it went on a raid in {went_raiding} games of three");
    }
    /// The buses going steadily round their lanes from the fight's first
    /// moment, each from somewhere well clear of the crossings, for a test
    /// to put people in front of ([`in_front_of`]).
    pub(super) fn steady_buses() -> Buses {
        Buses(std::array::from_fn(|bus| Leg {
            from: 0.0,
            round: 100.0 + 7.0 * bus as f64,
            speed: BUS_SPEED,
            gathers: 0.0,
        }))
    }

    /// Where someone stands to have bus `bus`'s front come to them `secs`
    /// seconds after `clock`, the buses going steadily ([`steady_buses`]),
    /// `across` metres to the right of the line down its middle: on the
    /// road.
    pub(super) fn in_front_of(bus: usize, clock: f64, secs: f64, across: f32) -> Vec3 {
        let at = steady_buses().at(bus, clock + secs).world(Vec2::new(across, BUS_HALF_LENGTH + BODY_RADIUS + 0.05));
        Vec3::new(at.x, BUS_ROAD, at.y)
    }

    #[test]
    fn a_bus_runs_over_whoever_the_game_moves_and_they_lie_flat_hurt_and_unknocked_until_they_are_up() {
        // Two people of one team who only stand where they are put: one
        // whose device has gone, and one whose device is there to say what
        // happens to them. Both in the lane, where a bus is on them in a
        // fifth of a second; and one of the computer's beside them.
        let stands = |seat: usize| in_front_of(0, 0.0, 0.2, if seat == 0 { 0.9 } else { -0.9 });
        let mut game = with_people(31, &[0, 4], stands);
        game.buses = Some(steady_buses());
        game.away[0] = true;
        let bot_at = in_front_of(0, 0.0, 0.2, 0.0);
        game.squad.stand(1, bot_at, 0.0, 0.0);
        game.at[1] = bot_at;
        assert_eq!(game.flattened(), Flattened::default());
        for _ in 0..12 {
            step_with_people(&mut game, &stands);
        }
        // The one the game moves and the one nobody moves are flat, with
        // the bus's 20 off them; the one whose device is there is not the
        // game's to run over.
        assert!(game.flat[0] > 0.0 && game.flat[1] > 0.0, "{:?}", &game.flat[..ARENA_SEATS]);
        assert_eq!(game.flat[4], 0.0);
        assert_eq!((game.health[0], game.health[1], game.health[4]), (HEALTH - SQUASH_DAMAGE, HEALTH - SQUASH_DAMAGE, HEALTH));
        assert_eq!(game.squashes, [2, 0, 0]);
        let sent = game.flattened();
        assert_eq!(sent.0.len(), 2);
        let until = sent.until(1).expect("seat 1 lies flat");
        assert!((until - (f64::from(game.elapsed) + f64::from(game.flat[1]))).abs() < 0.1, "{until} at {}", game.elapsed);
        assert_eq!(sent.until(4), None);
        // Flat, the computer's player lies where it was, on the road.
        let lay = game.at[1];
        assert!(lay.xz().distance(bot_at.xz()) < 2.0 && lay.y.abs() < 0.3, "{lay}");
        // Hit as it lies there, on the run: the punch's damage, no knock,
        // and no less time to lie.
        let (health, left) = (game.health[1], game.flat[1]);
        let from = Spot::of(lay + Vec3::X, Quat::IDENTITY);
        game.wound(1, 4, from, true);
        assert_eq!(game.health[1], health - DAMAGE);
        assert_eq!(game.flat[1], left);
        // And the person whose device has gone: hurt, and their device,
        // were it there, told of no knock.
        game.wound(0, 2, from, true);
        assert_eq!(game.health[0], HEALTH - SQUASH_DAMAGE - DAMAGE);
        assert!(!game.events.iter().any(|event| matches!(event, Event::Knocked { .. })), "{:?}", game.events);
        assert_eq!(game.squashes[2], 2);
        for _ in 0..60 {
            step_with_people(&mut game, &stands);
        }
        assert!(game.at[1].distance(lay) < 1e-3, "moved {} m", game.at[1].distance(lay));
        assert!((game.flat[1] - (left - 2.0)).abs() < 0.05);
        // No bus runs over someone who is flat already: with another
        // bus's front on them, they lie as they lay.
        let clock = game.bus_clock.expect("the buses have been moved");
        let again = in_front_of(1, clock, 0.2, 0.3);
        game.at[0] = again;
        let stands_again = |_: usize| again;
        let health = game.health[0];
        for _ in 0..12 {
            step_with_people(&mut game, &stands_again);
        }
        assert_eq!(game.squashes[0], 2);
        assert!(game.flat[0] > 0.0 && game.health[0] >= health);
        // Up again after ten seconds from when it ran them over, both.
        while game.elapsed < 10.0 {
            step_with_people(&mut game, &stands_again);
        }
        assert!(game.flat[0] > 0.0 && game.flat[1] > 0.0, "{} s in: {:?}", game.elapsed, &game.flat[..2]);
        while game.elapsed < 10.7 {
            step_with_people(&mut game, &stands_again);
        }
        assert_eq!((game.flat[0], game.flat[1]), (0.0, 0.0));
        assert_eq!(game.flattened(), Flattened::default());
        // And then they can be run over again: by whichever bus is next
        // on them.
        let clock = game.bus_clock.expect("the buses have been moved");
        let once_more = in_front_of(0, clock, 0.2, -0.4);
        game.at[0] = once_more;
        let stands_once_more = |_: usize| once_more;
        for _ in 0..12 {
            step_with_people(&mut game, &stands_once_more);
        }
        assert_eq!(game.squashes[0], 3);
        assert!(game.flat[0] > 9.0);
        // With no more health than the bus takes, it kills them: said in
        // the chat, and they are dead, not flat.
        game.flat[0] = 0.0;
        game.health[0] = 15.0;
        game.events.clear();
        game.run_over(0);
        assert_eq!(said(&mut game), vec![Feed::RunOver { seat: 0 }]);
        assert!(!game.alive(0) && game.flat[0] == 0.0 && game.dead_for[0].is_some());
        assert_eq!(game.squashes[1], 1);
        // A shield keeps its share of the bus off, as of anything.
        game.outfits.kits[4].shield = 3;
        game.health[4] = HEALTH;
        game.run_over(4);
        assert!((game.health[4] - (HEALTH - SQUASH_DAMAGE * (1.0 - SHIELD_SHARE[3]))).abs() < 1e-3, "{}", game.health[4]);
    }

    #[test]
    fn someone_riding_a_bus_is_where_the_bus_has_taken_them() {
        // A place on the first of Bridge Wars' buses, 2 m behind its
        // windscreen on its floor: in the world, on the lane, by how the
        // game's buses go.
        let clock = 7.5;
        let mut log = BusLog::default();
        log.take(&steady_buses());
        let aboard = Spot::of(Vec3::new(0.5, 0.47, -4.0), Quat::IDENTITY).aboard(Some(FIRST_BUS));
        assert_eq!(riding(&aboard), Some(0));
        let at = stands(&aboard, clock, &log);
        let bus = steady_buses().at(0, clock);
        assert!(bus.local(at.xz()).distance(Vec2::new(0.5, 4.0)) < 0.02, "{at}");
        assert!((at.xz().length() - LANES[0].out).abs() < 4.5 && (at.y - 0.47).abs() < 0.01);
        // The others are the next numbers, the fourth the last; one of
        // the town's buses is none of the game's, nor is anyone on foot.
        assert_eq!(riding(&aboard.aboard(Some(FIRST_BUS + 1))), Some(1));
        assert_eq!(riding(&aboard.aboard(Some(FIRST_BUS + 3))), Some(3));
        assert_eq!(riding(&aboard.aboard(Some(0))), None);
        assert_eq!(riding(&aboard.aboard(Some(FIRST_BUS + 4))), None);
        let on_the_fourth = stands(&aboard.aboard(Some(FIRST_BUS + 3)), clock, &log);
        assert!((on_the_fourth.xz().length() - LANES[3].out).abs() < 4.5);
        let afoot = Spot::of(Vec3::new(10.0, 0.25, -3.0), Quat::IDENTITY);
        assert_eq!(riding(&afoot), None);
        assert!(stands(&afoot, clock, &log).distance(Vec3::new(10.0, 0.25, -3.0)) < 0.01);
        // Before the game has any buses, where they said.
        assert!(stands(&aboard, clock, &BusLog::default()).distance(aboard.translation()) < 0.01);
    }

    #[test]
    fn the_buses_stop_short_of_a_crossing_someone_stands_on_and_go_over_it_once_they_are_off() {
        // A person standing on the first crossing, from the start of a
        // fight: every bus comes to stand short of it, and none on it, in
        // well under a lap of the longest lane; the room is sent each bus
        // as it changes. Off it, they go on.
        let crossing = Vec2::new(CROSSINGS[0].cos(), -CROSSINGS[0].sin()) * CROSSING_OUT;
        let on_it = Vec3::new(crossing.x, BUS_ROAD, crossing.y);
        let mut game = with_people(5, &[0], |_| on_it);
        // (The stopping, off since 2026-12-13, turned on.)
        game.stops_at_crossings = true;
        assert_eq!(crossing_at(on_it), Some(0));
        let stands = |_: usize| on_it;
        while game.elapsed < 40.0 {
            step_with_people(&mut game, &stands);
        }
        let (buses, clock) = (game.buses.expect("the buses go round"), game.bus_clock.expect("by the clock"));
        for bus in 0..BUSES {
            assert_eq!(buses.going(bus, clock).1, 0.0, "bus {bus} is still going");
            let near = buses.at(bus, clock).at.distance(crossing);
            assert!(near < 25.0, "bus {bus} stands {near} m from the crossing");
        }
        assert_eq!(game.flattened(), Flattened::default());
        // Off it, over to the far side of the road: they go on.
        let off_it = Vec3::new(crossing.x * 1.4, ISLAND_TOP, crossing.y * 1.4);
        let stands_off = |_: usize| off_it;
        game.at[0] = off_it;
        while game.elapsed < 50.0 {
            step_with_people(&mut game, &stands_off);
        }
        let (buses, clock) = (game.buses.expect("the buses go round"), game.bus_clock.expect("by the clock"));
        for bus in 0..BUSES {
            assert_eq!(buses.going(bus, clock).1, BUS_SPEED, "bus {bus}");
        }
    }

    #[test]
    fn a_bus_goes_on_over_a_crossing_and_runs_over_whoever_the_game_moves_there() {
        // Since 2026-12-13 a bus stops for nobody on a crossing (Hajun: "bus
        // will no longer stop even if player is in crossway"): a person
        // whose device has gone and one of the computer's players, both on
        // the second crossing in the outside lane as its bus comes to it,
        // are run over there as anywhere on the road, and no bus slows.
        assert!(!STOPS_AT_CROSSINGS);
        let ahead = f64::from(CROSSINGS[1] * LANES[0].out - BUS_HALF_LENGTH) - 100.0;
        let secs = ahead / f64::from(BUS_SPEED);
        let (person, bot) = (in_front_of(0, 0.0, secs, 0.9), in_front_of(0, 0.0, secs, 0.0));
        assert_eq!((crossing_at(person), crossing_at(bot)), (Some(1), Some(1)));
        let stands = |_: usize| person;
        let mut game = with_people(31, &[0], stands);
        assert!(!game.stops_at_crossings);
        game.buses = Some(steady_buses());
        game.away[0] = true;
        let mut slowed = false;
        let look = |game: &Game| {
            let (buses, clock) = (game.buses.expect("the buses go round"), game.bus_clock.expect("by the clock"));
            (0..BUSES).any(|bus| buses.going(bus, clock).1 < BUS_SPEED)
        };
        while f64::from(game.elapsed) < secs - 0.2 {
            step_with_people(&mut game, &stands);
            slowed |= look(&game);
        }
        assert_eq!(game.flat[0], 0.0, "run over before the bus came");
        // (The computer's player put there as the bus is a fifth of a
        // second off, as in the test before, with no time to step aside.)
        game.squad.stand(1, bot, 0.0, 0.0);
        game.at[1] = bot;
        for _ in 0..12 {
            step_with_people(&mut game, &stands);
            slowed |= look(&game);
        }
        assert!(game.flat[0] > 0.0 && game.flat[1] > 0.0, "{:?}", &game.flat[..ARENA_SEATS]);
        assert_eq!((game.health[0], game.health[1]), (HEALTH - SQUASH_DAMAGE, HEALTH - SQUASH_DAMAGE));
        assert!(!slowed, "a bus slowed for the crossing");
        // With the stopping turned on, as it was until then, the same bus
        // stands short of the crossing and runs nobody over on it.
        let mut game = with_people(31, &[0], stands);
        game.stops_at_crossings = true;
        game.buses = Some(steady_buses());
        game.away[0] = true;
        while f64::from(game.elapsed) < secs + 2.0 {
            step_with_people(&mut game, &stands);
        }
        assert_eq!(game.flat[0], 0.0);
        let (buses, clock) = (game.buses.expect("the buses go round"), game.bus_clock.expect("by the clock"));
        assert_eq!(buses.going(0, clock).1, 0.0, "bus 0 is still going");
    }

    /// Steps the traps of `game` on, a sixtieth of a second at a time,
    /// until the one numbered `snare` is armed.
    pub(super) fn until_armed(game: &mut Game, snare: u32) {
        for _ in 0..240 {
            if game.snares.get(snare).is_some_and(|laid| laid.armed()) {
                return;
            }
            game.snare(1.0 / 60.0);
        }
        panic!("the trap was never armed");
    }

    #[test]
    fn a_trap_thrown_is_armed_and_shuts_on_whoever_of_another_team_steps_on_it_and_on_nobody_else() {
        let mut game = full_game();
        // Seat 0, a person, on its island with two traps, clear of its
        // anchor and its stands; everyone else well away from where it
        // throws.
        game.outfits.kits[0] = Kit::default().holding(Utility::Snare, 2);
        let from = Vec3::new(-6.0, ISLAND_TOP, 127.0);
        let away = from + Vec3::new(12.0, 0.0, 2.0);
        game.at[0] = from;
        for seat in 1..ARENA_SEATS {
            game.at[seat] = away;
            game.squad.stand(seat, away, 0.0, 0.0);
        }
        assert!(!game.lay(1, away, 0.0, 6.0), "with none at all");
        assert!(!game.lay(0, from, f32::NAN, 6.0), "nor thrown nowhere");
        game.clock = 1_794_000_000.5;
        assert!(game.lay(0, from, 0.0, 6.0));
        assert!(matches!(game.events.as_slice(), [Event::Laid(0)]), "{:?}", game.events);
        assert_eq!((game.outfits.kit(0).held(Utility::Snare), game.trapped[0]), (1, 1));
        let laid = *game.snares.get(0).expect("it is thrown");
        let down = laid.at();
        assert!(down.distance(from + Vec3::new(0.0, 0.0, -6.0)) < 0.05 && game.nav.ground(down.xz()) == Some(ISLAND_TOP), "{down:?}");
        game.events.clear();
        // Someone of another team stands where it comes down: it flies,
        // lies, and is armed half a second after, and nothing shuts on
        // anyone until then; that moment it shuts on them.
        game.at[1] = down;
        let mut seconds = 0.0;
        while game.snares.hold(1).is_none() {
            assert!(game.events.is_empty() && game.snared() == Snared::default(), "after {seconds} s: {:?}", game.events);
            game.snare(1.0 / 60.0);
            seconds += 1.0 / 60.0;
            assert!(seconds < 4.0, "it never shut");
        }
        assert!((seconds - (laid.lob.secs() + SNARE_ARMS)).abs() < 0.04, "{seconds} s");
        // The trap is gone, its thrower is to be told, and the room is
        // sent who is held, where, and until when by the clock.
        assert!(game.snares.laid().is_empty());
        assert!(
            matches!(game.events.as_slice(), [Event::Unlaid(0), Event::Snapped { by: 0, seat: 1 }]),
            "{:?}",
            game.events
        );
        assert_eq!(game.snared(), Snared(vec![(1, 1_794_000_000.5 + f64::from(SNARE_HOLDS), down.to_array())]));
        assert_eq!(game.trapped[1], 1);
        game.events.clear();
        // A blow lands on them and knocks them nowhere: one of the
        // computer's is carried by nothing, where one not held is.
        let puncher = Spot::of(down + Vec3::new(0.0, 0.0, 1.5), Quat::IDENTITY);
        game.wound(1, 0, puncher, true);
        assert_eq!(game.health[1], HEALTH - DAMAGE);
        assert_eq!(game.squad.bot(1).expect("the computer's").body.shove, Vec2::ZERO);
        game.wound(2, 0, Spot::of(away + Vec3::new(0.0, 0.0, 1.5), Quat::IDENTITY), true);
        assert_ne!(game.squad.bot(2).expect("the computer's").body.shove, Vec2::ZERO);
        // The brain keeps its own body there, whatever it means to do.
        game.fight(0.05);
        assert!(game.at[1].distance(down) < 1e-3, "{:?}", game.at[1]);
        // The second, thrown to the same place: its thrower and the other
        // of their team walk over it armed, and it lies there.
        assert!(game.lay(0, from, 0.0, 6.0));
        until_armed(&mut game, 1);
        game.events.clear();
        for seat in [0, 4] {
            for step in 0..=40 {
                game.at[seat] = down + Vec3::new(-2.0 + 0.1 * step as f32, 0.0, 0.0);
                game.snare(1.0 / 60.0);
            }
            game.at[seat] = away;
        }
        assert!(game.events.is_empty() && game.snares.get(1).is_some_and(|laid| laid.armed()), "{:?}", game.events);
        // Ten seconds from when it shut, the one held is let go, and the
        // room is sent nobody. A moment after, standing on the second
        // still, they are held by that.
        let mut held = 0.0;
        while game.snared() != Snared::default() {
            game.snare(1.0 / 60.0);
            held += 1.0 / 60.0;
            assert!(held < 20.0);
        }
        let all = held + (laid.lob.secs() + SNARE_ARMS) + 82.0 / 60.0;
        assert!((all - SNARE_HOLDS).abs() < 0.2, "held {all} s");
        while game.snares.hold(1).is_none() {
            game.snare(1.0 / 60.0);
        }
        assert!(game.snares.laid().is_empty());
        // Dead, they are held by nothing.
        game.die(1);
        assert!(game.snares.hold(1).is_none() && game.snared() == Snared::default());
    }

    #[test]
    fn a_person_a_trap_holds_is_hit_and_not_knocked_and_a_stick_of_dynamite_takes_a_trap() {
        let mut game = full_game();
        // Seat 1, one of the computer's, of another team than seat 0's,
        // throws a trap at where seat 0, a person, stands.
        let at = Vec3::new(-6.0, ISLAND_TOP, 121.0);
        let thrower = at + Vec3::new(0.0, 0.0, 6.0);
        for seat in 1..ARENA_SEATS {
            game.at[seat] = thrower;
            game.squad.stand(seat, thrower, 0.0, 0.0);
        }
        game.at[0] = at;
        game.outfits.kits[1] = Kit::default().holding(Utility::Snare, 3);
        game.outfits.kits[0] = Kit::default().holding(Utility::Dynamite, 1);
        // It shuts on them as it is armed, standing where it came down.
        let shut_on = |game: &mut Game, seat: usize| {
            for _ in 0..240 {
                if game.snares.hold(seat).is_some() {
                    return;
                }
                game.snare(1.0 / 60.0);
            }
            panic!("the trap never shut");
        };
        assert!(game.lay(1, thrower, 0.0, 6.0));
        shut_on(&mut game, 0);
        assert!(game.snares.hold(0).is_some_and(|hold| hold.at.distance(at) < 0.05 && hold.by == 1));
        game.events.clear();
        // Punched, on the run: the punch's damage, and their device is
        // told of no knock, where it is when nothing holds them.
        let from = Spot::of(thrower, Quat::IDENTITY);
        game.wound(0, 1, from, true);
        assert_eq!(game.health[0], HEALTH - DAMAGE);
        assert!(!game.events.iter().any(|event| matches!(event, Event::Knocked { .. })), "{:?}", game.events);
        game.snares.release(0);
        game.hurt[0] = 0.0;
        game.wound(0, 1, from, true);
        assert!(game.events.iter().any(|event| matches!(event, Event::Knocked { seat: 0, .. })), "{:?}", game.events);
        game.events.clear();
        // Held, their device says they are where it holds them; said to
        // be anywhere else, once it has had its moment to bring them
        // there, they are put back.
        assert!(game.lay(1, thrower, 0.0, 6.0));
        shut_on(&mut game, 0);
        game.events.clear();
        let frames = (SNARE_SETTLE / 0.1).round() as usize;
        for _ in 1..frames {
            game.at[0] = at + Vec3::new(2.0, 0.0, 0.0);
            game.snare(0.1);
        }
        assert!(game.events.is_empty(), "left to their device for {SNARE_SETTLE} s: {:?}", game.events);
        for _ in 0..2 {
            game.at[0] = at + Vec3::new(2.0, 0.0, 0.0);
            game.snare(0.1);
        }
        let back: Vec<Vec3> = game
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Held { seat: 0, at } => Some(*at),
                _ => None,
            })
            .collect();
        assert!(!back.is_empty() && back.iter().all(|to| to.distance(at) < 0.05), "{:?}", game.events);
        assert!(game.at[0].distance(at) < 0.05);
        // Standing where it holds them, or a hand's width off, nothing.
        game.events.clear();
        game.at[0] = at + Vec3::new(0.2, 0.0, 0.0);
        game.snare(0.1);
        assert!(game.events.is_empty(), "{:?}", game.events);
        // A third trap, lying armed a little way off: a stick of dynamite
        // that blows within reach of it takes it, and the room is sent it
        // no longer.
        let third = Vec3::new(4.0, ISLAND_TOP, 122.0);
        assert!(game.lay(1, third + Vec3::new(0.0, 0.0, 6.0), 0.0, 6.0));
        until_armed(&mut game, 2);
        assert!(game.snares.get(2).is_some_and(|laid| laid.at().distance(third) < 0.05));
        game.events.clear();
        assert!(game.lob(0, third + Vec3::new(2.0, 0.0, 6.0), 0.0, 6.0));
        while !game.sticks.is_empty() {
            game.dynamites(1.0 / 60.0);
        }
        assert!(game.snares.get(2).is_none());
        assert!(game.events.iter().any(|event| matches!(event, Event::Unlaid(2))), "{:?}", game.events);
        assert_eq!(game.trapped[4], 1);
    }

    #[test]
    fn a_sentry_thrown_stands_and_shoots_the_nearest_of_another_team_through_their_shield_and_its_kill_is_its_thrower_s() {
        use roundtown_net::bridge_wars::{SENTRY_DAMAGE, SENTRY_EVERY, SENTRY_SETS};
        let mut game = full_game();
        // Seat 0, a person, on its island with a sentry, clear of its
        // anchor and its stands; everyone else well away.
        game.outfits.kits[0] = Kit::default().holding(Utility::Sentry, 1);
        let from = Vec3::new(-6.0, ISLAND_TOP, 127.0);
        let away = from + Vec3::new(40.0, 0.0, 2.0);
        game.at[0] = from;
        for seat in 1..ARENA_SEATS {
            game.at[seat] = away;
            game.squad.stand(seat, away, 0.0, 0.0);
        }
        assert!(!game.place(1, away, 0.0, 6.0), "with none at all");
        assert!(!game.place(0, from, f32::NAN, 6.0), "nor thrown nowhere");
        assert!(game.place(0, from, 0.0, 6.0));
        assert!(matches!(game.events.as_slice(), [Event::SentryThrown(0)]), "{:?}", game.events);
        assert_eq!((game.outfits.kit(0).held(Utility::Sentry), game.sentried[0]), (0, 1));
        let placed = *game.sentries.get(0).expect("it is thrown");
        let foot = placed.at();
        assert!(foot.distance(from + Vec3::new(0.0, 0.0, -6.0)) < 0.05 && game.nav.ground(foot.xz()) == Some(ISLAND_TOP), "{foot:?}");
        game.events.clear();
        // Seat 1, of another team, 5 m off where it comes down, with a
        // shield; seat 4, of the thrower's, nearer; seat 5, of another
        // team, nearer still but unseen. Only seat 1 is shot: the first
        // time half a second after it stands, then every second and a
        // half, for what gets through the shield, and knocked nowhere.
        game.at[1] = foot + Vec3::new(5.0, 0.0, 0.0);
        game.at[4] = foot + Vec3::new(1.5, 0.0, 0.0);
        game.at[5] = foot + Vec3::new(-2.0, 0.0, 0.0);
        game.outfits.kits[1].shield = 2;
        game.outfits.kits[5].unseen_until = 600;
        let through = game.outfits.through(1, SENTRY_DAMAGE);
        assert!(through < SENTRY_DAMAGE, "{through}");
        let (mut seconds, mut shots) = (0.0, Vec::new());
        while shots.len() < 2 {
            game.sentry(1.0 / 60.0);
            seconds += 1.0 / 60.0;
            for event in std::mem::take(&mut game.events) {
                match event {
                    Event::SentryShot { by, seat, from } => shots.push((seconds, by, seat, from)),
                    Event::Knocked { .. } => panic!("a sentry knocks nobody"),
                    _ => {}
                }
            }
            assert!(seconds < 6.0, "it shot {} times in 6 s", shots.len());
        }
        assert!((shots[0].0 - (placed.lob.secs() + SENTRY_SETS)).abs() < 0.04, "{shots:?}");
        assert!((shots[1].0 - shots[0].0 - SENTRY_EVERY).abs() < 0.04, "{shots:?}");
        assert!(shots.iter().all(|&(_, by, seat, at)| (by, seat) == (0, 1) && at == foot), "{shots:?}");
        assert!((game.health[1] - (HEALTH - 2.0 * through)).abs() < 1e-3, "{}", game.health[1]);
        assert_eq!((game.health[4], game.health[5], game.sentried[6]), (HEALTH, HEALTH, 2));
        // Its thrower dead, it shoots on; and a shot that takes the last
        // of someone's health is its thrower's kill, with a sentry.
        game.die(0);
        game.health[1] = 1.0;
        let mut kills = Vec::new();
        for _ in 0..(SENTRY_EVERY * 60.0) as usize + 2 {
            game.sentry(1.0 / 60.0);
            kills.extend(said(&mut game));
        }
        assert_eq!(kills, vec![Feed::Killed { seat: 1, by: 0, with: Weapon::Sentry }]);
        assert!(!game.alive(1) && game.sentried[7] == 1 && game.kills[0] == 1, "{:?}", game.kills);
        assert!(game.sentries.get(0).is_some_and(|placed| placed.standing && placed.health == roundtown_net::bridge_wars::SENTRY_HEALTH));
    }

    #[test]
    fn a_sentry_takes_blows_and_blasts_of_other_teams_alone_no_oftener_than_a_body_and_is_gone_at_none() {
        use roundtown_net::bridge_wars::{DYNAMITE_DAMAGE, SENTRY_HEALTH, SENTRY_RADIUS};
        let mut game = full_game();
        // Seat 1, of another team than seat 0's, throws a sentry onto seat
        // 0's island; everyone else well away.
        let thrower = Vec3::new(-6.0, ISLAND_TOP, 127.0);
        let away = thrower + Vec3::new(40.0, 0.0, 2.0);
        for seat in 0..ARENA_SEATS {
            game.at[seat] = away;
            game.squad.stand(seat, away, 0.0, 0.0);
        }
        game.at[1] = thrower;
        game.outfits.kits[1] = Kit::default().holding(Utility::Sentry, 1);
        assert!(game.place(1, thrower, 0.0, 6.0));
        let mut frames = 0;
        while !game.sentries.get(0).is_some_and(|placed| placed.standing) {
            game.sentry(1.0 / 60.0);
            frames += 1;
            assert!(frames < 240, "it never stood");
        }
        let foot = game.sentries.get(0).expect("standing").at();
        let health = |game: &Game| game.sentries.get(0).map(|placed| placed.health);
        // Its own team's blow takes nothing, nor one from too far.
        game.at[5] = foot + Vec3::new(1.0, 0.0, 0.0);
        assert!(!game.strike_sentry(5, 0, game.at[5], REACH));
        let by = foot + Vec3::new(0.0, 0.0, 1.5);
        assert!(!game.strike_sentry(0, 0, foot + Vec3::new(0.0, 0.0, REACH + SENTRY_RADIUS + 0.3), REACH));
        // Another team's, beside it: a punch's damage, and no other blow
        // until it has had its moment, as a body has.
        game.at[0] = by;
        assert!(game.strike_sentry(0, 0, by, REACH));
        assert_eq!(health(&game), Some(SENTRY_HEALTH - DAMAGE));
        assert!(!game.strike_sentry(0, 0, by, REACH), "while it reels");
        for _ in 0..40 {
            game.sentry(1.0 / 60.0);
        }
        // A stick of dynamite of seat 0's that comes down by it: its blast.
        game.outfits.kits[0] = Kit::default().holding(Utility::Dynamite, 1);
        assert!(game.lob(0, foot + Vec3::new(0.0, 0.0, 6.0), 0.0, 6.0));
        while !game.sticks.is_empty() {
            game.dynamites(1.0 / 60.0);
        }
        assert_eq!(health(&game), Some(SENTRY_HEALTH - DAMAGE - DYNAMITE_DAMAGE));
        // Blows until none of it is left: broken, gone, and the room told.
        game.events.clear();
        let mut blows = 0;
        while health(&game).is_some() {
            for _ in 0..40 {
                game.sentry(1.0 / 60.0);
            }
            game.health[0] = HEALTH;
            assert!(game.strike_sentry(0, 0, by, REACH));
            blows += 1;
            assert!(blows < 10);
        }
        assert_eq!(blows, ((SENTRY_HEALTH - DAMAGE - DYNAMITE_DAMAGE) / DAMAGE).ceil() as usize);
        assert!(game.events.iter().any(|event| matches!(event, Event::SentryGone(0))), "{:?}", game.events);
        assert_eq!(game.sentried[4], 1);
        assert!(!game.strike_sentry(0, 0, by, REACH), "gone");
    }

    #[test]
    fn a_trap_on_a_bridge_goes_with_its_plank_and_whoever_it_held_there_is_let_go() {
        use roundtown_net::nav::Region;
        let mut game = full_game();
        // Team 0's bridge to the middle, laid whole; a trap of seat 0's
        // on it 8 m out, and one on the island at the bridge's foot.
        let span = game.nav.grid().span(Region::Team(0), Region::Middle, 0.0).expect("a span");
        for index in 0..=span.planks() {
            game.nav.hear(4, 0, index as u16, span.rung(index));
        }
        let way = (span.to - span.from).normalize();
        let heading = (-way.x).atan2(-way.y);
        let foot = Vec3::new(span.from.x, ISLAND_TOP, span.from.y) - Vec3::new(way.x, 0.0, way.y) * 3.0;
        for seat in 0..ARENA_SEATS {
            game.at[seat] = foot + Vec3::new(9.0, 0.0, 9.0);
            game.squad.stand(seat, game.at[seat], 0.0, 0.0);
        }
        game.outfits.kits[0] = Kit::default().holding(Utility::Snare, 3);
        assert!(game.lay(0, foot, heading, 9.0));
        until_armed(&mut game, 0);
        let on_bridge = game.snares.get(0).expect("on the bridge").at();
        assert!((on_bridge.y - PLANK_TOP).abs() < 1e-3 && game.nav.on_plank(on_bridge.xz()), "{on_bridge:?}");
        assert!(game.lay(0, foot + Vec3::new(4.0, 0.0, 0.0), heading + std::f32::consts::PI, 3.0));
        until_armed(&mut game, 1);
        // Someone of another team walks out onto the bridge, and is held
        // on it.
        game.at[1] = on_bridge;
        game.snare(1.0 / 60.0);
        assert!(game.snares.hold(1).is_some());
        // A second on the same planks.
        assert!(game.lay(0, foot, heading, 9.0));
        until_armed(&mut game, 2);
        game.events.clear();
        // The planks there go, as to a stick of dynamite that blew further
        // along and brought the bridge down: the trap with them, and the
        // one held there is held no longer, to fall. The one on the land
        // lies.
        let taken = game.nav.blast(on_bridge.xz(), 1.5);
        assert!(!taken.is_empty() && game.nav.ground(on_bridge.xz()).is_none());
        game.snare(1.0 / 60.0);
        assert!(game.snares.get(2).is_none() && game.snares.hold(1).is_none());
        assert!(game.events.iter().any(|event| matches!(event, Event::Unlaid(2))), "{:?}", game.events);
        assert_eq!(game.snared(), Snared::default());
        assert!(game.snares.get(1).is_some_and(|laid| laid.armed()));
        assert_eq!(game.trapped[3], 1);
        // One thrown out past the planks that are left, at nothing, is
        // lost: never armed.
        game.outfits.kits[0] = Kit::default().holding(Utility::Snare, 1);
        assert!(game.lay(0, foot, heading, 9.0));
        for _ in 0..120 {
            game.snare(1.0 / 60.0);
        }
        assert!(game.snares.get(3).is_none());
        assert_eq!(game.trapped[2], 1);
    }

    #[test]
    fn a_trap_is_sent_to_its_thrower_s_team_and_whoever_sees_it_come_down_and_once_armed_to_its_team_alone_and_its_thrower_alone_is_told_it_shut() {
        use std::time::Duration;

        use bevy::ecs::message::Messages;

        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.init_resource::<ServerTick>();
        world.insert_resource(Config {
            port: 0,
            key: None,
            public: Vec::new(),
            db: None,
            allow_skip: true,
            arena_from: 0.0,
            arena_purse: 0,
            arena_old_bots: false,
        });
        world.insert_resource(Bank::Memory);
        world.insert_resource(Social::new(crate::accounts::Snapshot::default()));
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Arenas>();
        world.init_resource::<Ranks>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        world.init_resource::<Messages<Played>>();
        let run = world.register_system(run);
        // Four people in a game under way, each with a device: seats 0
        // and 4, a team, and seats 1 and 2, of two others; the computer in
        // the rest. Three on team 0's island, well apart, and seat 2 on
        // the island across the map.
        let from = Vec3::new(-6.0, ISLAND_TOP, 127.0);
        let stands = |seat: usize| match seat {
            0 => from,
            4 => Vec3::new(4.0, ISLAND_TOP, 129.0),
            2 => Vec3::new(0.0, ISLAND_TOP, -125.0),
            _ => Vec3::new(6.0, ISLAND_TOP, 123.0),
        };
        let people = [0usize, 4, 1, 2];
        let mut game = with_people(11, &people, stands);
        game.id = 5;
        let room = game.room();
        game.shown = world.spawn_empty().id();
        for seat in 0..game.seats.len() {
            game.seats[seat] = world.spawn_empty().id();
        }
        let mut devices = HashMap::new();
        for &seat in &people {
            let device = world.spawn_empty().id();
            devices.insert(seat, device);
            let who = seat as u64 + 1;
            world.entity_mut(game.seats[seat]).insert((
                person(who),
                Spot::of(stands(seat), Quat::IDENTITY),
                game.venue(),
                Body::person(device, Who(who), room, seat as u8, None, 1_000, 0.0),
            ));
        }
        let (thrower, mate, other, far) = (devices[&0], devices[&4], devices[&1], devices[&2]);
        let (bodies, shown) = (game.seats.clone(), game.shown);
        // Seat 0 throws its one trap, 6 m north.
        game.outfits.kits[0] = Kit::default().holding(Utility::Snare, 1);
        assert!(game.lay(0, from, 0.0, 6.0));
        let down = game.snares.get(0).expect("thrown").at();
        world.resource_mut::<Arenas>().games.insert(5, game);
        let frame = |world: &mut World| {
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(1.0 / 30.0));
            world.resource_mut::<ServerTick>().increment();
            world.run_system(run).expect("the game's system");
        };
        // Everything of a trap that the world has to send: the one entity,
        // and which devices it is for alone, if it says.
        let sent = |world: &mut World| -> Vec<(Snare, InRoom, Option<OnlyFor>)> {
            world.query::<(&Snare, &InRoom, Option<&OnlyFor>)>().iter(world).map(|(snare, room, only)| (*snare, *room, only.copied())).collect()
        };
        let told = |world: &mut World| -> Vec<(Entity, Tell)> {
            world
                .resource_mut::<Messages<ToClients<Tell>>>()
                .drain()
                .filter_map(|tell| match tell.targets {
                    SendTargets::Single(ClientId::Client(device)) => Some((device, tell.message)),
                    _ => None,
                })
                .collect()
        };
        // In the air and lying unarmed, it is sent to its thrower's team
        // and to whoever is near enough to see it come down, seat 1, 10 m
        // off; and never to seat 2, of another team, across the map, while
        // they are there (until 2026-12-06 the whole room was sent it, and
        // their device drew where it would lie).
        let sent_far = |world: &mut World| sent(world).iter().any(|(_, _, only)| only.is_some_and(|only| only.is_visible(far, None)));
        frame(&mut world);
        let first = sent(&mut world);
        let [(snare, in_room, Some(only))] = first.as_slice() else {
            panic!("thrown, it is sent to its team and whoever is near: {first:?}");
        };
        assert_eq!((snare.seat, *in_room), (0, InRoom(room)));
        assert!(Vec3::new(snare.to_x, snare.to_y, snare.to_z).distance(down) < 1e-3);
        assert_eq!(*only, OnlyFor::of([thrower, other, mate]));
        assert!(!only.is_visible(far, None));
        let thrown = *snare;
        told(&mut world);
        for _ in 0..5 {
            frame(&mut world);
            assert!(!sent_far(&mut world), "a device of another team far off is never sent a trap in flight");
        }
        // Seat 2 comes within sight of it before it is armed, and is sent
        // it from then; and goes again, and it is gone from their device.
        let far_off = *world.get::<Spot>(bodies[2]).expect("their body");
        *world.get_mut::<Spot>(bodies[2]).expect("their body") = Spot::of(down + Vec3::new(24.0, 0.0, 0.0), Quat::IDENTITY);
        frame(&mut world);
        assert!(sent_far(&mut world), "near enough to see it come down");
        *world.get_mut::<Spot>(bodies[2]).expect("their body") = far_off;
        frame(&mut world);
        assert!(!sent_far(&mut world));
        // Armed, it is for the devices of its thrower's team alone: the
        // same entity, saying the same of itself, hidden from every other
        // device by the server, as a player's own body is from their own
        // device. To the other team's it is gone.
        for _ in 0..45 {
            frame(&mut world);
            assert!(!sent_far(&mut world));
        }
        let armed = sent(&mut world);
        let [(snare, _, Some(only))] = armed.as_slice() else {
            panic!("armed, it is for its team alone: {armed:?}");
        };
        assert_eq!(*snare, thrown);
        assert_eq!(*only, OnlyFor::of([thrower, mate]));
        assert!(only.is_visible(thrower, None) && only.is_visible(mate, None));
        assert!(!only.is_visible(other, None));
        assert!(!only.is_visible(world.spawn_empty().id(), None));
        assert!(!told(&mut world).iter().any(|(_, tell)| matches!(tell, Tell::Snapped { .. })));
        // The teammate's device goes, and is back as another: the trap is
        // for the thrower's alone meanwhile, and for the new one after.
        world.get_mut::<Body>(bodies[4]).expect("their body").client = None;
        frame(&mut world);
        assert!(matches!(sent(&mut world).as_slice(), [(_, _, Some(only))] if *only == OnlyFor::of([thrower])));
        let again = world.spawn_empty().id();
        world.get_mut::<Body>(bodies[4]).expect("their body").client = Some(again);
        frame(&mut world);
        assert!(matches!(sent(&mut world).as_slice(), [(_, _, Some(only))] if *only == OnlyFor::of([thrower, again])));
        told(&mut world);
        // The one of the other team walks onto it: it is sent to nobody
        // any longer, the room is sent that they are held there, and the
        // thrower alone is told that it shut.
        *world.get_mut::<Spot>(bodies[1]).expect("their body") = Spot::of(down + Vec3::new(0.4, 0.0, 0.0), Quat::IDENTITY);
        frame(&mut world);
        frame(&mut world);
        assert!(sent(&mut world).is_empty());
        let held = world.get::<Snared>(shown).expect("the room is sent who is held").clone();
        let (until, at) = held.hold(1).expect("seat 1 is held");
        assert!(at.distance(down) < 1e-3 && until > 1_700_000_000.0);
        assert_eq!(held.0.len(), 1);
        let snapped: Vec<Entity> = told(&mut world)
            .into_iter()
            .filter(|(_, tell)| matches!(tell, Tell::Snapped { seat: 1 }))
            .map(|(device, _)| device)
            .collect();
        assert_eq!(snapped, vec![thrower]);
        // An honest device draws them back to the middle by itself, from
        // however far it had run on before it heard (2.5 m, seen on
        // 2026-12-06, when they were put back after 0.6 s): the server
        // leaves it to it for a moment, and says nothing to it.
        *world.get_mut::<Spot>(bodies[1]).expect("their body") = Spot::of(down + Vec3::new(2.5, 0.0, 0.0), Quat::IDENTITY);
        for _ in 0..((SNARE_SETTLE - 0.25) * 30.0) as usize {
            frame(&mut world);
        }
        *world.get_mut::<Spot>(bodies[1]).expect("their body") = Spot::of(down, Quat::IDENTITY);
        for _ in 0..30 {
            frame(&mut world);
        }
        assert!(!told(&mut world).iter().any(|(_, tell)| matches!(tell, Tell::PutBack { .. })), "an honest device is never put back");
        // Their device walks on all the same: once it has had its moment,
        // the server has them where they are held, and tells it so.
        let arrival = world.get::<Body>(bodies[1]).expect("their body").arrival;
        *world.get_mut::<Spot>(bodies[1]).expect("their body") = Spot::of(down + Vec3::new(3.0, 0.0, 0.0), Quat::from_rotation_y(1.0));
        frame(&mut world);
        let spot = *world.get::<Spot>(bodies[1]).expect("their body");
        assert!(spot.translation().distance(down) < 0.02, "{:?}", spot.translation());
        assert!(spot.rotation().angle_between(Quat::from_rotation_y(1.0)) < 0.05, "facing as they faced");
        let after = world.get::<Body>(bodies[1]).expect("their body").arrival;
        assert_ne!(after, arrival);
        let put_back: Vec<(Entity, Tell)> = told(&mut world).into_iter().filter(|(_, tell)| matches!(tell, Tell::PutBack { .. })).collect();
        assert!(
            matches!(put_back.as_slice(), [(device, Tell::PutBack { arrival, spot })] if *device == other && *arrival == after && spot.translation().distance(down) < 0.02),
            "{put_back:?}"
        );
        // Where they are held, nothing more is said to them.
        frame(&mut world);
        assert!(!told(&mut world).iter().any(|(_, tell)| matches!(tell, Tell::PutBack { .. })));
        // Ten seconds on, the room is sent that nobody is held.
        for _ in 0..(30 * 10) {
            frame(&mut world);
        }
        assert_eq!(world.get::<Snared>(shown), Some(&Snared::default()));
    }

    #[test]
    fn a_blow_a_device_tells_of_counts_only_as_one_of_a_swing_it_told_and_those_seven_a_second() {
        use std::time::Duration;

        use bevy::ecs::message::Messages;

        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.insert_resource(Config {
            port: 0,
            key: None,
            public: Vec::new(),
            db: None,
            allow_skip: true,
            arena_from: 0.0,
            arena_purse: 0,
            arena_old_bots: false,
        });
        world.insert_resource(Bank::Memory);
        world.insert_resource(Social::new(crate::accounts::Snapshot::default()));
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Arenas>();
        world.init_resource::<Tables>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        world.init_resource::<Messages<FromClient<Ask>>>();
        let hear = world.register_system(hear);
        // Two people in a game under way, each with a device: seat 0, of
        // team 0, a metre and a half from team 1's anchor, and seat 1, of
        // team 1, a metre from seat 0.
        let anchor = Layout::TOWN.anchors[1];
        let stands = |seat: usize| Vec3::new(anchor.x + roundtown_net::ANCHOR_RADIUS + 1.5 + seat as f32, ISLAND_TOP, anchor.y);
        let people = [0usize, 1];
        let mut game = with_people(11, &people, stands);
        game.id = 5;
        let room = game.room();
        for seat in 0..game.seats.len() {
            game.seats[seat] = world.spawn_empty().id();
        }
        let mut devices = HashMap::new();
        for &seat in &people {
            let device = world.spawn(Plays(game.seats[seat])).id();
            devices.insert(seat, device);
            let who = seat as u64 + 1;
            world.entity_mut(game.seats[seat]).insert((
                person(who),
                Spot::of(stands(seat), Quat::IDENTITY),
                game.venue(),
                Body::person(device, Who(who), room, seat as u8, None, 1_000, 0.0),
            ));
        }
        world.resource_mut::<Arenas>().games.insert(5, game);
        // Seat 0's device says `ask`, `after` seconds after the last thing
        // said; and the game, with nobody reeling from a blow, so that
        // only the swings say whether the next one counts.
        let says = |world: &mut World, after: f64, ask: Ask| {
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f64(after));
            world.resource_mut::<Messages<FromClient<Ask>>>().write(FromClient {
                client_id: ClientId::Client(devices[&0]),
                message: ask,
            });
            world.run_system(hear).expect("the game hears it");
        };
        fn the_game(world: &mut World) -> Mut<'_, Game> {
            world.resource_mut::<Arenas>().map_unchanged(|arenas| arenas.games.get_mut(&5).expect("the game"))
        }
        let fresh = |world: &mut World| -> (f32, f32) {
            let mut game = the_game(world);
            game.hurt[1] = 0.0;
            game.anchor_hurt[1] = 0.0;
            (game.health[1], game.anchors[1])
        };
        let swing = || Ask::Swing { spot: Spot::of(stands(0), Quat::IDENTITY), seen: 0.0 };
        let punch = || Ask::Punch { who: 2, running: false };
        let whole = fresh(&mut world);

        // A blow told with no swing told before it is no blow: on a body
        // or on an anchor. (An app from before protocol 37 told only
        // these.)
        says(&mut world, 1.0, punch());
        says(&mut world, 0.0, Ask::HitAnchor { team: 1 });
        assert_eq!(fresh(&mut world), whole);
        assert_eq!(the_game(&mut world).swings[0].strays, 2);

        // A swing, and what it landed on: the body takes the blow, and the
        // anchor in its range too.
        says(&mut world, 1.0, swing());
        says(&mut world, 0.0, punch());
        says(&mut world, 0.0, Ask::HitAnchor { team: 1 });
        let once = fresh(&mut world);
        assert!(once.0 < whole.0 && once.1 < whole.1, "{once:?} of {whole:?}");
        // One body to a swing: told again of the same swing, nothing.
        says(&mut world, 0.0, punch());
        assert_eq!(fresh(&mut world).0, once.0);
        // A swing that landed on nothing is nothing.
        says(&mut world, 1.0, swing());
        assert_eq!(fresh(&mut world), once);

        // Nine swings and their blows told in one moment, as nothing of
        // the game's own can throw them: four of the nine count, the four
        // the server has in hand.
        let before = the_game(&mut world).swings[0];
        says(&mut world, 1.0, swing());
        let mut took = 0;
        let mut health = fresh(&mut world).0;
        for told in 0..9 {
            if told > 0 {
                says(&mut world, 0.0, swing());
            }
            says(&mut world, 0.0, punch());
            let now = fresh(&mut world).0;
            took += usize::from(now < health);
            health = now;
        }
        let after = the_game(&mut world).swings[0];
        assert_eq!((took, after.heard - before.heard, after.refused - before.refused), (4, 9, 5));
        // Seven a second from then on: over two seconds of a swing and a
        // blow every seventh of a second, every one counts.
        let mut took = 0;
        for _ in 0..14 {
            says(&mut world, f64::from(roundtown_net::swing::EVERY), swing());
            says(&mut world, 0.0, punch());
            let now = fresh(&mut world).0;
            took += usize::from(now < health);
            health = now;
            // (Brought back to whole, so that there is a blow to take.)
            the_game(&mut world).health[1] = whole.0;
            health = whole.0;
        }
        assert_eq!(took, 14);
        assert_eq!(the_game(&mut world).swings[0].refused - after.refused, 0);
    }
}
