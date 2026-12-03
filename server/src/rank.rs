//! Ranks on the server (since 2026-11-30; the rules are
//! `roundtown_net::rank`, Hajun's `assets/ranks/ranksystem.txt`): everyone's
//! rating in every game, held here and written after the fact to tables of
//! their own, as the houses' are (`house`); every game rated as it is paid
//! for ([`Played`], which each game writes); each device that asked told
//! where its player stands ([`rank::Tell::Mine`]), what each game did to it
//! ([`rank::Tell::Changed`]) and a game's board ([`rank::Tell::Board`]), and,
//! if it asked that too, where its player's side came in each game
//! ([`rank::Tell::Placed`], since 2026-12-03); the
//! computer's level at a table thrown about its people's ([`Ranks::average`]);
//! and a season closed as the next begins ([`close`]): its titles and gems
//! given, every rating rolled into the next.
//!
//! **People are called by their rank in a rated game, there alone** (since
//! 2026-12-03, Hajun: "make it so that your name, not just the bots name
//! are shown as "Rank + name" in both chat and as ur nametag in the game,
//! ofc not as the main nametag in the lobby cuz its minigame specific"):
//! each game writes it on its own list and on the body as its people go in
//! ([`Ranks::called`]), which is everything an app draws a name from, an
//! app from before too; and whatever way anyone comes out of it, their
//! body is who their account is again ([`call_by_rank`]).
//!
//! **The title each wears under their name in the town** (since
//! 2026-12-03, `rank::Worn`): said by their device ([`rank::Ask::Wear`]),
//! kept on their body while they are here and nowhere else, and told to
//! everyone in their channel whose app asked (`players::tell_channels`,
//! [`Ranks::wearing`]).

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use postgres::Client;
use roundtown_net::rank::{self, Board, Change, Player, Rating, Row, Side, Standing, Standings, Tier, Title, Wearing, Worn};
use roundtown_net::{Ask, Member, Minigame, Tell, Venue};

use crate::bag::Holds;
use crate::players::{Account, Body, Disguised, Everyone, Plays, Who, tell};
use crate::rooms::{Room, Towns};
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
    /// Whoever of its people had left it for good before it was over, by
    /// their accounts (since 2026-12-03): told where their side came as of
    /// a game they are no longer in ([`rank::Placed::left`]).
    pub left: Vec<u64>,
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
    /// The devices that asked to be told where their player's side came in
    /// each game rated ([`rank::Ask::Places`], since 2026-12-03): an app
    /// from before never asks, and is never told what it could not read.
    placers: HashSet<Entity>,
    /// The devices that said what their player wears ([`rank::Ask::Wear`],
    /// since 2026-12-03), which is to ask what everyone in their channel
    /// of the town does ([`rank::Tell::Wears`]): as the placers are.
    titled: HashSet<Entity>,
}

