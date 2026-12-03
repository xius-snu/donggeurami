//! House Builder, on the server: every game, from the queue to the results,
//! on the server's clock.
//!
//! Devices show what it says — the stage, the time left and the theme
//! ([`Round`]), who is playing ([`Seats`]) and every piece put down
//! ([`Built`]) — send what their player does ([`Ask::Play`], [`Ask::Rate`],
//! [`Ask::Put`], [`Ask::Take`], [`Ask::Leave`]), and are moved by it: to the
//! lobby, to their plots, round the houses and to the winner's, where the
//! results are up for [`RESULTS_SECS`] before everyone still there is sent
//! back to the town.
//!
//! A game is a room of its own ([`Room::Game`]): its lobby, its plots,
//! everyone in it and every piece down in it. Whoever wants to play goes into
//! the game filling now. After [`PEOPLE_WAIT`] seconds of waiting for people,
//! the computer takes the seats still empty, one at a time, as it does
//! offline. Its players stand where they arrive (the server has no islands
//! for them to walk on), build a house each as building begins, and rate
//! every house by what they see there (since 2026-11-29; nothing, and at
//! random, until then).
//!
//! Every game is kept in [`Games`]; the entity its room is sent, with its
//! [`Round`] and [`Seats`], only mirrors it.
//!
//! The fee is taken when you join, and every place is paid its prize
//! ([`PRIZES`]) once the game is over: in the database, each in one
//! transaction with the line saying why (`accounts`), or without one, in
//! memory, which every connection starts again at [`STARTING_BALANCE`].
//! Since 2026-11-18 the four games played at tables take fees too
//! (`tables`): every answer from the database says which game it is the fee
//! of, and only House Builder's seat anyone here ([`paid`]).
//!
//! **Since 2026-11-29** (`roundtown_net::builder`): every builder has the
//! game's purse to build with ([`Game::budget`]), and nothing is let stand
//! on a plot that comes to more than it, nor anything but a building;
//! what is painted of each piece is kept ([`Game::coats`]) and told to
//! every device in the game that asked ([`PaintWatcher`]); the computer's
//! players build a house each as building begins ([`build_for_bots`]), and
//! rate every house by what stands on it and how much of it is painted
//! ([`tally`]), where they built nothing and rated at random until then.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use roundtown_net::builder::{self as house_builder, Coats};
use roundtown_net::rank::{self, Tier};
use roundtown_net::search::{FOUND_SECS, Search};
use roundtown_net::rules::*;
use roundtown_net::{
    Ask, At, Built, GAME_SEATS, Member, Minigame, Refusal, Round, Seats, Spot, Stage, Tell, Venue,
    arrival, standings,
};

use crate::Config;
use crate::accounts::{Bank, Charged};
use crate::fees::Paying;
use crate::players::{Accounts, Body, Everyone, Plays, SeesSearch, Who, move_to, tell, tell_search, themselves};
use crate::rank::{Played, PlayedSide, Ranks, Sat, unix_now};
use crate::rooms::{InRoom, Room, Towns};
use crate::social::Social;
use crate::tables::Tables;
use roundtown_net::social::{XP_PLACED, XP_PLAYED};

/// How long after building ends a piece put down still counts, in seconds: a
/// device puts down whatever it still had out once it hears the time is up.
const GRACE: f32 = 3.0;
/// How long a game goes on with nobody connected to it, in seconds, before it
/// is given up.
const ABANDONED: f32 = 120.0;
/// The most pieces one plot can hold, and the longest name a kind can have:
/// far more than anyone builds, so that a device gone wrong cannot fill the
/// server's memory.
const MOST_PIECES: usize = 400;
const LONGEST_KIND: usize = 48;
/// How far out a piece can be put, in metres: the edge of the world.
const FURTHEST: f32 = 600.0;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Games>()
        .add_systems(
            PreUpdate,
            (
                hear.after(ServerSystems::Receive),
                // A prize is always asked for before a fee for the next game,
                // and the database answers in the order it was asked: read
                // in that order, a body is left with the later of the two
                // (`fees::credited`, House Builder's own until 2026-11-18).
                paid.after(crate::fees::credited),
            )
                .run_if(in_state(ServerState::Running)),
        )
        .add_systems(Update, run_games.run_if(in_state(ServerState::Running)));
}

/// Every game under way, by id, and the one filling now.
#[derive(Resource, Default)]
pub(crate) struct Games {
    next: u32,
    games: HashMap<u32, Game>,
    filling: Option<u32>,
}

/// One game of House Builder.
struct Game {
    id: u32,
    /// The entity its room is sent, with its [`Round`] and [`Seats`].
    shown: Entity,
    /// Everyone's body, in seat order: a builder's plot is their seat.
    seats: Vec<Entity>,
    members: Vec<Member>,
    /// Who has left it, back to the town or for another game.
    gone: Vec<bool>,
    /// Which seats the computer is playing.
    bot: Vec<bool>,
    /// The people seated while they still stand in the town, by seat
    /// (since 2026-11-30, `roundtown_net::search`): searching, nowhere in
    /// the lobby until every seat is taken and they all go in together
    /// ([`bring_in`]).
    outside: Vec<bool>,
    /// The level of each of the computer's players, by seat (since
    /// 2026-11-30, `roundtown_net::rank`), none for a person's: what it
    /// builds and rates by, and what it counts as as the game is rated.
    tiers: Vec<Option<Tier>>,
    /// Where the people's ranks stood on average as it was found, for the
    /// computer's levels: thrown about it ([`Ranks::tier_for`]).
    standing: f32,
    stage: Stage,
    /// Seconds left of this stage.
    left: f32,
    /// Seconds since the last person was seated (since 2026-11-30: Hajun,
    /// "after 10 second elapsed time with no new player joining"; until
    /// then, seconds since the game opened).
    since_join: f32,
    /// Every seat taken, the computer's in the one moment, and the people
    /// still in the town: how long ago, until [`FOUND_SECS`] and they go
    /// in. None while it waits for people. (Until 2026-11-30 the
    /// computer's players came into the lobby one at a time.)
    found: Option<f32>,
    /// How many people those searching were last told have been found, to
    /// tell them again only as it changes; None to tell them afresh.
    told: Option<u8>,
    /// Someone has skipped the wait ([`Ask::Skip`]): every seat left is
    /// the computer's at once.
    hurried: bool,
    /// Seconds since the building ended.
    since_build: f32,
    /// Seconds with nobody connected to it.
    unwatched: f32,
    theme: u8,
    stars: [u32; GAME_SEATS],
    /// The stars each seat has given the house being visited.
    given: HashMap<u8, u8>,
    /// Every piece down, by plot and the builder's own id for it.
    pieces: HashMap<(u8, u32), Piece>,
    /// What is painted of each piece down that is painted, by plot and id
    /// (since 2026-11-29).
    coats: HashMap<(u8, u32), Coats>,
    /// What its room was last sent, to send again only what has changed.
    sent: Option<Round>,
    sent_seats: usize,
    /// Its bots and pieces have gone ([`close`]); everyone goes back to the
    /// town next tick ([`end`]).
    closing: bool,
}

