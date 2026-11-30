//! Ranks on the server (since 2026-11-30; the rules are
//! `roundtown_net::rank`, Hajun's `assets/ranks/ranksystem.txt`): everyone's
//! rating in every game, held here and written after the fact to tables of
//! their own, as the houses' are (`house`); every game rated as it is paid
//! for ([`Played`], which each game writes); each device that asked told
//! where its player stands ([`rank::Tell::Mine`]), what each game did to it
//! ([`rank::Tell::Changed`]) and a game's board ([`rank::Tell::Board`]); the
//! computer's level at a table thrown about its people's ([`Ranks::average`]);
//! and a season closed as the next begins ([`close`]): its titles and gems
//! given, every rating rolled into the next.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use postgres::Client;
use roundtown_net::rank::{self, Board, Change, Player, Rating, Row, Side, Standing, Standings, Tier, Title};
use roundtown_net::{Ask, Minigame, Tell};

use crate::bag::Holds;
use crate::players::{Body, Everyone, Plays, Who, tell};
use crate::social::Social;

/// How often everyone watching is looked at again for what has changed of
/// where they stand (a group come or gone, a season over), in seconds.
const LOOK_EVERY: f32 = 1.0;

/// The tables, made if they are not there yet, after `accounts`' own: every
/// rating, by player and game; what each season gave each player in each
/// game; and the seasons that have been closed, given once.
pub(crate) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS ranks (
    player BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    game SMALLINT NOT NULL,
    season INTEGER NOT NULL,
    mmr REAL NOT NULL,
    sigma REAL NOT NULL,
    sr SMALLINT,
    placements SMALLINT NOT NULL,
    games INTEGER NOT NULL,
    best SMALLINT,
    guard SMALLINT NOT NULL,
    played BIGINT NOT NULL,
    placed_ever BOOLEAN NOT NULL,
    PRIMARY KEY (player, game)
);
CREATE TABLE IF NOT EXISTS rank_seasons (
    player BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    game SMALLINT NOT NULL,
    season INTEGER NOT NULL,
    sr SMALLINT NOT NULL,
    best SMALLINT NOT NULL,
    top SMALLINT,
    gems INTEGER NOT NULL,
    PRIMARY KEY (player, game, season)
);
CREATE TABLE IF NOT EXISTS rank_closed (
    season INTEGER PRIMARY KEY,
    at TIMESTAMPTZ NOT NULL DEFAULT now()
);
";

/// Seconds since 1970.
pub(crate) fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

/// Who sat where in a game now over, and how each side came, for its
/// ratings (written by each game as it pays its places, and by one given up
/// while it was played, its people placed last).
#[derive(Message, Clone, PartialEq, Debug)]
pub(crate) struct Played {
    pub game: Minigame,
    pub sides: Vec<PlayedSide>,
}

/// A side of a game: a team or one alone, where it came (from 0, sides that
/// tied sharing a place), and who was in it.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct PlayedSide {
    pub place: u8,
    pub seats: Vec<Sat>,
}

/// Who sat in a seat: a person, by their account; or the computer, at its
/// level.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Sat {
    Person(u64),
    Computer(Tier),
}

/// Everyone's rating in every game, and everything else of ranks.
#[derive(Resource, Debug)]
pub(crate) struct Ranks {
    ratings: HashMap<(u64, Minigame), Rating>,
    titles: HashMap<u64, Vec<Title>>,
    /// The season the ratings are of, rolled on as the next begins
    /// ([`close`]).
    season: u16,
    /// The devices that asked to be told ([`rank::Ask::Watch`]), and what
    /// each was last told of where its player stands.
    watchers: HashSet<Entity>,
    told: HashMap<Entity, Standings>,
}

impl Default for Ranks {
    fn default() -> Self {
        Self {
            ratings: HashMap::new(),
            titles: HashMap::new(),
            season: rank::season_at(unix_now()).number,
            watchers: HashSet::new(),
            told: HashMap::new(),
        }
    }
}