impl Default for Ranks {
    fn default() -> Self {
        Self {
            ratings: HashMap::new(),
            titles: HashMap::new(),
            season: rank::season_at(unix_now()).number,
            watchers: HashSet::new(),
            told: HashMap::new(),
            placers: HashSet::new(),
            titled: HashSet::new(),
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

    /// What `who` is shown of `game` this season: their SR, none before
    /// their first game of it, and how many games ([`Standing`]'s own).
    fn shown(&self, who: u64, game: Minigame, now: u64) -> (Option<u16>, u32) {
        let rating = self.rating(who, game);
        if rating.season == self.season {
            (rating.shown(now), rating.games)
        } else {
            (None, 0)
        }
    }

    /// The tier `who` is at in `game`, as their card of it says: Bronze
    /// before any game, where everyone begins.
    pub(crate) fn tier(&self, who: u64, game: Minigame, now: u64) -> Tier {
        Tier::of(self.shown(who, game, now).0.unwrap_or(rank::START_SR))
    }

    /// Who `own`, an account's own member, goes into a game of `game` as:
    /// called by their tier in it and their name, as the computer's players
    /// are ("Gold Hajun", [`rank::computer_name`]). The tier is theirs as
    /// they go in, and stays the game through (mine).
    pub(crate) fn called(&self, own: &Member, game: Minigame, now: u64) -> Member {
        Member {
            name: rank::computer_name(self.tier(own.id, game, now), &own.name),
            ..own.clone()
        }
    }

    /// What `who` is kept as wearing, having said `asked`: Newcomer, a
    /// season's title of theirs, or their rank in a rated game, whose tier
    /// is never theirs to say ([`Ranks::worn`] says it as it is told);
    /// Newcomer for anything else.
    fn may_wear(&self, who: u64, asked: Worn) -> Worn {
        match asked {
            Worn::Season(title) if self.titles.get(&who).is_some_and(|titles| titles.contains(&title)) => asked,
            Worn::Rank { game, .. } if rank::GAMES.contains(&game) => Worn::Rank { game, tier: Tier::Bronze },
            _ => Worn::Newcomer,
        }
    }

    /// What `who`, kept as wearing `kept`, wears now: their rank in a game
    /// at the tier they are at this moment, once they have played a game of
    /// it this season ([`rank::rank_title`]), and Newcomer until then.
    fn worn(&self, who: u64, kept: Worn, now: u64) -> Worn {
        match kept {
            Worn::Rank { game, .. } => {
                let (sr, games) = self.shown(who, game, now);
                rank::rank_title(game, sr, games).unwrap_or_default()
            }
            other => other,
        }
    }

    /// Who of `people`, each by their account and what they are kept as
    /// wearing (`Body::wears`), wears what, as a channel of the town is
    /// told ([`rank::Tell::Wears`]): everyone but those in Newcomer, which
    /// is whoever is not named.
    pub(crate) fn wearing(&self, people: impl Iterator<Item = (u64, Worn)>, now: u64) -> Vec<Wearing> {
        people
            .map(|(who, kept)| Wearing {
                who,
                title: self.worn(who, kept, now),
            })
            .filter(|wearing| wearing.title != Worn::Newcomer)
            .collect()
    }

    /// Whether `device` asked what everyone in its channel wears.
    pub(crate) fn sees_titles(&self, device: Entity) -> bool {
        self.titled.contains(&device)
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
        // (Before replicon sends, as whatever tells anything in
        // `PostUpdate` has to be: `players::tell`.)
        .add_systems(
            PostUpdate,
            (rate_games, close, look_again).chain().before(ServerSystems::Send).run_if(in_state(ServerState::Running)),
        )
        // Before anything of the tick is sent: whoever came out of a game
        // on it is seen in the town as who they are from the first.
        .add_systems(PostUpdate, call_by_rank.before(ServerSystems::Send).run_if(in_state(ServerState::Running)));
}

/// A device has gone: it is told nothing more.
fn forget(remove: On<Remove, ConnectedClient>, mut ranks: ResMut<Ranks>) {
    ranks.watchers.remove(&remove.entity);
    ranks.told.remove(&remove.entity);
    ranks.placers.remove(&remove.entity);
    ranks.titled.remove(&remove.entity);
}

/// Everyone's body called as it should be where it is: **by their rank and
/// their name in a rated game** ([`rank::game_at`]), and **who their account
/// is everywhere else**, the town above all (Hajun: "ofc not as the main
/// nametag in the lobby cuz its minigame specific"). Each game writes the
/// name on its people as they go in, with its own list ([`Ranks::called`]),
/// and that is left as it is, the tier they went in at; this puts the
/// account's own back whatever way they come out (a game over, Exit, a seat
/// given up, a device brought back to the town), and names by rank whoever
/// is in a game with a plain name, as after a name changed there
/// (`Ask::Profile`). Looked at only as someone's venue, account or member
/// changes. Never whoever a game has passing for someone else
/// ([`Disguised`]): that game says who they are.
fn call_by_rank(
    ranks: Res<Ranks>,
    bodies: Query<(Entity, &Venue, &Account, &Member), (Without<Disguised>, Or<(Changed<Venue>, Changed<Account>, Changed<Member>)>)>,
    mut commands: Commands,
) {
    for (body, venue, account, member) in &bodies {
        let own = &account.0;
        let wanted = match rank::game_at(*venue) {
            Some(_) if by_rank(&member.name, &own.name) && member.look == own.look => continue,
            Some(game) => ranks.called(own, game, unix_now()),
            None if member == own => continue,
            None => own.clone(),
        };
        commands.entity(body).insert(wanted);
    }
}

/// Whether `name` is `plain` called by a tier ("Gold Hajun" of "Hajun").
fn by_rank(name: &str, plain: &str) -> bool {
    name.strip_suffix(plain)
        .and_then(|tier| tier.strip_suffix(' '))
        .is_some_and(|word| Tier::ALL.iter().any(|&tier| rank::tier_word(tier) == word))
}

/// What devices ask of ranks.
fn hear(
    mut asks: MessageReader<FromClient<Ask>>,
    clients: Query<&Plays>,
    mut bodies: Query<&mut Body>,
    social: Res<Social>,
    mut ranks: ResMut<Ranks>,
    mut towns: ResMut<Towns>,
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
        let Some((body, who)) = clients.get(client).ok().and_then(|plays| Some((plays.0, bodies.get(plays.0).ok()?.who.0))) else {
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
            rank::Ask::Places => {
                ranks.placers.insert(client);
            }
            // What they wear under their name, if it is theirs to wear:
            // kept on their body, for as long as that is here; and their
            // channel of the town is told, they with it, who from here on
            // are told what everyone in it wears.
            rank::Ask::Wear(asked) => {
                ranks.titled.insert(client);
                let wears = ranks.may_wear(who, *asked);
                let Ok(mut body_of) = bodies.get_mut(body) else {
                    continue;
                };
                if body_of.wears != wears {
                    body_of.wears = wears;
                }
                if let Room::Town(channel) = body_of.room {
                    towns.stir(channel);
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
    mut towns: ResMut<Towns>,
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
            let body_of = everyone.0.get(&Who(who)).and_then(|&body| bodies.get(body).ok());
            // Their rank in this game is what they wear under their name,
            // and they are in the town (a game they left, rated as it
            // ends): their channel is told it afresh, a tier it may be, or
            // the title theirs with this, their first game.
            if let Some(body_of) = body_of
                && let Room::Town(channel) = body_of.room
                && matches!(body_of.wears, Worn::Rank { game: worn, .. } if worn == game.game)
            {
                towns.stir(channel);
            }
            let Some(client) = body_of.and_then(|body| body.client) else {
                continue;
            };
            if !ranks.watchers.contains(&client) {
                continue;
            }
            // Where their side came, first, to whoever's app asked for it
            // (since 2026-12-03): the game's own word, which a device that
            // left the game before its end has no other way to know.
            if ranks.placers.contains(&client)
                && let Some(place) = place_of(game, who)
            {
                let placed = rank::Placed {
                    game: game.game,
                    place,
                    left: game.left.contains(&who),
                };
                tell(&mut tells, client, Tell::Rank(rank::Tell::Placed(placed)));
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

/// Where `who`'s side came in `played`, from 0, if they sat in it.
pub(crate) fn place_of(played: &Played, who: u64) -> Option<u8> {
    played.sides.iter().find(|side| side.seats.contains(&Sat::Person(who))).map(|side| side.place)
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
    mut towns: ResMut<Towns>,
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
    // Nobody has played a game of the new season: whoever wore their rank
    // in a game wears Newcomer until they have, and every channel is told.
    for channel in 0..towns.channels() {
        towns.stir(channel);
    }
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
            left: Vec::new(),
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
        assert!(rate(&mut ranks, &Played { game: Minigame::LastStand, ..four(&[7], [0, 1, 2, 3], Tier::Gold) }, now).is_empty());
    }

    #[test]
    fn whoever_s_app_asked_is_told_where_their_side_came_just_before_what_the_game_did_to_their_rank() {
        use bevy::ecs::message::Messages;

        use crate::rooms::Room;

        // (Hajun, 2026-12-03, of Bridge Wars: "at the end of the game, it
        // should also popup like which place you did ... like "Your team
        // placed 3rd!"".) Two people on the team that came third of four,
        // and one on a team that shared first.
        let played = Played {
            game: Minigame::BridgeWars,
            sides: vec![
                PlayedSide { place: 2, seats: vec![Sat::Person(7), Sat::Person(8)] },
                PlayedSide { place: 0, seats: vec![Sat::Computer(Tier::Gold), Sat::Computer(Tier::Gold)] },
                PlayedSide { place: 0, seats: vec![Sat::Person(9), Sat::Computer(Tier::Gold)] },
                PlayedSide { place: 3, seats: vec![Sat::Computer(Tier::Gold), Sat::Computer(Tier::Gold)] },
            ],
            // 8 had left it before its end, and 7 played it out.
            left: vec![8],
        };
        assert_eq!([7, 8, 9, 10].map(|who| place_of(&played, who)), [Some(2), Some(2), Some(0), None]);
        // As the server rates it: 7's app and 8's asked for places, and
        // 9's is one from before, which asked only to be told of its rank.
        let mut world = World::new();
        world.insert_resource(Ranks::default());
        world.insert_resource(Keeper(None));
        world.insert_resource(social(&[7, 8, 9, 10]));
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Messages<Played>>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        let mut clients = Vec::new();
        for who in [7, 8, 9] {
            let client = world.spawn_empty().id();
            let body = world.spawn(Body::person(client, Who(who), Room::Town(0), 0, Some(0), 0, 0.0)).id();
            world.resource_mut::<Everyone>().0.insert(Who(who), body);
            world.resource_mut::<Ranks>().watchers.insert(client);
            clients.push(client);
        }
        world.resource_mut::<Ranks>().placers.extend([clients[0], clients[1]]);
        world.resource_mut::<Messages<Played>>().write(played);
        let rate_games = world.register_system(rate_games);
        world.run_system(rate_games).expect("the ranks' system");
        let told: Vec<ToClients<Tell>> = world.resource_mut::<Messages<ToClients<Tell>>>().drain().collect();
        let to = |client: Entity| -> Vec<String> {
            told.iter()
                .filter(|tell| matches!(tell.targets, SendTargets::Single(ClientId::Client(to)) if to == client))
                .map(|tell| match &tell.message {
                    Tell::Rank(rank::Tell::Placed(placed)) => {
                        assert_eq!(placed.game, Minigame::BridgeWars);
                        format!("placed {}{}", placed.place, if placed.left { ", having left" } else { "" })
                    }
                    Tell::Rank(rank::Tell::Changed(_)) => "changed".into(),
                    Tell::Rank(rank::Tell::Mine(_)) => "mine".into(),
                    _ => "other".into(),
                })
                .collect()
        };
        assert_eq!(to(clients[0]), ["placed 2", "changed", "mine"]);
        assert_eq!(to(clients[1]), ["placed 2, having left", "changed", "mine"]);
        assert_eq!(to(clients[2]), ["changed", "mine"], "an app from before is told nothing it cannot read");
        assert_eq!(told.len(), 8);
        // Nobody of them wears their rank in it under their name: no
        // channel of the town has anything new to be told.
        assert!(!world.resource::<Towns>().is_stirred());
    }

    /// `games` firsts of four at `game` for `who`, against the computer at
    /// Gold: out of Bronze after a few.
    fn won(ranks: &mut Ranks, who: u64, game: Minigame, games: u64, now: u64) {
        for at in 0..games {
            let played = Played {
                game,
                ..four(&[who], [0, 1, 2, 3], Tier::Gold)
            };
            assert_eq!(rate(ranks, &played, now + at).len(), 1);
        }
    }

    #[test]
    fn people_are_called_by_their_rank_in_a_rated_game_and_are_themselves_again_out_of_it() {
        // Hajun, 2026-12-03: "make it so that your name, not just the bots
        // name are shown as "Rank + name" in both chat and as ur nametag in
        // the game, ofc not as the main nametag in the lobby cuz its
        // minigame specific".
        let now = unix_now();
        let mut ranks = Ranks::default();
        won(&mut ranks, 7, Minigame::BridgeWars, 3, now);
        let tier = ranks.tier(7, Minigame::BridgeWars, now);
        assert_ne!(tier, Tier::Bronze, "three firsts are out of Bronze");
        // Bronze in a game never played, where everyone begins, and for
        // someone nothing is known of.
        assert_eq!((ranks.tier(7, Minigame::KnockOff, now), ranks.tier(8, Minigame::BridgeWars, now)), (Tier::Bronze, Tier::Bronze));
        let own = Member {
            id: 7,
            name: "Hajun".into(),
            look: "girl".into(),
            ai: false,
        };
        // As the computer's players are: the tier's word, and the name;
        // nothing else of them another's.
        let called = ranks.called(&own, Minigame::BridgeWars, now);
        assert_eq!(
            called,
            Member {
                name: format!("{} Hajun", rank::tier_word(tier)),
                ..own.clone()
            }
        );
        assert_eq!(called.name, rank::computer_name(tier, "Hajun"));
        assert_eq!(ranks.called(&own, Minigame::KnockOff, now).name, "Bronze Hajun");
        // A name called by a tier is told from one that is not, whatever
        // the name: someone may be called Gold.
        assert!(by_rank("Gold Hajun", "Hajun") && by_rank("Grandmaster Hajun", "Hajun") && by_rank("Bronze Gold", "Gold"));
        for plain in ["Hajun", "Golden Hajun", "GoldHajun", "Gold  Hajun", " Hajun", "Gold Hajun2", "gold Hajun"] {
            assert!(!by_rank(plain, "Hajun"), "{plain}");
        }
        assert!(!by_rank("Gold", "Gold") && !by_rank("Gold Gold", "Gold Gold"));

        // As the server keeps it, each tick before anything is sent.
        let mut world = World::new();
        world.insert_resource(ranks);
        let system = world.register_system(call_by_rank);
        let body = world.spawn((Venue::Town, Account(own.clone()), own.clone())).id();
        let named = |world: &World, body: Entity| world.get::<Member>(body).expect("a member").name.clone();
        let written = |world: &World, body: Entity| world.entity(body).get_ref::<Member>().expect("a member").last_changed();
        world.run_system(system).expect("it runs");
        assert_eq!(named(&world, body), "Hajun");
        // In a rated game with their own name on them, however they came
        // into it (a device back in its seat): by their rank.
        *world.get_mut::<Venue>(body).unwrap() = Venue::Arena;
        world.run_system(system).expect("it runs");
        assert_eq!(named(&world, body), called.name);
        // Nothing is written while nothing changes.
        let before = written(&world, body);
        world.run_system(system).expect("it runs");
        world.run_system(system).expect("it runs");
        assert_eq!(written(&world, body), before);
        // The tier the game wrote on them as they went in stays, whatever
        // they are at now.
        let earlier = Member {
            name: "Silver Hajun".into(),
            ..own.clone()
        };
        world.entity_mut(body).insert(earlier.clone());
        world.run_system(system).expect("it runs");
        assert_eq!(world.get::<Member>(body), Some(&earlier));
        // Another name chosen in the game (`Ask::Profile` writes the
        // account and the body): called by their rank with it.
        let renamed = Member {
            name: "Mochi".into(),
            ..own.clone()
        };
        world.entity_mut(body).insert((Account(renamed.clone()), renamed.clone()));
        world.run_system(system).expect("it runs");
        assert_eq!(named(&world, body), rank::computer_name(tier, "Mochi"));
        // Out to the town, whatever way: who their account is.
        *world.get_mut::<Venue>(body).unwrap() = Venue::Town;
        world.run_system(system).expect("it runs");
        assert_eq!(world.get::<Member>(body), Some(&renamed));
        // Knock Off, and House Builder's lobby and plots, by rank; the
        // games with no rank, and home, by name.
        for (venue, ranked) in [
            (Venue::KnockOff, true),
            (Venue::Home, false),
            (Venue::Lobby, true),
            (Venue::Plot(3), true),
            (Venue::BlendIn, false),
            (Venue::BridgeRace, false),
            (Venue::LastStand, false),
        ] {
            *world.get_mut::<Venue>(body).unwrap() = venue;
            world.run_system(system).expect("it runs");
            let name = named(&world, body);
            assert_eq!((by_rank(&name, "Mochi"), name == "Mochi"), (ranked, !ranked), "{venue:?}: {name}");
        }
        // Whoever a game has passing for someone else is who the game
        // says, in whatever game.
        let guise = Member {
            name: "Baker".into(),
            ..own.clone()
        };
        let hidden = world.spawn((Venue::KnockOff, Account(own.clone()), guise.clone(), Disguised)).id();
        world.run_system(system).expect("it runs");
        assert_eq!(world.get::<Member>(hidden), Some(&guise));
    }

    #[test]
    fn what_someone_says_they_wear_is_kept_if_it_is_theirs_and_their_rank_s_tier_is_the_server_s_to_say() {
        use bevy::ecs::message::Messages;

        // Hajun, 2026-12-03: "make it so u automatically have player titles
        // of the minigame's ranks after you atleast play 1 game of that
        // like "Bronze Bridge Wars" or "Grandmaster Bridge Wars"".
        let now = unix_now();
        let mut ranks = Ranks::default();
        let title = Title {
            season: 1,
            game: Minigame::BridgeWars,
            tier: Tier::Diamond,
            top: None,
        };
        ranks.titles.insert(7, vec![title]);
        // Newcomer is anyone's; a season's title only whose it is, as it
        // was given.
        assert_eq!(ranks.may_wear(7, Worn::Newcomer), Worn::Newcomer);
        assert_eq!(ranks.may_wear(7, Worn::Season(title)), Worn::Season(title));
        assert_eq!(ranks.may_wear(8, Worn::Season(title)), Worn::Newcomer, "another's");
        assert_eq!(ranks.may_wear(7, Worn::Season(Title { top: Some(3), ..title })), Worn::Newcomer, "made up");
        // Their rank in a rated game, whatever tier the device says: only
        // which game is kept.
        let said = Worn::Rank {
            game: Minigame::KnockOff,
            tier: Tier::Grandmaster,
        };
        let kept = ranks.may_wear(7, said);
        assert!(matches!(kept, Worn::Rank { game: Minigame::KnockOff, tier: Tier::Bronze }), "{kept:?}");
        let unrated = Worn::Rank {
            game: Minigame::LastStand,
            tier: Tier::Gold,
        };
        assert_eq!(ranks.may_wear(7, unrated), Worn::Newcomer);
        // Worn as Newcomer until a game of it is played, and from then at
        // the tier they are at.
        assert_eq!(ranks.worn(7, kept, now), Worn::Newcomer);
        won(&mut ranks, 7, Minigame::KnockOff, 1, now);
        assert_eq!(ranks.worn(7, kept, now), rank::rank_title(Minigame::KnockOff, ranks.shown(7, Minigame::KnockOff, now).0, 1).expect("a game played"));
        won(&mut ranks, 7, Minigame::KnockOff, 2, now + 1);
        let tier = ranks.tier(7, Minigame::KnockOff, now);
        assert_ne!(tier, Tier::Bronze);
        let theirs = Worn::Rank { game: Minigame::KnockOff, tier };
        assert_eq!(ranks.worn(7, kept, now), theirs);
        assert_eq!(ranks.worn(7, Worn::Season(title), now), Worn::Season(title));
        // A channel is told of everyone but those in Newcomer: 8 chose
        // nothing, and 9 their rank in a game they have not played.
        let people = [(7, kept), (8, Worn::Newcomer), (9, kept)];
        assert_eq!(ranks.wearing(people.into_iter(), now), [Wearing { who: 7, title: theirs }]);

        // As the server hears it: kept on their body, their device one
        // that is told what everyone wears from here on, and their channel
        // of the town told afresh.
        let mut world = World::new();
        world.insert_resource(ranks);
        world.insert_resource(social(&[7]));
        world.init_resource::<Towns>();
        world.init_resource::<Messages<FromClient<Ask>>>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        let (client, body) = (world.spawn_empty().id(), world.spawn_empty().id());
        let (channel, plot) = world.resource_mut::<Towns>().sit(body, 7, None);
        world.entity_mut(body).insert(Body::person(client, Who(7), Room::Town(channel), plot, Some(channel), 0, 0.0));
        world.entity_mut(client).insert(Plays(body));
        world.resource_mut::<Towns>().take_stirred();
        assert!(!world.resource::<Ranks>().sees_titles(client));
        let hear = world.register_system(hear);
        let say = |world: &mut World, worn: Worn| {
            world.resource_mut::<Messages<FromClient<Ask>>>().write(FromClient {
                client_id: ClientId::Client(client),
                message: Ask::Rank(rank::Ask::Wear(worn)),
            });
            world.run_system(hear).expect("the ranks hear");
            (world.get::<Body>(body).expect("their body").wears, world.resource_mut::<Towns>().take_stirred())
        };
        assert_eq!(say(&mut world, said), (kept, vec![channel]));
        assert!(world.resource::<Ranks>().sees_titles(client));
        assert_eq!(say(&mut world, Worn::Season(Title { season: 9, ..title })), (Worn::Newcomer, vec![channel]));
        assert_eq!(say(&mut world, Worn::Season(title)), (Worn::Season(title), vec![channel]));
        // Away in a game, it is kept for when they are back, and no
        // channel is told: sitting down in one again tells it.
        world.get_mut::<Body>(body).unwrap().room = Room::Table(Minigame::KnockOff, 0);
        assert_eq!(say(&mut world, said), (kept, vec![]));
        // Nothing of it is told the device itself here: its channel is,
        // by `players::tell_channels`.
        assert!(world.resource_mut::<Messages<ToClients<Tell>>>().drain().next().is_none());

        // A season over: nobody has played a game of the next, and whoever
        // wore their rank in a game wears Newcomer until they have.
        let (mut ranks, social) = (world.remove_resource::<Ranks>().unwrap(), social(&[7]));
        let closing = ranks.season;
        close_season(&mut ranks, closing, closing + 1, &social, now);
        assert_eq!(ranks.worn(7, kept, now), Worn::Newcomer);
        won(&mut ranks, 7, Minigame::KnockOff, 1, now);
        assert!(matches!(ranks.worn(7, kept, now), Worn::Rank { game: Minigame::KnockOff, .. }));
    }

    #[test]
    fn a_channel_s_devices_that_said_what_they_wear_are_told_what_everyone_in_it_wears() {
        use bevy::ecs::message::Messages;

        let now = unix_now();
        let mut ranks = Ranks::default();
        won(&mut ranks, 2, Minigame::KnockOff, 3, now);
        let theirs = Worn::Rank {
            game: Minigame::KnockOff,
            tier: ranks.tier(2, Minigame::KnockOff, now),
        };
        let mut world = World::new();
        world.init_resource::<Towns>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        // Four in a channel of the town: 1 said Newcomer; 2 their rank in
        // Knock Off, three games of it played; 3's app is one from before,
        // which says nothing; and 4 their rank in Bridge Wars, with no
        // game of it played.
        let knock_off = ranks.may_wear(2, theirs);
        let bridge_wars = ranks.may_wear(4, Worn::Rank { game: Minigame::BridgeWars, tier: Tier::Master });
        let mut people = Vec::new();
        for (who, wears, said) in [(1, Worn::Newcomer, true), (2, knock_off, true), (3, Worn::Newcomer, false), (4, bridge_wars, true)] {
            let (client, body) = (world.spawn_empty().id(), world.spawn_empty().id());
            let (channel, plot) = world.resource_mut::<Towns>().sit(body, who, Some(0));
            assert_eq!(channel, 0);
            let member = Member {
                id: who,
                name: format!("Person {who}"),
                look: "boy".into(),
                ai: false,
            };
            let mut body_of = Body::person(client, Who(who), Room::Town(channel), plot, Some(channel), 0, 0.0);
            body_of.wears = wears;
            world.entity_mut(body).insert((body_of, member.clone(), Account(member)));
            if said {
                ranks.titled.insert(client);
            }
            people.push((client, body));
        }
        world.insert_resource(ranks);
        let system = world.register_system(crate::players::tell_channels);
        let told = |world: &mut World| -> Vec<(usize, Vec<Wearing>)> {
            world.run_system(system).expect("the channels are told");
            let told: Vec<ToClients<Tell>> = world.resource_mut::<Messages<ToClients<Tell>>>().drain().collect();
            let mut wears = Vec::new();
            for told in told {
                let (SendTargets::Single(ClientId::Client(client)), Tell::Rank(rank::Tell::Wears(wearing))) = (told.targets, told.message) else {
                    continue;
                };
                wears.push((people.iter().position(|&(device, _)| device == client).expect("one of them"), wearing));
            }
            wears.sort_by_key(|&(device, _)| device);
            wears
        };
        // Everyone who said is told the one title there is to see, the
        // wearer with them; the app from before nothing.
        let seen = vec![Wearing { who: 2, title: theirs }];
        assert_eq!(told(&mut world), [(0, seen.clone()), (1, seen.clone()), (3, seen.clone())]);
        // Nothing more while nothing changes.
        assert!(told(&mut world).is_empty());
        // 2 off to a game: the channel is told there is nobody in a title
        // to see, and they are told nothing of the town meanwhile.
        world.resource_mut::<Towns>().away(people[1].1);
        assert_eq!(told(&mut world), [(0, vec![]), (3, vec![])]);
        // Back: told again, at the tier they are at now.
        world.resource_mut::<Towns>().sit(people[1].1, 2, Some(0));
        assert_eq!(told(&mut world), [(0, seen.clone()), (1, seen.clone()), (3, seen)]);
    }

    #[test]
    fn a_game_rated_tells_the_channel_of_whoever_wears_their_rank_in_it_under_their_name() {
        use bevy::ecs::message::Messages;

        let mut world = World::new();
        world.insert_resource(Ranks::default());
        world.insert_resource(Keeper(None));
        world.insert_resource(social(&[7, 8, 9, 10]));
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Messages<Played>>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        let wars = Worn::Rank {
            game: Minigame::BridgeWars,
            tier: Tier::Bronze,
        };
        let knock_off = Worn::Rank {
            game: Minigame::KnockOff,
            tier: Tier::Bronze,
        };
        // Four of a game of Bridge Wars now rated, each as they are when
        // it is: 7 back in the town in channel 3 wearing their rank in it;
        // 8 in channel 4 wearing their rank in another game; 9 in channel
        // 5 in Newcomer; and 10 wearing theirs but still in the game's
        // room, whose channel is told as they sit down in it again.
        for (who, wears, room) in [(7, wars, Room::Town(3)), (8, knock_off, Room::Town(4)), (9, Worn::Newcomer, Room::Town(5)), (10, wars, Room::Arena(0))] {
            let client = world.spawn_empty().id();
            let mut body_of = Body::person(client, Who(who), room, 0, Some(0), 0, 0.0);
            body_of.wears = wears;
            let body = world.spawn(body_of).id();
            world.resource_mut::<Everyone>().0.insert(Who(who), body);
        }
        let side = |place, a, b| PlayedSide {
            place,
            seats: vec![Sat::Person(a), Sat::Person(b)],
        };
        let computers = |place| PlayedSide {
            place,
            seats: vec![Sat::Computer(Tier::Gold), Sat::Computer(Tier::Gold)],
        };
        world.resource_mut::<Messages<Played>>().write(Played {
            game: Minigame::BridgeWars,
            sides: vec![side(0, 7, 8), side(1, 9, 10), computers(2), computers(3)],
            left: Vec::new(),
        });
        let rate_games = world.register_system(rate_games);
        world.run_system(rate_games).expect("the ranks' system");
        assert_eq!(world.resource_mut::<Towns>().take_stirred(), [3]);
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