/// A piece down on a plot: the entity its room is sent, with its
/// [`Built`], and what it is and where, as that says.
struct Piece {
    entity: Entity,
    kind: String,
    at: At,
}

/// A device that has asked to be told what is painted in its games of House
/// Builder ([`house_builder::Ask::Watch`], since 2026-11-29): one whose app
/// knows how to paint it. An app from before is told nothing of it, and
/// sees everything unpainted.
#[derive(Component)]
pub(crate) struct PaintWatcher;

impl Game {
    fn room(&self) -> Room {
        Room::Game(self.id)
    }

    /// What every builder has to build with in this game: its lot's purse
    /// (`roundtown_net::builder::budget`), which every device works out from
    /// the lot as it is shown it ([`Round::theme`]).
    fn budget(&self) -> u32 {
        house_builder::budget(self.theme)
    }

    /// What everything down on `plot` costs, but what stands under `but`.
    fn spent(&self, plot: u8, but: Option<u32>) -> u32 {
        house_builder::cost(
            self.pieces
                .iter()
                .filter(|((on, id), _)| *on == plot && Some(*id) != but)
                .map(|(_, piece)| piece.kind.as_str()),
        )
    }

    /// The theme the game's houses are to be built to, by its place in the
    /// game's list: the lot's low half.
    fn theme_of_houses(&self) -> u8 {
        self.theme % house_builder::THEMES
    }

    fn seat_of(&self, body: Entity) -> Option<u8> {
        self.seats
            .iter()
            .position(|&seat| seat == body)
            .map(|seat| seat as u8)
    }

    fn bots(&self) -> usize {
        self.bot.iter().filter(|&&bot| bot).count()
    }

    /// Pieces can still be put down and picked up: while the building lasts,
    /// and for a moment after.
    fn building(&self) -> bool {
        match self.stage {
            Stage::Build => true,
            Stage::Visit(_) => self.since_build < GRACE,
            _ => false,
        }
    }

    /// What the room is shown of how it is going.
    fn round(&self) -> Round {
        Round {
            stage: self.stage,
            left: match self.stage {
                Stage::Queue => 0,
                _ => self.left.max(0.0).ceil() as u16,
            },
            theme: self.theme,
        }
    }
}

impl Games {
    /// Whether the game numbered `id` can still seat `count` more: in its
    /// queue, with that many seats free.
    fn has_room(&self, id: u32, count: usize) -> bool {
        self.games
            .get(&id)
            .is_some_and(|game| {
                game.stage == Stage::Queue && game.found.is_none() && !game.closing && game.seats.len() + count <= GAME_SEATS
            })
    }

    /// The game filling now, if it still has room for `count` who go in
    /// together; otherwise a new one, the old one left to fill with whoever
    /// is in it and the computer.
    fn filling(&mut self, commands: &mut Commands, count: usize) -> &mut Game {
        let open = self.filling.filter(|&id| self.has_room(id, count));
        let id = open.unwrap_or_else(|| {
            let id = self.next;
            self.next += 1;
            let theme = fastrand::u8(..);
            let shown = commands
                .spawn((Replicated, InRoom(Room::Game(id)), Seats::default()))
                .id();
            self.games.insert(
                id,
                Game {
                    id,
                    shown,
                    seats: Vec::new(),
                    members: Vec::new(),
                    gone: Vec::new(),
                    bot: Vec::new(),
                    outside: Vec::new(),
                    tiers: Vec::new(),
                    standing: rank::START,
                    stage: Stage::Queue,
                    left: 0.0,
                    since_join: 0.0,
                    found: None,
                    told: None,
                    hurried: false,
                    since_build: 0.0,
                    unwatched: 0.0,
                    theme,
                    stars: [0; GAME_SEATS],
                    given: HashMap::new(),
                    pieces: HashMap::new(),
                    coats: HashMap::new(),
                    sent: None,
                    sent_seats: 0,
                    closing: false,
                },
            );
            info!("House Builder game {id} opened");
            self.filling = Some(id);
            id
        });
        self.games.get_mut(&id).expect("just found or made")
    }

    /// The game in `room`, and `body`'s seat in it.
    fn of(&mut self, room: Room, body: Entity) -> Option<(&mut Game, u8)> {
        let Room::Game(id) = room else {
            return None;
        };
        let game = self.games.get_mut(&id)?;
        let seat = game.seat_of(body)?;
        Some((game, seat))
    }

    /// `body` has left the game in `room` while it was going on: the
    /// connection went, and it gave the game up.
    pub(crate) fn walk_out(&mut self, room: Room, body: Entity) {
        if let Some((game, seat)) = self.of(room, body) {
            game.gone[usize::from(seat)] = true;
        }
    }

    /// Whether `body` is done with the game in `room`, at its results, and
    /// free to go into another game, as it is for another of House Builder
    /// ([`Ask::Play`]): what the four games played at tables go by
    /// (`tables`, since 2026-11-18).
    pub(crate) fn done_with(&self, room: Room, body: Entity) -> bool {
        let Room::Game(id) = room else {
            return false;
        };
        self.games
            .get(&id)
            .is_some_and(|game| game.seats.contains(&body) && matches!(game.stage, Stage::Over { .. }))
    }

    /// Who the game in `room` seated, seat by seat: for the tests of the
    /// games people come here from (`tables`).
    #[cfg(test)]
    pub(crate) fn members(&self, room: Room) -> Option<&[Member]> {
        let Room::Game(id) = room else {
            return None;
        };
        self.games.get(&id).map(|game| game.members.as_slice())
    }