impl Ranks {
    /// `who`'s rating in `game`, someone new's if they have none.
    pub(crate) fn rating(&self, who: u64, game: Minigame) -> Rating {
        self.ratings.get(&(who, game)).copied().unwrap_or_else(|| Rating::new(self.season))
    }

    /// The average of `people`'s standing in `game` ([`Rating::standing`]),
    /// each by their SR, or their MMR while their SR still climbs to it:
    /// what the computer's players at their table are seated at levels
    /// thrown about (`rank::pick_tier`; Hajun: "the AI's chosen during each
    /// game are the difficulty of the avg SR of all the players in that
    /// game"); where everyone's MMR begins, with nobody.
    pub(crate) fn average(&self, game: Minigame, people: &[u64], now: u64) -> f32 {
        if people.is_empty() {
            return rank::START;
        }
        people.iter().map(|&who| self.rating(who, game).standing(now)).sum::<f32>() / people.len() as f32
    }

    /// The average of `people`'s SR in `game`, as each is shown: their
    /// group's line on the selector ("Group: 1020 SR").
    fn shown_average(&self, game: Minigame, people: &[u64], now: u64) -> f32 {
        if people.is_empty() {
            return f32::from(rank::START_SR);
        }
        let sr = |who: u64| f32::from(self.rating(who, game).shown(now).unwrap_or(rank::START_SR));
        people.iter().map(|&who| sr(who)).sum::<f32>() / people.len() as f32
    }

    /// Everyone in the Top 100 of `game` this season, in order
    /// ([`rank::top_worthy`]): by SR, then games, then who came first.
    fn top(&self, game: Minigame, now: u64, social: &Social) -> Vec<u64> {
        let mut worthy: Vec<(u64, u16, u32)> = self
            .ratings
            .iter()
            .filter(|((who, of), rating)| *of == game && rating.season == self.season && social.person(*who).is_some())
            .filter_map(|((who, _), rating)| {
                let sr = rating.shown(now)?;
                rank::top_worthy(sr, rating.games).then_some((*who, sr, rating.games))
            })
            .collect();
        worthy.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(&b.0)));
        worthy.into_iter().take(rank::TOP).map(|(who, ..)| who).collect()
    }

    /// Where `who` stands in every game, and their group's average in each
    /// if they are in one ("Group: 1020 SR", Hajun's).
    fn standings(&self, who: u64, social: &Social, now: u64) -> Standings {
        let mut group = social.mates(who);
        if !group.is_empty() {
            group.push(who);
        }
        let games = rank::GAMES
            .iter()
            .map(|&game| {
                let rating = self.rating(who, game);
                let top = self.top(game, now, social).iter().position(|&in_it| in_it == who).map(|at| at as u16 + 1);
                Standing {
                    game,
                    sr: rating.shown(now).filter(|_| rating.season == self.season),
                    placing: if rating.season == self.season { rating.placing } else { 0 },
                    games: if rating.season == self.season { rating.games } else { 0 },
                    top,
                    group: (!group.is_empty()).then(|| self.shown_average(game, &group, now).round().clamp(0.0, f32::from(u16::MAX)) as u16),
                }
            })
            .collect();
        Standings {
            season: rank::season_at(now),
            games,
            titles: self.titles.get(&who).cloned().unwrap_or_default(),
        }
    }

    /// `game`'s board this season, asked by `asker`: everyone placed, the
    /// highest SR first, a hundred at the most, and the asker's own row
    /// under it if they are placed and not among them.
    fn board(&self, game: Minigame, asker: u64, social: &Social, now: u64) -> Board {
        let mut placed: Vec<(u64, u16, u32)> = self
            .ratings
            .iter()
            .filter(|((who, of), rating)| *of == game && rating.season == self.season && social.person(*who).is_some())
            .filter_map(|((who, _), rating)| Some((*who, rating.shown(now)?, rating.games)))
            .collect();
        placed.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(&b.0)));
        let row = |at: usize, (who, sr, games): (u64, u16, u32)| {
            let person = social.person(who)?;
            Some(Row {
                place: at as u16 + 1,
                who,
                name: person.name.clone(),
                tag: person.tag,
                sr,
                games,
                top: rank::top_worthy(sr, games),
            })
        };
        let rows = placed.iter().take(rank::TOP).enumerate().filter_map(|(at, &one)| row(at, one)).collect();
        let mine = placed
            .iter()
            .enumerate()
            .skip(rank::TOP)
            .find(|(_, one)| one.0 == asker)
            .and_then(|(at, &one)| row(at, one));
        Board {
            game,
            season: self.season,
            rows,
            mine,
        }
    }

    /// The middle of everyone's MMR in `game` who placed this season, for a
    /// new season to pull them toward ([`rank::RESET`]): where everyone
    /// begins, with too few to say.
    fn middle(&self, game: Minigame) -> f32 {
        let mut mmrs: Vec<f32> = self
            .ratings
            .iter()
            .filter(|((_, of), rating)| *of == game && rating.season == self.season && rating.sr.is_some())
            .map(|(_, rating)| rating.mmr)
            .collect();
        if mmrs.len() < 10 {
            return rank::START;
        }
        mmrs.sort_by(f32::total_cmp);
        mmrs[mmrs.len() / 2]
    }

    /// `who`'s rating in `game`, rolled into this season if it was of one
    /// before (as it is if the server was down as a season closed).
    fn current(&mut self, who: u64, game: Minigame) -> Rating {
        let season = self.season;
        let middle = self.middle(game);
        let rating = self.ratings.entry((who, game)).or_insert_with(|| Rating::new(season));
        if rating.season < season {
            rating.roll_into(season, middle);
        }
        *rating
    }
}

// ------------------------------------------------------------- what is kept

/// Everything kept of ranks, as it is read as the server starts.
#[derive(Default, Debug)]
struct Kept {
    ratings: Vec<(u64, Minigame, Rating)>,
    titles: Vec<(u64, Title)>,
    closed: Option<u16>,
}

/// Makes the tables and reads what they keep.
fn set_up(db: &mut Client) -> Result<Kept, postgres::Error> {
    db.batch_execute(SCHEMA)?;
    let ratings = db
        .query(
            "SELECT player, game, season, mmr, sigma, sr, placements, games, best, guard, played, placed_ever FROM ranks",
            &[],
        )?
        .iter()
        .filter_map(|row| {
            let game = rank::game_numbered(row.get(1))?;
            let small = |n: Option<i16>| n.map(|n| n.clamp(0, rank::SR_MOST as i16) as u16);
            Some((
                row.get::<_, i64>(0) as u64,
                game,
                Rating {
                    season: row.get::<_, i32>(2).clamp(1, i32::from(u16::MAX)) as u16,
                    mmr: row.get(3),
                    sigma: row.get(4),
                    sr: small(row.get(5)),
                    placing: row.get::<_, i16>(6).clamp(0, 5) as u8,
                    games: row.get::<_, i32>(7).max(0) as u32,
                    best: small(row.get(8)),
                    guard: row.get::<_, i16>(9).clamp(0, 255) as u8,
                    played: row.get::<_, i64>(10).max(0) as u64,
                    placed_ever: row.get(11),
                },
            ))
        })
        .collect();
    let titles = db
        .query("SELECT player, game, season, best, top FROM rank_seasons ORDER BY season", &[])?
        .iter()
        .filter_map(|row| {
            let game = rank::game_numbered(row.get(1))?;
            let best = row.get::<_, i16>(3).clamp(0, rank::SR_MOST as i16) as u16;
            let top = row.get::<_, Option<i16>>(4).map(|top| rank::top_bracket(top.max(1) as u16));
            Some((
                row.get::<_, i64>(0) as u64,
                Title {
                    season: row.get::<_, i32>(2).clamp(1, i32::from(u16::MAX)) as u16,
                    game,
                    tier: Tier::of(best),
                    top,
                },
            ))
        })
        .collect();
    let closed = db
        .query_one("SELECT max(season) FROM rank_closed", &[])?
        .get::<_, Option<i32>>(0)
        .map(|season| season.clamp(1, i32::from(u16::MAX)) as u16);
    Ok(Kept { ratings, titles, closed })
}