    /// Whether the game in `room` is still in its lobby, filling or full
    /// and about to go: what someone's friends are told of where they are
    /// (`social`).
    pub(crate) fn queued(&self, room: Room) -> bool {
        let Room::Game(id) = room else {
            return false;
        };
        self.games
            .get(&id)
            .is_some_and(|game| matches!(game.stage, Stage::Queue | Stage::Full))
    }
}

/// Seats `body`, paid up, in the game numbered `into`, if it still has
/// room, and otherwise in the one filling now, as whoever its account is
/// (`member`, `players::themselves`). **It stays in the town, searching**
/// (since 2026-11-30, `roundtown_net::search`): out of the game it has just
/// finished, for another, of House Builder or of one of the four played at
/// tables (`tables`), it is back in the town first; and nobody goes into
/// the lobby until every seat is taken and they all go together
/// ([`bring_in`]). Until then it went into the lobby at once.
#[allow(clippy::too_many_arguments)]
fn seat(
    games: &mut Games,
    tables: &mut Tables,
    towns: &mut Towns,
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    body: Entity,
    (mut body_of, spot, venue): (Mut<Body>, Mut<Spot>, Mut<Venue>),
    member: Member,
    into: Option<u32>,
    now: f64,
) {
    let room = body_of.room;
    if !matches!(room, Room::Town(_)) {
        if let Some((old, seat)) = games.of(room, body) {
            old.gone[usize::from(seat)] = true;
        }
        tables.walk_out(room, body);
        let (channel, town_seat) = towns.sit(body, body_of.who.0, body_of.town);
        body_of.town = Some(channel);
        move_to(commands, tells, body, (body_of.reborrow(), spot, venue), Room::Town(channel), Venue::Town, town_seat, now);
    }
    let game = match into.filter(|&id| games.has_room(id, 1)) {
        Some(id) => games.games.get_mut(&id).expect("it has room, so it is there"),
        None => games.filling(commands, 1),
    };
    game.seats.push(body);
    game.members.push(member);
    game.gone.push(false);
    game.bot.push(false);
    game.outside.push(true);
    game.tiers.push(None);
    game.since_join = 0.0;
    game.told = None;
    body_of.searching = Some((Minigame::HouseBuilder, game.id));
}

/// Every seat of `game` taken, and its moment of "Game Found!" over: the
/// people seated while they stood in the town ([`Game::outside`]) go into
/// its lobby together, each told their seat as ever ([`Tell::Joined`]).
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
    for seat in 0..game.seats.len() {
        if !game.outside[seat] {
            continue;
        }
        game.outside[seat] = false;
        let body = game.seats[seat];
        let Ok((mut body_of, spot, venue, member)) = bodies.get_mut(body) else {
            continue;
        };
        // Called by their rank in House Builder from here until they are
        // out of it, as the computer's players are (since 2026-12-03,
        // Hajun's; `Ranks::called`): in the game's own list, sent again for
        // it, and on their body. Who they are now, searching from the
        // town, is their account's own.
        let called = ranks.called(member, Minigame::HouseBuilder, unix_now());
        game.members[seat] = called.clone();
        game.sent_seats = usize::MAX;
        commands.entity(body).insert(called);
        body_of.searching = None;
        towns.away(body);
        if let Some(client) = body_of.client {
            tell(tells, client, Tell::Joined { seat: seat as u8 });
        }
        move_to(commands, tells, body, (body_of, spot, venue), room, Venue::Lobby, seat as u8, now);
    }
}

/// Tells everyone of `game` searching from the town ([`Game::outside`])
/// `search`, whoever's app asked to be told (`players::SeesSearch`).
fn tell_searchers(tells: &mut MessageWriter<ToClients<Tell>>, sees: &Query<(), With<SeesSearch>>, bodies: &Bodies, game: &Game, search: Search) {
    for seat in 0..game.seats.len() {
        if game.outside[seat]
            && let Ok((body_of, ..)) = bodies.get(game.seats[seat])
        {
            tell_search(tells, sees, body_of, search);
        }
    }
}

/// The fee of `account`, seated in `game` and searching no longer before it
/// began, given back: in the database, which tells their device as it
/// answers (`fees::credited`), or without one, onto their body.
fn refund(bank: &Bank, everyone: &Everyone, bodies: &mut Bodies, tells: &mut MessageWriter<ToClients<Tell>>, account: u64, game: u32) {
    info!("House Builder game {game}: {account} gave the search up, and has the fee back");
    if bank.kept() {
        bank.credit(account, ENTRY, "House Builder refund", Some(game));
        return;
    }
    if let Some(&body) = everyone.0.get(&Who(account))
        && let Ok((mut body_of, ..)) = bodies.get_mut(body)
    {
        body_of.coins = body_of.coins.saturating_add(ENTRY);
        if let Some(client) = body_of.client {
            tell(tells, client, Tell::Balance(body_of.coins));
        }
    }
}

/// Takes `seat` of `game` from whoever was searching in it: before every
/// seat was taken, out of the game, everyone after it moved up one, none of
/// them told their seat yet; after, the computer's in it, as it fills the
/// seats left. Their fee is given back by whoever calls this ([`refund`]).
fn unseat_searcher(commands: &mut Commands, game: &mut Game, seat: usize, now: f64) {
    if game.found.is_none() {
        game.seats.remove(seat);
        game.members.remove(seat);
        game.gone.remove(seat);
        game.bot.remove(seat);
        game.outside.remove(seat);
        game.tiers.remove(seat);
        game.told = None;
    } else {
        game.outside[seat] = false;
        let tier = rank::pick_tier(game.standing, fastrand::f32());
        computer_in(commands, game, seat, now, tier);
    }
}

/// The fee taken in the database: seated, or turned away without the coins.
/// House Builder's fees alone: the four games played at tables take theirs
/// themselves (`tables::paid`), and until 2026-11-18, when every answer
/// said which game it was the fee of, whoever paid one of theirs would have
/// been seated here.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paid(
    mut charged: MessageReader<Charged>,
    everyone: Res<Everyone>,
    mut bodies: Bodies,
    accounts: Accounts,
    mut games: ResMut<Games>,
    mut tables: ResMut<Tables>,
    mut towns: ResMut<Towns>,
    time: Res<Time>,
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    for answer in charged.read() {
        if answer.game != Minigame::HouseBuilder {
            continue;
        }
        let Some(&body) = everyone.0.get(&Who(answer.id)) else {
            continue;
        };
        // The game they were to be seated in as they asked.
        let into = answer.into;
        commands.entity(body).try_remove::<Paying>();
        let Ok((mut body_of, spot, venue, member)) = bodies.get_mut(body) else {
            continue;
        };
        let Some(left) = answer.left else {
            if let Some(client) = body_of.client {
                tell(&mut tells, client, Tell::Refused(Refusal::Coins));
            }
            continue;
        };
        body_of.coins = left;
        if let Some(client) = body_of.client {
            tell(&mut tells, client, Tell::Balance(left));
        }
        let member = themselves(&mut commands, body, &accounts, member);
        seat(
            &mut games,
            &mut tables,
            &mut towns,
            &mut commands,
            &mut tells,
            body,
            (body_of, spot, venue),
            member,
            into,
            now,
        );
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

/// What players ask of House Builder.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hear(
    mut asks: MessageReader<FromClient<Ask>>,
    clients: Query<&Plays>,
    mut bodies: Bodies,
    paying: Query<(), With<Paying>>,
    accounts: Accounts,
    (mut games, mut tables): (ResMut<Games>, ResMut<Tables>),
    mut towns: ResMut<Towns>,
    (everyone, mut social): (Res<Everyone>, ResMut<Social>),
    bank: Res<Bank>,
    (config, watchers, sees): (Res<Config>, Query<(), With<PaintWatcher>>, Query<(), With<SeesSearch>>),
    time: Res<Time>,
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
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
            Ask::Play => {
                // Whoever asks goes in, and with them, if they lead a
                // group, everyone of it who is here, free to and has the
                // fee (`social`, since 2026-11-13); in a group someone else
                // leads, nobody does: only its leader starts a game.
                let Some(party) = social.party(body_of.who.0) else {
                    tell(&mut tells, client, Tell::Refused(Refusal::NotLeader));
                    continue;
                };
                // Free to: in the town, or at the results of a game that
                // is over, for another, of House Builder or of one of the
                // four played at tables (`tables`). And able to pay: with
                // the fee, and not paying one already.
                let (mut going, mut staying) = (Vec::new(), Vec::new());
                let mut cannot_pay = false;
                for id in party {
                    let entity = everyone.0.get(&Who(id)).copied();
                    let able = entity.and_then(|entity| {
                        let (body_of, ..) = bodies.get(entity).ok()?;
                        let free = body_of.client.is_some()
                            && body_of.searching.is_none()
                            && match body_of.room {
                                Room::Town(_) => true,
                                Room::Game(_) => games
                                    .of(body_of.room, entity)
                                    .is_some_and(|(game, _)| matches!(game.stage, Stage::Over { .. })),
                                Room::Table(..) => tables.done_with(body_of.room, entity),
                                Room::Home(_) | Room::Arena(_) => false,
                            };
                        Some((free, body_of.coins >= ENTRY && !paying.contains(entity)))
                    });
                    match (entity, able) {
                        (Some(entity), Some((true, true))) => going.push(entity),
                        (Some(entity), Some((true, false))) if entity == body => cannot_pay = true,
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
                // One game for all of them: the one filling now, if it has
                // the room, or a new one.
                let into = games.filling(&mut commands, going.len()).id;
                for &body in &going {
                    let Ok((mut body_of, spot, venue, member)) = bodies.get_mut(body) else {
                        continue;
                    };
                    // Kept in the database: taken there, in one transaction
                    // with the line saying why, and seated once it has been
                    // ([`paid`]).
                    if bank.kept() {
                        bank.charge(
                            body_of.who.0,
                            ENTRY,
                            "House Builder entry",
                            Minigame::HouseBuilder,
                            Some(into),
                        );
                        commands.entity(body).insert(Paying {
                            game: Minigame::HouseBuilder,
                            into: Some(into),
                        });
                        continue;
                    }
                    body_of.coins -= ENTRY;
                    if let Some(client) = body_of.client {
                        tell(&mut tells, client, Tell::Balance(body_of.coins));
                    }
                    let member = themselves(&mut commands, body, &accounts, member);
                    seat(
                        &mut games,
                        &mut tables,
                        &mut towns,
                        &mut commands,
                        &mut tells,
                        body,
                        (body_of, spot, venue),
                        member,
                        Some(into),
                        now,
                    );
                }
            }
            // A search given up (since 2026-11-30): out of the game, fee
            // back; they were in the town all along.
            Ask::Leave if body_of.searching.is_some_and(|(game, _)| game == Minigame::HouseBuilder) => {
                let id = body_of.searching.map(|(_, id)| id);
                if let Some(game) = id.and_then(|id| games.games.get_mut(&id))
                    && let Some(seat) = game.seat_of(body).map(usize::from)
                    && game.outside[seat]
                {
                    let account = game.members[seat].id;
                    let number = game.id;
                    unseat_searcher(&mut commands, game, seat, now);
                    refund(&bank, &everyone, &mut bodies, &mut tells, account, number);
                }
                let Ok((mut body_of, ..)) = bodies.get_mut(body) else {
                    continue;
                };
                body_of.searching = None;
                tell_search(&mut tells, &sees, &body_of, Search::Over);
            }
            Ask::Leave => {
                let Some((game, seat)) = games.of(room, body) else {
                    continue;
                };
                if !matches!(game.stage, Stage::Over { .. }) {
                    continue;
                }
                game.gone[usize::from(seat)] = true;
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
            Ask::Rate { plot, stars } => {
                if let Some((game, seat)) = games.of(room, body)
                    && game.stage == Stage::Visit(*plot)
                    && *plot != seat
                {
                    game.given.insert(seat, (*stars).clamp(1, MOST_STARS));
                }
            }
            Ask::Skip => {
                // Skipped while searching from the town: every seat left
                // is the computer's at once (since 2026-11-30).
                if let Some(game) = body_of.searching.and_then(|(of, id)| (of == Minigame::HouseBuilder).then_some(id)).and_then(|id| games.games.get_mut(&id))
                    && config.allow_skip
                    && game.stage == Stage::Queue
                {
                    game.hurried = true;
                    continue;
                }
                if let Some((game, _)) = games.of(room, body)
                    && config.allow_skip
                    && matches!(game.stage, Stage::Build | Stage::Visit(_))
                {
                    game.left = 0.0;
                }
            }
            Ask::Put { id, kind, at } => {
                let Some((game, seat)) = games.of(room, body) else {
                    continue;
                };
                if !game.building() || kind.len() > LONGEST_KIND || !sane(at) {
                    continue;
                }
                // A building, and no more with everything else on the plot
                // than the game's purse (since 2026-11-29): a device keeps
                // to it as it buys, and this is only so that none can do
                // otherwise.
                let Some(price) = house_builder::price(kind) else {
                    continue;
                };
                if game.spent(seat, Some(*id)).saturating_add(price) > game.budget() {
                    continue;
                }
                let built = Built {
                    plot: seat,
                    kind: kind.clone(),
                    at: *at,
                };
                if let Some(piece) = game.pieces.get_mut(&(seat, *id)) {
                    commands.entity(piece.entity).insert(built);
                    piece.kind.clone_from(kind);
                    piece.at = *at;
                } else if game.pieces.keys().filter(|(plot, _)| *plot == seat).count() < MOST_PIECES {
                    let entity = commands
                        .spawn((Replicated, InRoom(game.room()), built))
                        .id();
                    game.pieces.insert(
                        (seat, *id),
                        Piece {
                            entity,
                            kind: kind.clone(),
                            at: *at,
                        },
                    );
                } else {
                    continue;
                }
                // Painted, it is told where it now stands with its paint.
                if game.coats.contains_key(&(seat, *id)) {
                    tell_coats(game, seat, *id, &bodies, &watchers, &mut tells);
                }
            }
            Ask::Take { id } => {
                if let Some((game, seat)) = games.of(room, body)
                    && game.building()
                    && let Some(piece) = game.pieces.remove(&(seat, *id))
                {
                    commands.entity(piece.entity).despawn();
                    game.coats.remove(&(seat, *id));
                }
            }
            // What is painted (since 2026-11-29): a device that asks is told
            // from here on, and at once of everything in the game it is in;
            // what a builder paints of a piece of theirs is kept, and told.
            Ask::HouseBuilder(house_builder::Ask::Watch) => {
                commands.entity(client).insert(PaintWatcher);
                if let Some((game, _)) = games.of(room, body) {
                    for &(plot, id) in game.coats.keys() {
                        if let Some(painted) = painted(game, plot, id) {
                            tell(&mut tells, client, painted);
                        }
                    }
                }
            }
            Ask::HouseBuilder(house_builder::Ask::Paint { id, coats }) => {
                let Some((game, seat)) = games.of(room, body) else {
                    continue;
                };
                let key = (seat, *id);
                if !game.building() || !game.pieces.contains_key(&key) || !house_builder::sound(coats) {
                    continue;
                }
                if game.coats.get(&key).map_or(coats.is_empty(), |had| had == coats) {
                    continue;
                }
                if coats.is_empty() {
                    game.coats.remove(&key);
                } else {
                    game.coats.insert(key, coats.clone());
                }
                tell_coats(game, seat, *id, &bodies, &watchers, &mut tells);
            }
            Ask::Hello { .. }
            | Ask::Travel(_)
            | Ask::Profile { .. }
            | Ask::Respawn
            | Ask::Punch { .. }
            | Ask::Arena
            | Ask::HitAnchor { .. }
            | Ask::Rung { .. }
            | Ask::Buy(_)
            | Ask::Use(_)
            | Ask::Social(_)
            | Ask::Chat(_)
            | Ask::Builder { .. }
            | Ask::Metres(_)
            | Ask::RunOver { .. }
            // The four games played at tables' (`tables`).
            | Ask::Join(_)
            | Ask::BlendIn(_)
            | Ask::KnockOff(_)
            | Ask::BridgeRace(_)
            | Ask::LastStand(_)
            | Ask::Channel
            | Ask::Drive(_)
            // What is asked of a bag (`bag`).
            | Ask::Bag(_)
            // Who rests on what, and which car each driver is in, in the
            // town (`players`).
            | Ask::Resting
            | Ask::Rest(_)
            | Ask::Cars
            | Ask::Car(_)
            // What is said at a press (`chat`), and about houses (`house`).
            | Ask::Quick(_)
            | Ask::House(_)
            | Ask::Searching
            | Ask::Rank(_)
            // Who rides in whose car in the town (`players`).
            | Ask::Passengers
            | Ask::Ride(_) => {}
        }
    }
}

/// Whether `at` is somewhere a piece could be.
fn sane(at: &At) -> bool {
    match *at {
        At::Ground { x, y, z, yaw } => {
            [x, y, z, yaw].iter().all(|n| n.is_finite())
                && x.abs() < FURTHEST
                && z.abs() < FURTHEST
                && y.abs() < 100.0
        }
        At::Wall { along, up, .. } => {
            along.is_finite() && up.is_finite() && along.abs() < 100.0 && up.abs() < 100.0
        }
    }
}

/// What is painted of the piece on `plot` under `id` in `game`, as it is
/// told: the piece by its kind and where it stands, and every part of it
/// that is painted, none if none is. Nothing, for a piece there is not.
fn painted(game: &Game, plot: u8, id: u32) -> Option<Tell> {
    let piece = game.pieces.get(&(plot, id))?;
    Some(Tell::HouseBuilder(house_builder::Tell::Painted {
        plot,
        kind: piece.kind.clone(),
        at: piece.at,
        coats: game.coats.get(&(plot, id)).cloned().unwrap_or_default(),
    }))
}

/// Tells every device in `game` that asked ([`PaintWatcher`]), and is in
/// its room still, what is painted of the piece on `plot` under `id`.
fn tell_coats(
    game: &Game,
    plot: u8,
    id: u32,
    bodies: &Bodies,
    watchers: &Query<(), With<PaintWatcher>>,
    tells: &mut MessageWriter<ToClients<Tell>>,
) {
    let Some(told) = painted(game, plot, id) else {
        return;
    };
    let room = game.room();
    for &body in &game.seats {
        let Ok((body_of, ..)) = bodies.get(body) else {
            continue;
        };
        if let Some(client) = body_of.client.filter(|&client| watchers.contains(client))
            && body_of.room == room
        {
            tell(tells, client, told.clone());
        }
    }
}

/// The computer's players build, as building begins: each a house of the
/// game's theme that it can pay for out of the purse, one nobody else in the
/// game is building while any is left (`roundtown_net::builder::pick`), all
/// of it down at once, painted as it was laid out; and every device that
/// asked is told what of it is painted. Nobody sees it before the visits,
/// each builder being on an island of their own.
fn build_for_bots(
    commands: &mut Commands,
    game: &mut Game,
    bodies: &Bodies,
    watchers: &Query<(), With<PaintWatcher>>,
    tells: &mut MessageWriter<ToClients<Tell>>,
) {
    let (theme, purse) = (game.theme_of_houses(), game.budget());
    let mut taken: Vec<usize> = Vec::new();
    let mut painted: Vec<(u8, u32)> = Vec::new();
    for seat in 0..game.seats.len() {
        if !game.bot[seat] {
            continue;
        }
        // At its level (since 2026-11-30): the better the level, the
        // better the house of the game's theme, and the more of it
        // furnished.
        let competence = game.tiers.get(seat).copied().flatten().map_or(Tier::BEFORE, Tier::competence);
        let Some(picked) = house_builder::pick_at(theme, purse, fastrand::u64(..), &taken, competence) else {
            continue;
        };
        taken.push(picked);
        let design = &house_builder::designs()[picked];
        let plot = seat as u8;
        for (place, &(kind, at)) in design.kept(house_builder::furnishes(competence)) {
            let id = place as u32 + 1;
            let built = Built {
                plot,
                kind: kind.to_string(),
                at,
            };
            let entity = commands.spawn((Replicated, InRoom(game.room()), built)).id();
            game.pieces.insert(
                (plot, id),
                Piece {
                    entity,
                    kind: kind.to_string(),
                    at,
                },
            );
            let coats = design.coats_of(place);
            if !coats.is_empty() {
                game.coats.insert((plot, id), coats);
                painted.push((plot, id));
            }
        }
    }
    for (plot, id) in painted {
        tell_coats(game, plot, id, bodies, watchers, tells);
    }
}

/// Moves every game on: fills its room, sends everyone to their plots, round
/// the houses, and to the winner's, pays out, and ends it once the results
/// have been up their while, or once nobody is left.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_games(
    time: Res<Time>,
    mut games: ResMut<Games>,
    mut bodies: Bodies,
    mut everyone: ResMut<Everyone>,
    mut towns: ResMut<Towns>,
    bank: Res<Bank>,
    (mut social, watchers, sees): (ResMut<Social>, Query<(), With<PaintWatcher>>, Query<(), With<SeesSearch>>),
    (ranks, mut played): (Res<Ranks>, MessageWriter<Played>),
    mut tells: MessageWriter<ToClients<Tell>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs_f64();
    let mut ended = Vec::new();
    for game in games.games.values_mut() {
        let room = game.room();
        // Whether anyone is still playing: connected, in it (or searching
        // for it from the town), and not gone.
        let watched = (0..game.seats.len()).any(|seat| {
            !game.gone[seat]
                && !game.bot[seat]
                && bodies
                    .get(game.seats[seat])
                    .is_ok_and(|(body, ..)| body.client.is_some() && (body.room == room || game.outside[seat]))
        });
        game.unwatched = if watched { 0.0 } else { game.unwatched + dt };
        let everyone_gone = (0..game.seats.len()).all(|seat| game.gone[seat] || game.bot[seat]);
        let over = matches!(game.stage, Stage::Over { .. });
        if game.closing {
            end(&mut commands, &mut tells, game, &mut bodies, &mut everyone, &mut towns, now);
            ended.push(game.id);
            continue;
        }
        if (over && (everyone_gone || game.left <= 0.0)) || game.unwatched > ABANDONED {
            // Given up while it was played (since 2026-11-30): its people
            // came last, for their ranks, as anyone who quits does.
            if matches!(game.stage, Stage::Build | Stage::Visit(_)) {
                played.write(given_up(game));
            }
            close(&mut commands, game);
            continue;
        }

        match game.stage {
            Stage::Queue => {
                game.since_join += dt;
                // Whoever is searching from the town and has gone, device
                // and all, has given the seat up, fee back.
                let mut seat = 0;
                while seat < game.seats.len() {
                    let here = !game.outside[seat]
                        || bodies.get(game.seats[seat]).is_ok_and(|(body_of, ..)| body_of.client.is_some());
                    if here {
                        seat += 1;
                        continue;
                    }
                    let account = game.members[seat].id;
                    if let Ok((mut body_of, ..)) = bodies.get_mut(game.seats[seat]) {
                        body_of.searching = None;
                    }
                    let before = game.seats.len();
                    unseat_searcher(&mut commands, game, seat, now);
                    refund(&bank, &everyone, &mut bodies, &mut tells, account, game.id);
                    if game.seats.len() == before {
                        seat += 1;
                    }
                }
                let people = game.seats.len() - game.bots();
                match game.found {
                    // Nobody has joined for a while, or every seat is a
                    // person's: the computer takes every seat left in the
                    // one moment (since 2026-11-30: Hajun, "skipping the
                    // bot joining stage altogether ... cuz everyone joins
                    // same time"; one at a time, 5/7 s apart, until then),
                    // and the people, still in the town, are told it is
                    // found.
                    None => {
                        let due = game.since_join >= PEOPLE_WAIT || game.hurried || game.seats.len() >= GAME_SEATS;
                        if people > 0 && due {
                            // At the people's level, about (since
                            // 2026-11-30).
                            let accounts: Vec<u64> = (0..game.seats.len()).filter(|&seat| !game.bot[seat]).map(|seat| game.members[seat].id).collect();
                            game.standing = ranks.average(Minigame::HouseBuilder, &accounts, unix_now());
                            info!(
                                "House Builder game {}: {people} people at about {:.0}, and the computer takes the seats left",
                                game.id, game.standing
                            );
                            while game.seats.len() < GAME_SEATS {
                                let tier = rank::pick_tier(game.standing, fastrand::f32());
                                seat_bot(&mut commands, game, now, tier);
                            }
                            game.found = Some(0.0);
                            let found = Search::Found {
                                game: Minigame::HouseBuilder,
                                seats: GAME_SEATS as u8,
                            };
                            tell_searchers(&mut tells, &sees, &bodies, game, found);
                        } else if people > 0 && game.told != Some(people as u8) {
                            game.told = Some(people as u8);
                            let looking = Search::Looking {
                                game: Minigame::HouseBuilder,
                                people: people as u8,
                                seats: GAME_SEATS as u8,
                            };
                            tell_searchers(&mut tells, &sees, &bodies, game, looking);
                        }
                    }
                    // "Game Found!" up its moment: the people go into the
                    // lobby together, and the game is full.
                    Some(since) => {
                        let since = since + dt;
                        game.found = Some(since);
                        if since >= FOUND_SECS {
                            bring_in(&mut commands, &mut tells, &mut bodies, &mut towns, &ranks, game, now);
                            game.stage = Stage::Full;
                            game.left = FULL_HOLD;
                            info!("House Builder game {}: everyone goes in", game.id);
                        }
                    }
                }
            }
            Stage::Full => {
                game.left -= dt;
                if game.left <= 0.0 {
                    for (seat, &body) in game.seats.iter().enumerate() {
                        let plot = Venue::Plot(seat as u8);
                        send(&mut commands, &mut tells, &mut bodies, body, room, plot, seat as u8, now);
                    }
                    game.stage = Stage::Build;
                    game.left = BUILD_SECS;
                    build_for_bots(&mut commands, game, &bodies, &watchers, &mut tells);
                    info!(
                        "House Builder game {}: building, with {} coins each",
                        game.id,
                        game.budget()
                    );
                }
            }
            Stage::Build => {
                game.left -= dt;
                if game.left <= 0.0 {
                    game.since_build = 0.0;
                    visit(&mut commands, &mut tells, &mut bodies, game, 0, now);
                }
            }
            Stage::Visit(plot) => {
                game.left -= dt;
                game.since_build += dt;
                if game.left <= 0.0 {
                    tally(game, plot);
                    let next = plot + 1;
                    if usize::from(next) < game.seats.len() {
                        visit(&mut commands, &mut tells, &mut bodies, game, next, now);
                    } else {
                        let order = standings(&game.stars, game.theme);
                        let winner = order[0];
                        for (seat, &body) in game.seats.iter().enumerate() {
                            let plot = Venue::Plot(winner);
                            send(&mut commands, &mut tells, &mut bodies, body, room, plot, seat as u8, now);
                        }
                        game.stage = Stage::Over {
                            winner,
                            stars: game.stars,
                        };
                        game.left = RESULTS_SECS;
                        pay_out(game, &order, &bank, &mut bodies, &mut tells);
                        played.write(standings_played(game, &order));
                        // And toward their level (`social`, since
                        // 2026-11-13): for having played it to its end,
                        // and more for the first three places.
                        for (place, &plot) in order.iter().enumerate() {
                            let seat = usize::from(plot);
                            let person = game.bot.get(seat) == Some(&false) && !game.gone[seat];
                            if let (true, Some(member)) = (person, game.members.get(seat)) {
                                let placed = XP_PLACED.get(place).copied().unwrap_or(0);
                                social.award(member.id, XP_PLAYED + placed);
                            }
                        }
                        info!(
                            "House Builder game {}: plots {order:?} in that order, with {:?} stars",
                            game.id, game.stars
                        );
                    }
                }
            }
            Stage::Over { .. } => game.left -= dt,
        }

        // Only what has changed goes out again.
        let round = game.round();
        if game.sent.as_ref() != Some(&round) {
            commands.entity(game.shown).insert(round.clone());
            game.sent = Some(round);
        }
        if game.sent_seats != game.members.len() {
            commands
                .entity(game.shown)
                .insert(Seats(game.members.clone()));
            game.sent_seats = game.members.len();
        }
    }
    for id in ended {
        games.games.remove(&id);
        if games.filling == Some(id) {
            games.filling = None;
        }
    }
}