/// What a season's close gives one player in one game.
#[derive(Clone, PartialEq, Debug)]
struct Given {
    who: u64,
    game: Minigame,
    sr: u16,
    best: u16,
    top: Option<u16>,
    gems: u32,
}

/// Something to be written down, the game's loop having gone by it.
#[derive(Clone, PartialEq, Debug)]
enum Job {
    Rating { who: u64, game: Minigame, rating: Rating },
    /// A season closed: what it gave everyone, written and their gems
    /// added, all of it once ([`close`]).
    Close { season: u16, given: Vec<Given> },
}

/// Where what is to be kept goes: to the database's thread, or nowhere.
#[derive(Resource)]
struct Keeper(Option<Sender<Job>>);

impl Keeper {
    fn keep(&self, job: Job) {
        if let Some(jobs) = &self.0 {
            let _ = jobs.send(job);
        }
    }
}

/// Writes `job` down: a rating of an account deleted meanwhile left
/// unwritten; a season's close once, however many times it is asked.
fn write(db: &mut Client, job: &Job) -> Result<(), postgres::Error> {
    match job {
        Job::Rating { who, game, rating } => {
            let small = |n: Option<u16>| n.map(|n| n as i16);
            db.execute(
                "INSERT INTO ranks (player, game, season, mmr, sigma, sr, placements, games, best, guard, played, placed_ever) \
                 SELECT $1::bigint, $2::smallint, $3::integer, $4::real, $5::real, $6::smallint, $7::smallint, $8::integer, \
                 $9::smallint, $10::smallint, $11::bigint, $12::boolean \
                 WHERE EXISTS (SELECT 1 FROM players WHERE id = $1) \
                 ON CONFLICT (player, game) DO UPDATE SET season = $3, mmr = $4, sigma = $5, sr = $6, placements = $7, \
                 games = $8, best = $9, guard = $10, played = $11, placed_ever = $12",
                &[
                    &(*who as i64),
                    &rank::number(*game),
                    &i32::from(rating.season),
                    &rating.mmr,
                    &rating.sigma,
                    &small(rating.sr),
                    &i16::from(rating.placing),
                    &(rating.games.min(i32::MAX as u32) as i32),
                    &small(rating.best),
                    &i16::from(rating.guard),
                    &(rating.played.min(i64::MAX as u64) as i64),
                    &rating.placed_ever,
                ],
            )?;
        }
        Job::Close { season, given } => {
            let mut transaction = db.transaction()?;
            let first = transaction.execute(
                "INSERT INTO rank_closed (season) VALUES ($1) ON CONFLICT (season) DO NOTHING",
                &[&i32::from(*season)],
            )? == 1;
            if first {
                for one in given {
                    transaction.execute(
                        "INSERT INTO rank_seasons (player, game, season, sr, best, top, gems) \
                         SELECT $1::bigint, $2::smallint, $3::integer, $4::smallint, $5::smallint, $6::smallint, $7::integer \
                         WHERE EXISTS (SELECT 1 FROM players WHERE id = $1) ON CONFLICT DO NOTHING",
                        &[
                            &(one.who as i64),
                            &rank::number(one.game),
                            &i32::from(*season),
                            &(one.sr as i16),
                            &(one.best as i16),
                            &one.top.map(|top| top as i16),
                            &(one.gems as i32),
                        ],
                    )?;
                    transaction.execute("UPDATE players SET gems = gems + $2 WHERE id = $1", &[&(one.who as i64), &i64::from(one.gems)])?;
                }
            }
            transaction.commit()?;
        }
    }
    Ok(())
}

/// The database's thread for ranks: writes each job as it comes, connecting
/// again whenever the connection has gone.
fn work(url: &str, jobs: &Receiver<Job>) {
    let mut db: Option<Client> = None;
    for job in jobs {
        for _ in 0..3 {
            if db.is_none() {
                match crate::accounts::connect(url) {
                    Ok(client) => db = Some(client),
                    Err(error) => {
                        error!("ranks could not reach the database: {error}");
                        std::thread::sleep(Duration::from_millis(500));
                        continue;
                    }
                }
            }
            let Some(client) = db.as_mut() else {
                continue;
            };
            match write(client, &job) {
                Ok(()) => break,
                Err(error) => {
                    error!("ranks, the database: {error}");
                    if client.is_closed() {
                        db = None;
                    } else {
                        break;
                    }
                }
            }
        }
    }
}

pub(crate) fn plugin(app: &mut App, db: Option<String>) {
    let mut ranks = Ranks::default();
    let keeper = match db {
        Some(url) => {
            let kept = match crate::accounts::connect(&url).and_then(|mut db| set_up(&mut db)) {
                Ok(kept) => kept,
                Err(error) => panic!("could not set up the ranks' tables: {error}"),
            };
            info!("{} ratings and {} season titles kept", kept.ratings.len(), kept.titles.len());
            // The season the ratings are of: the one after the last closed,
            // or the one they were last played in.
            let played = kept.ratings.iter().map(|(.., rating)| rating.season).max();
            ranks.season = match (kept.closed, played) {
                (Some(closed), Some(played)) => (closed + 1).max(played),
                (Some(closed), None) => closed + 1,
                (None, Some(played)) => played,
                (None, None) => ranks.season,
            };
            for (who, game, rating) in kept.ratings {
                ranks.ratings.insert((who, game), rating);
            }
            for (who, title) in kept.titles {
                ranks.titles.entry(who).or_default().push(title);
            }
            let (jobs, to_worker) = channel();
            std::thread::Builder::new()
                .name("ranks".into())
                .spawn(move || work(&url, &to_worker))
                .expect("a thread for the ranks' database");
            Keeper(Some(jobs))
        }
        None => Keeper(None),
    };
    app.insert_resource(ranks)
        .insert_resource(keeper)
        .add_message::<Played>()
        .add_observer(forget)
        .add_systems(
            PreUpdate,
            hear.after(crate::players::PlayerSystems).run_if(in_state(ServerState::Running)),
        )
        .add_systems(PostUpdate, (rate_games, close, look_again).chain().run_if(in_state(ServerState::Running)));
}

/// A device has gone: it is told nothing more.
fn forget(remove: On<Remove, ConnectedClient>, mut ranks: ResMut<Ranks>) {
    ranks.watchers.remove(&remove.entity);
    ranks.told.remove(&remove.entity);
}

/// What devices ask of ranks.
fn hear(
    mut asks: MessageReader<FromClient<Ask>>,
    clients: Query<&Plays>,
    bodies: Query<&Body>,
    social: Res<Social>,
    mut ranks: ResMut<Ranks>,
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    let now = unix_now();
    for ask in asks.read() {
        let Ask::Rank(asked) = &ask.message else {
            continue;
        };
        let Some(client) = ask.client_id.entity() else {
            continue;
        };
        let Some(who) = clients.get(client).ok().and_then(|plays| bodies.get(plays.0).ok()).map(|body| body.who.0) else {
            continue;
        };
        match asked {
            rank::Ask::Watch => {
                ranks.watchers.insert(client);
                let mine = ranks.standings(who, &social, now);
                ranks.told.insert(client, mine.clone());
                tell(&mut tells, client, Tell::Rank(rank::Tell::Mine(mine)));
            }
            rank::Ask::Board(game) => {
                if ranks.watchers.contains(&client) && rank::GAMES.contains(game) {
                    let board = ranks.board(*game, who, &social, now);
                    tell(&mut tells, client, Tell::Rank(rank::Tell::Board(board)));
                }
            }
        }
    }
}