/// Sends `body`, if it is still in the game's `room`, to `venue` where `seat`
/// arrives there.
#[allow(clippy::too_many_arguments)]
fn send(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    body: Entity,
    room: Room,
    venue: Venue,
    seat: u8,
    now: f64,
) {
    let Ok((body_of, spot, at, _)) = bodies.get_mut(body) else {
        return;
    };
    if body_of.room != room {
        return;
    }
    move_to(commands, tells, body, (body_of, spot, at), room, venue, seat, now);
}

/// Everyone to the house on `plot`, to rate it.
fn visit(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    plot: u8,
    now: f64,
) {
    let room = game.room();
    for (seat, &body) in game.seats.iter().enumerate() {
        send(commands, tells, bodies, body, room, Venue::Plot(plot), seat as u8, now);
    }
    game.given.clear();
    game.stage = Stage::Visit(plot);
    game.left = VISIT_SECS;
}

/// Adds up the stars the house on `plot` was given: what each person gave
/// it, if anything, and the computer's players', each by what it sees there
/// (`roundtown_net::builder::quality`: what stands on the plot and how much
/// of it is painted), thrown afresh for each of them
/// (`roundtown_net::builder::stars`; at random until 2026-11-29, when they
/// first built). Nobody rates their own house.
fn tally(game: &mut Game, plot: u8) {
    let quality = {
        let kinds: Vec<&str> = game
            .pieces
            .iter()
            .filter(|((on, _), _)| *on == plot)
            .map(|(_, piece)| piece.kind.as_str())
            .collect();
        let painted: usize = game
            .coats
            .iter()
            .filter(|((on, _), _)| *on == plot)
            .map(|(_, coats)| coats.len())
            .sum();
        house_builder::quality(&kinds, painted)
    };
    let mut sum = 0;
    for seat in 0..game.seats.len() {
        let seat = seat as u8;
        if seat == plot {
            continue;
        }
        sum += u32::from(if game.bot[usize::from(seat)] {
            house_builder::stars(quality, fastrand::f32())
        } else {
            game.given.get(&seat).copied().unwrap_or(0)
        });
    }
    game.stars[usize::from(plot)] += sum;
}