/// Every game over since this last ran, rated: each person's rating moved
/// ([`rank::rate`], [`rank::apply`]), kept, and their device told what it
/// did and where they stand now.
#[allow(clippy::too_many_arguments)]
fn rate_games(
    mut played: MessageReader<Played>,
    mut ranks: ResMut<Ranks>,
    keeper: Res<Keeper>,
    everyone: Res<Everyone>,
    bodies: Query<&Body>,
    social: Res<Social>,
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    let now = unix_now();
    for game in played.read() {
        let changes = rate(&mut ranks, game, now);
        let mut summary = Vec::new();
        for (who, change) in changes {
            let rating = ranks.rating(who, game.game);
            keeper.keep(Job::Rating { who, game: game.game, rating });
            summary.push(format!("{who} {:?}->{:?} ({:+}, placing {})", change.before, change.after, change.delta, change.placing));
            let Some(client) = everyone.0.get(&Who(who)).and_then(|&body| bodies.get(body).ok()).and_then(|body| body.client) else {
                continue;
            };
            if !ranks.watchers.contains(&client) {
                continue;
            }
            tell(&mut tells, client, Tell::Rank(rank::Tell::Changed(change)));
            let mine = ranks.standings(who, &social, now);
            ranks.told.insert(client, mine.clone());
            tell(&mut tells, client, Tell::Rank(rank::Tell::Mine(mine)));
        }
        if !summary.is_empty() {
            info!("{:?} rated: {}", game.game, summary.join(", "));
        }
    }
}

/// `played` rated in `ranks` at `now`: every person's rating moved, and what
/// it did to each, by account. Nothing for a game not rated, or one with
/// fewer than two sides.
pub(crate) fn rate(ranks: &mut Ranks, played: &Played, now: u64) -> Vec<(u64, Change)> {
    if !rank::GAMES.contains(&played.game) || played.sides.len() < 2 {
        return Vec::new();
    }
    let sides: Vec<Side> = played
        .sides
        .iter()
        .map(|side| Side {
            place: side.place,
            players: side
                .seats
                .iter()
                .map(|&sat| match sat {
                    Sat::Person(who) => Player::person(&ranks.current(who, played.game)),
                    Sat::Computer(tier) => Player::computer(tier),
                })
                .collect(),
        })
        .collect();
    let rated = rank::rate(&sides, rank::beta(played.game));
    let mut changes = Vec::new();
    for (at, side) in played.sides.iter().enumerate() {
        for (seat, &sat) in side.seats.iter().enumerate() {
            let Sat::Person(who) = sat else {
                continue;
            };
            let Some(rating) = ranks.ratings.get_mut(&(who, played.game)) else {
                continue;
            };
            let change = rank::apply(played.game, rating, rated.players[at][seat], side.place, played.sides.len(), rated.score[at], now);
            changes.push((who, change));
        }
    }
    changes
}

/// A season over: closed (since 2026-11-30, `rank::Season`). Everyone who
/// played a game of it (placed in it, until there were no placements, later
/// that day) is given its title and gems by the best tier they reached in
/// it, or a Top 100 place at its end ([`rank::gems_for`]), written down and
/// the gems added to their account, once; and every rating rolled into the
/// new season, MMR pulled toward its game's middle and SR back near the top
/// of Bronze ([`rank::START_SR`]).
#[allow(clippy::too_many_arguments)]
fn close(
    mut ranks: ResMut<Ranks>,
    keeper: Res<Keeper>,
    social: Res<Social>,
    everyone: Res<Everyone>,
    mut holds: Query<&mut Holds>,
    time: Res<Time>,
    mut since: Local<f32>,
) {
    *since += time.delta_secs();
    if *since < LOOK_EVERY {
        return;
    }
    *since = 0.0;
    let now = unix_now();
    let season = rank::season_at(now).number;
    if season <= ranks.season {
        return;
    }
    let closing = ranks.season;
    let given = close_season(&mut ranks, closing, season, &social, now);
    info!("ranks: season {closing} closed, {} titles given, season {season} begins", given.len());
    for one in &given {
        // Whoever is here has the gems at once; the database has them
        // either way.
        if let Some(mut held) = everyone.0.get(&Who(one.who)).and_then(|&body| holds.get_mut(body).ok()) {
            held.gift_gems(one.gems);
        }
    }
    for ((who, game), rating) in &ranks.ratings {
        keeper.keep(Job::Rating {
            who: *who,
            game: *game,
            rating: *rating,
        });
    }
    keeper.keep(Job::Close { season: closing, given });
}