/// Pays every person in `game` what their place, in `order`, is worth
/// ([`PRIZES`]): into their account in the database, whose answer tells
/// their device (`fees::credited`), or without one, onto their body, if it is
/// still here. Wherever they are now: someone who dropped out still came
/// where they came. The computer's players have nowhere to be paid into.
fn pay_out(
    game: &Game,
    order: &[u8; GAME_SEATS],
    bank: &Bank,
    bodies: &mut Bodies,
    tells: &mut MessageWriter<ToClients<Tell>>,
) {
    for (&plot, &prize) in order.iter().zip(&PRIZES) {
        let seat = usize::from(plot);
        let (Some(member), Some(false)) = (game.members.get(seat), game.bot.get(seat).copied()) else {
            continue;
        };
        if prize == 0 {
            continue;
        }
        if bank.kept() {
            bank.credit(member.id, prize, "House Builder prize", Some(game.id));
            continue;
        }
        let Ok((mut body_of, ..)) = bodies.get_mut(game.seats[seat]) else {
            continue;
        };
        body_of.coins = body_of.coins.saturating_add(prize);
        if let Some(client) = body_of.client {
            tell(tells, client, Tell::Balance(body_of.coins));
        }
    }
}

/// How a game over came out, for its ranks (`rank`, since 2026-11-30): each
/// builder a side of their own, in the order the stars put them
/// (`standings`), those with as many stars tied, the prizes' tie broken by
/// lot as ever but not the ranks'.
fn standings_played(game: &Game, order: &[u8; GAME_SEATS]) -> Played {
    let mut sides = Vec::new();
    for (at, &plot) in order.iter().enumerate() {
        let seat = usize::from(plot);
        if seat >= game.seats.len() {
            continue;
        }
        let place = order[..at].iter().filter(|&&ahead| game.stars[usize::from(ahead)] > game.stars[seat]).count() as u8;
        sides.push(PlayedSide {
            place,
            seats: vec![seat_of(game, seat)],
        });
    }
    Played {
        game: Minigame::HouseBuilder,
        sides,
        left: left(game),
    }
}