/// Closes season `closing` of `ranks` and rolls every rating into `next`:
/// what it gave everyone placed in it.
fn close_season(ranks: &mut Ranks, closing: u16, next: u16, social: &Social, now: u64) -> Vec<Given> {
    let mut given = Vec::new();
    for game in rank::GAMES {
        let top = ranks.top(game, now, social);
        let middle = ranks.middle(game);
        let mut placed: Vec<(u64, Rating)> = ranks
            .ratings
            .iter()
            .filter(|((_, of), rating)| *of == game && rating.season == closing && rating.sr.is_some() && rating.games > 0)
            .map(|((who, _), rating)| (*who, *rating))
            .collect();
        placed.sort_by_key(|(who, _)| *who);
        for (who, rating) in placed {
            let sr = rating.shown(now).unwrap_or(rank::SR_LEAST);
            let best = rating.best.unwrap_or(sr).max(sr);
            let place = top.iter().position(|&in_it| in_it == who).map(|at| at as u16 + 1);
            let tier = Tier::of(best);
            let title = Title {
                season: closing,
                game,
                tier,
                top: place.map(rank::top_bracket),
            };
            ranks.titles.entry(who).or_default().push(title);
            given.push(Given {
                who,
                game,
                sr,
                best,
                top: place,
                gems: rank::gems_for(tier, place),
            });
        }
        for ((_, of), rating) in ranks.ratings.iter_mut() {
            if *of == game {
                rating.roll_into(next, middle);
            }
        }
    }
    ranks.season = next;
    given
}