/// Whoever of `game`'s people had left it for good, for its ranks
/// (`rank::Played::left`, since 2026-12-03).
fn left(game: &Game) -> Vec<u64> {
    (0..game.seats.len()).filter(|&seat| game.gone[seat] && !game.bot[seat]).map(|seat| game.members[seat].id).collect()
}

/// A game given up while it was played, for its ranks: every person in it
/// last, the computer's ahead of them. Last is the game's last place
/// (since later on 2026-11-30): until then it was `1`, which the ranks read
/// as second of eight, SR up for a game given up.
fn given_up(game: &Game) -> Played {
    let last = u8::try_from(game.seats.len().saturating_sub(1)).unwrap_or(u8::MAX);
    let sides = (0..game.seats.len())
        .map(|seat| PlayedSide {
            place: if game.bot[seat] { 0 } else { last },
            seats: vec![seat_of(game, seat)],
        })
        .collect();
    Played {
        game: Minigame::HouseBuilder,
        sides,
        left: left(game),
    }
}

/// Who sat in `seat` of `game`, for its ranks.
fn seat_of(game: &Game, seat: usize) -> Sat {
    if game.bot[seat] {
        Sat::Computer(game.tiers.get(seat).copied().flatten().unwrap_or(Tier::Gold))
    } else {
        Sat::Person(game.members[seat].id)
    }
}