/// Everyone watching, told again where they stand if anything of it has
/// changed since they were last told (a group come or gone, decay, a season
/// over), now and then.
fn look_again(
    mut ranks: ResMut<Ranks>,
    clients: Query<&Plays>,
    bodies: Query<&Body>,
    social: Res<Social>,
    time: Res<Time>,
    mut since: Local<f32>,
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    *since += time.delta_secs();
    if *since < LOOK_EVERY {
        return;
    }
    *since = 0.0;
    let now = unix_now();
    let watchers: Vec<Entity> = ranks.watchers.iter().copied().collect();
    for client in watchers {
        let Some(who) = clients.get(client).ok().and_then(|plays| bodies.get(plays.0).ok()).map(|body| body.who.0) else {
            continue;
        };
        let mine = ranks.standings(who, &social, now);
        if ranks.told.get(&client) != Some(&mine) {
            ranks.told.insert(client, mine.clone());
            tell(&mut tells, client, Tell::Rank(rank::Tell::Mine(mine)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::Snapshot;

    fn social(people: &[u64]) -> Social {
        let mut social = Social::new(Snapshot::default());
        for &id in people {
            social.enroll(id, &format!("Person {id}"), None, 0);
        }
        social
    }

    fn four(people: &[u64], places: [u8; 4], tier: Tier) -> Played {
        let mut seats: Vec<Sat> = people.iter().map(|&who| Sat::Person(who)).collect();
        while seats.len() < 4 {
            seats.push(Sat::Computer(tier));
        }
        Played {
            game: Minigame::KnockOff,
            sides: seats.into_iter().zip(places).map(|(sat, place)| PlayedSide { place, seats: vec![sat] }).collect(),
        }
    }

    #[test]
    fn a_game_rates_its_people_shown_from_the_first_and_climbing_from_bronze() {
        let mut ranks = Ranks::default();
        let now = 1_796_040_000;
        // Someone new is shown near the top of Bronze, before they play.
        assert_eq!(ranks.rating(7, Minigame::KnockOff).shown(now), Some(rank::START_SR));
        // Three firsts against the computer: Silver, Silver, Gold, each
        // game said as it changes their SR, none a placement.
        let mut shown = Vec::new();
        for game in 0..3 {
            let changes = rate(&mut ranks, &four(&[7], [0, 1, 2, 3], Tier::Gold), now + game);
            assert_eq!(changes.len(), 1);
            let change = changes[0].1;
            // (Its placing says it is climbing, where it said placements.)
            assert_eq!((change.placing, change.before.is_some()), (1, true));
            assert!(change.delta > 100, "{change:?}");
            shown.push(Tier::of(change.after.expect("shown")));
        }
        assert_eq!(shown, [Tier::Silver, Tier::Silver, Tier::Gold]);
        // Further on, SR moves as it did: first of four against the
        // computer, up.
        for game in 3..12 {
            rate(&mut ranks, &four(&[7], [0, 1, 2, 3], Tier::Gold), now + game);
        }
        let changes = rate(&mut ranks, &four(&[7], [0, 1, 2, 3], Tier::Gold), now + 20);
        assert!(changes[0].1.delta >= 1);
        // Not rated: Last Stand, and a game of one side.
        assert!(rate(&mut ranks, &Played { game: Minigame::LastStand, sides: four(&[7], [0, 1, 2, 3], Tier::Gold).sides }, now).is_empty());
    }

    #[test]
    fn the_computer_s_level_is_about_the_people_s_and_the_board_and_top_100_are_in_order() {
        let mut ranks = Ranks::default();
        let now = 1_796_040_000;
        let social = social(&[1, 2, 3]);
        // Nobody: about where everyone begins.
        assert_eq!(ranks.average(Minigame::KnockOff, &[], now), rank::START);
        for (who, sr, games) in [(1, 2100, 30), (2, 1600, 25), (3, 1800, 10)] {
            ranks.ratings.insert(
                (who, Minigame::KnockOff),
                Rating {
                    sr: Some(sr),
                    games,
                    played: now,
                    ..Rating::new(ranks.season)
                },
            );
        }
        assert_eq!(rank::pick_tier(ranks.average(Minigame::KnockOff, &[1], now), 0.5), Tier::Grandmaster);
        let board = ranks.board(Minigame::KnockOff, 2, &social, now);
        let order: Vec<(u64, bool)> = board.rows.iter().map(|row| (row.who, row.top)).collect();
        // Everyone placed is on the board; only 1 is in the Top 100 (3 has
        // too few games, 2 is under Master).
        assert_eq!(order, [(1, true), (3, false), (2, false)]);
        let mine = ranks.standings(1, &social, now);
        let knock_off = mine.games.iter().find(|standing| standing.game == Minigame::KnockOff).unwrap();
        assert_eq!((knock_off.sr, knock_off.top, knock_off.group), (Some(2100), Some(1), None));
    }

    #[test]
    fn a_season_s_close_gives_titles_and_gems_once_and_rolls_everyone_into_the_next() {
        let mut ranks = Ranks::default();
        ranks.season = 1;
        let social = social(&[1, 2]);
        let now = rank::season_ends(1) + 5;
        ranks.ratings.insert(
            (1, Minigame::BridgeWars),
            Rating {
                sr: Some(1300),
                best: Some(1520),
                games: 12,
                played: now - 100,
                mmr: 1400.0,
                ..Rating::new(1)
            },
        );
        // (One with no game of the season played: nothing for it.)
        ranks.ratings.insert((2, Minigame::BridgeWars), Rating::new(1));
        let given = close_season(&mut ranks, 1, 2, &social, now);
        assert_eq!(given.len(), 1, "the one who played");
        assert_eq!((given[0].who, given[0].gems, given[0].best), (1, rank::gems_for(Tier::Diamond, None), 1520));
        assert_eq!(ranks.titles[&1], [Title { season: 1, game: Minigame::BridgeWars, tier: Tier::Diamond, top: None }]);
        let rolled = ranks.rating(1, Minigame::BridgeWars);
        assert_eq!((rolled.season, rolled.sr, rolled.placing, rolled.placed_ever), (2, Some(rank::START_SR), 1, true));
        assert!(rolled.mmr < 1400.0 && rolled.mmr > rank::START);
        assert_eq!(ranks.season, 2);
    }
}