/// The computer, in the next seat of `game`, standing in the lobby: a boy
/// or a girl by the toss of a coin, in any of that side's colours, under
/// one of that side's names that nobody there has (`roundtown_net::ai_look`,
/// `ai_names`, as the game's own AIs are; since 2026-11-02, Hajun: "make
/// the ai's also be random girl/guy 50/50", "use variations of the colors",
/// "use the more manly ai names for the boy ais and girly cute ai names for
/// the girl ais"; red, yellow or purple by seat, under any of 20 names,
/// until then, which apps draw as the boy still).
fn seat_bot(commands: &mut Commands, game: &mut Game, now: f64, tier: Tier) {
    computer_in(commands, game, game.seats.len(), now, tier);
}

/// The computer in `seat` of `game`, as [`seat_bot`] seats it: past the
/// seats taken, or in place of whoever gave theirs up after every seat was
/// taken ([`unseat_searcher`]).
fn computer_in(commands: &mut Commands, game: &mut Game, seat: usize, now: f64, tier: Tier) {
    let boy = fastrand::bool();
    let names: Vec<&str> = roundtown_net::ai_names(boy)
        .iter()
        .copied()
        .filter(|name| game.members.iter().all(|member| !member.name.starts_with(name)))
        .collect();
    let member = Member {
        // Clear of people's ids, which count up from 1.
        id: u64::MAX - u64::from(game.id) * GAME_SEATS as u64 - seat as u64,
        // Called by its level first (since 2026-11-30; Hajun: "make the
        // name of the AI bots have their rank first in their name so its
        // like "Gold Ddong" or "Diamond Ddalgi"").
        name: rank::computer_name(tier, fastrand::choice(names).unwrap_or("Bot")),
        look: roundtown_net::ai_look(boy, fastrand::usize(..)).into(),
        ai: true,
    };
    let (at, turn) = arrival(Venue::Lobby, seat);
    let body = commands
        .spawn((
            Replicated,
            member.clone(),
            Spot::of(at, turn),
            Venue::Lobby,
            InRoom(game.room()),
            Body::bot(game.room(), seat as u8, now),
        ))
        .id();
    if seat < game.seats.len() {
        game.seats[seat] = body;
        game.members[seat] = member;
        game.gone[seat] = false;
        game.bot[seat] = true;
        game.outside[seat] = false;
        game.tiers[seat] = Some(tier);
        return;
    }
    game.seats.push(body);
    game.members.push(member);
    game.gone.push(false);
    game.bot.push(true);
    game.outside.push(false);
    game.tiers.push(Some(tier));
}

/// The first tick of a game's end: its pieces, its computer players and its
/// board go, while everyone in it is still in its room to be told so; told
/// the tick after, as [`end`] moves them out, they would never be (the
/// arena's `close` says why), and every game left its bots standing on its
/// plots in every device that played it, unseen in the town.
fn close(commands: &mut Commands, game: &mut Game) {
    for (seat, &body) in game.seats.iter().enumerate() {
        if game.bot[seat] {
            commands.entity(body).try_despawn();
        }
    }
    for (_, piece) in game.pieces.drain() {
        commands.entity(piece.entity).try_despawn();
    }
    game.coats.clear();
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
        if game.bot[seat] {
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
    for (_, piece) in game.pieces.drain() {
        commands.entity(piece.entity).try_despawn();
    }
    game.coats.clear();
    info!("House Builder game {} closed", game.id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_has_to_be_somewhere() {
        assert!(sane(&At::Ground {
            x: 3.0,
            y: 0.0,
            z: -4.0,
            yaw: 1.0
        }));
        assert!(!sane(&At::Ground {
            x: f32::NAN,
            y: 0.0,
            z: 0.0,
            yaw: 0.0
        }));
        assert!(!sane(&At::Ground {
            x: 1e9,
            y: 0.0,
            z: 0.0,
            yaw: 0.0
        }));
        assert!(sane(&At::Wall {
            wall: 2,
            along: 1.5,
            up: 5.0,
            face: 1
        }));
    }
}
