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
//! given, every rating rolled into the next, softly reset
//! (`Rating::roll_into`). **A season is three days since 2026-12-06**
//! (Hajun's; `rank::Calendar`), so this happens every third midnight in
//! Korea, and **what a close gives is written with what it did to every
//! rating, all of it or none** ([`Job::Close`]): a server that stops
//! between the two closes the season again as it next starts, out of the
//! ratings as they were, and nobody is given a thing twice.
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
//! [`Ranks::wearing`]). **A season's title or Newcomer, and nothing else,
//! since 2026-12-06** (`rank::RANK_TITLES`, off: Hajun, 2026-12-05,
//! "remove the current title thing where the title is based on the
//! current rank"): whoever says they wear their rank in a game is kept as
//! Newcomer.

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
/// game, **which is their title of it, kept for good** (the SR they ended
/// on, whose tier the title says, and their place in the Top 100 if they
/// had one; nothing ever takes a row out but its account being deleted);
/// and the seasons that have been closed, given once.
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
    /// SR for each of its people on top of what its place does to theirs
    /// (`rank::apply`, since 2026-12-05): what the game gives for
    /// something done in it besides, Knock Off's knock-offs. Nothing in
    /// every other game.
    pub bonus: i16,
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
    /// When seasons end: the game's own, `rank::Calendar::REAL`, but in a
    /// run made to try a season's end out ([`SEASON_KNOB`]).
    calendar: rank::Calendar,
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
            calendar: rank::Calendar::REAL,
            watchers: HashSet::new(),
            told: HashMap::new(),
            placers: HashSet::new(),
            titled: HashSet::new(),
        }
    }
}

impl Ranks {
    /// Ranks as the tables keep them, read as the server starts, and
    /// whatever of the ratings had to be rolled on to be of its season,
    /// for writing down.
    ///
    /// **The season** is the one after the last closed, or the one the
    /// ratings were last played in if that is later (or nothing is closed
    /// yet, as before the first season's end): never the clock's, which
    /// [`close`] goes by, closing every season whose end has passed, one
    /// after another, from this one on.
    ///
    /// A rating kept as of an older season than that is rolled into it
    /// here: there is none while every close is written whole
    /// ([`Job::Close`]), and one from a close that was not is shown at
    /// nothing until it is (`Ranks::standings` goes by the season).
    fn of(kept: Kept) -> (Self, Vec<(u64, Minigame, Rating)>) {
        let mut ranks = Self::default();
        let played = kept.ratings.iter().map(|(.., rating)| rating.season).max();
        ranks.season = match (kept.closed, played) {
            (Some(closed), Some(played)) => closed.saturating_add(1).max(played),
            (Some(closed), None) => closed.saturating_add(1),
            (None, Some(played)) => played,
            (None, None) => ranks.season,
        };
        for (who, game, rating) in kept.ratings {
            ranks.ratings.insert((who, game), rating);
        }
        for (who, title) in kept.titles {
            ranks.titles.entry(who).or_default().push(title);
        }
        // Each one's in the order closes give them: by season, and a
        // season's in the selector's order of its games.
        let place = |game: Minigame| rank::GAMES.iter().position(|&rated| rated == game);
        for titles in ranks.titles.values_mut() {
            titles.sort_by_key(|title| (title.season, place(title.game)));
        }
        let mut rolled = Vec::new();
        for game in rank::GAMES {
            let middle = ranks.middle(game);
            let season = ranks.season;
            for ((who, of), rating) in ranks.ratings.iter_mut() {
                if *of == game && rating.season < season {
                    rating.roll_into(season, middle);
                    rolled.push((*who, game, *rating));
                }
            }
        }
        rolled.sort_by_key(|&(who, game, _)| (who, rank::number(game)));
        (ranks, rolled)
    }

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

    /// Everyone on `game`'s board this season, in its order ([`Ranks::board`]):
    /// **everyone who has played a game of it this season** (since
    /// 2026-12-06, mine: until then everyone with a rating, which a new
    /// season had back at 600 with no game played; a new season leaves SR
    /// where it softly reset it now, and whoever has not played since would
    /// stand on the board over those who have), the highest SR first, then
    /// the most games, then who came first; each with the SR they are shown
    /// at and their games. **The Top 100's places are its places**
    /// ([`top_place`]).
    fn placed(&self, game: Minigame, now: u64, social: &Social) -> Vec<(u64, u16, u32)> {
        let mut placed: Vec<(u64, u16, u32)> = self
            .ratings
            .iter()
            .filter(|((who, of), rating)| *of == game && rating.season == self.season && rating.games > 0 && social.person(*who).is_some())
            .filter_map(|((who, _), rating)| Some((*who, rating.shown(now)?, rating.games)))
            .collect();
        placed.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(&b.0)));
        placed
    }

    /// Where `who` stands in every game, and their group's average in each
    /// if they are in one ("Group: 1020 SR", Hajun's); and, in the Top 100
    /// of a game, their place on its board and the SR of whoever stands one
    /// place over them on it and one under, whoever they are (since
    /// 2026-12-06, for "10 more to Top 1" on its card, [`Standing::under`]).
    fn standings(&self, who: u64, social: &Social, now: u64) -> Standings {
        let mut group = social.mates(who);
        if !group.is_empty() {
            group.push(who);
        }
        let games = rank::GAMES
            .iter()
            .map(|&game| {
                let rating = self.rating(who, game);
                let top = top_place(&self.placed(game, now, social), who);
                Standing {
                    game,
                    sr: rating.shown(now).filter(|_| rating.season == self.season),
                    placing: if rating.season == self.season { rating.placing } else { 0 },
                    games: if rating.season == self.season { rating.games } else { 0 },
                    top: top.map(|top| top.place),
                    group: (!group.is_empty()).then(|| self.shown_average(game, &group, now).round().clamp(0.0, f32::from(u16::MAX)) as u16),
                    above: top.and_then(|top| top.above),
                    below: top.and_then(|top| top.below),
                }
            })
            .collect();
        Standings {
            season: self.season_at(now),
            games,
            titles: self.titles.get(&who).cloned().unwrap_or_default(),
        }
    }

    /// The season it is at `now`, as devices are told it: the clock's
    /// (`rank::Calendar`), which is the one the ratings are of but for the
    /// second it takes [`close`] to close one. Never a season before the
    /// ratings', though: should the tables ever be ahead of the clock (the
    /// first season's end put later in a new build, after it had come and
    /// been closed), the season said is the tables', ending when the clock
    /// comes to its end, which is when it will be closed.
    fn season_at(&self, now: u64) -> rank::Season {
        let clock = self.calendar.at(now);
        if clock.number >= self.season {
            return clock;
        }
        rank::Season {
            number: self.season,
            begins: clock.begins,
            ends: self.calendar.ends(self.season),
        }
    }

    /// `game`'s board this season, asked by `asker`: everyone who has
    /// played a game of it this season ([`Ranks::placed`]), the highest SR
    /// first, a hundred at the most, and the asker's own row under it if
    /// they have and are not among them.
    fn board(&self, game: Minigame, asker: u64, social: &Social, now: u64) -> Board {
        let placed = self.placed(game, now, social);
        let row = |at: usize, (who, sr, games): (u64, u16, u32)| {
            let person = social.person(who)?;
            Some(Row {
                place: at as u16 + 1,
                who,
                name: person.name.clone(),
                tag: person.tag,
                sr,
                games,
                top: at < rank::TOP && rank::top_worthy(sr, games),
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

    /// What `who` is kept as wearing, having said `asked`: Newcomer, or a
    /// season's title of theirs, as it was given; and, while those are
    /// titles (`rank::RANK_TITLES`, off since 2026-12-06: `Worn::allowed`),
    /// their rank in a rated game, whose tier is never theirs to say
    /// ([`Ranks::worn`] says it as it is told); Newcomer for anything
    /// else, as for the rank in a game a device from before they were
    /// turned off still says its player wears.
    fn may_wear(&self, who: u64, asked: Worn) -> Worn {
        match asked.allowed() {
            Worn::Season(title) if self.titles.get(&who).is_some_and(|titles| titles.contains(&title)) => asked,
            Worn::Rank { game, .. } if rank::GAMES.contains(&game) => Worn::Rank { game, tier: Tier::Bronze },
            _ => Worn::Newcomer,
        }
    }

    /// What `who`, kept as wearing `kept`, wears now: a season's title as
    /// it is; their rank in a game at the tier they are at this moment,
    /// once they have played a game of it this season
    /// ([`rank::rank_title`]: never, while those are no titles), and
    /// Newcomer until then.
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

/// Someone's place in a game's Top 100 ([`top_place`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Top {
    place: u16,
    /// The SR of whoever stands one place over them on the board, none for
    /// the first, and one place under, none for the last of it.
    above: Option<u16>,
    below: Option<u16>,
}

/// `who`'s place in the Top 100 of a game whose board is `placed`
/// ([`Ranks::placed`]): **their place on the board itself**, everyone who
/// has played counted, if they are worthy of the Top 100
/// ([`rank::top_worthy`]: Master and five games of the season) and it is
/// one of its first hundred; and the SR of whoever stands next to them
/// there, worthy or not. None otherwise.
///
/// (Since 2026-12-06, a checker's finding and the coordinator's call:
/// until then the place was counted among the worthy alone, so that
/// whoever stood under someone over Master with four games was a place
/// higher on their card, and in the title the season's end gave them,
/// than on the board; and the hundredth of the worthy, a hundred and first
/// on the board, was given "S1 Top 100".)
fn top_place(placed: &[(u64, u16, u32)], who: u64) -> Option<Top> {
    let at = placed.iter().take(rank::TOP).position(|&(one, ..)| one == who)?;
    let (_, sr, games) = placed[at];
    rank::top_worthy(sr, games).then(|| Top {
        place: at as u16 + 1,
        above: at.checked_sub(1).map(|over| placed[over].1),
        below: placed.get(at + 1).map(|&(_, sr, _)| sr),
    })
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
    // A title is what its row says: the tier of the SR the season was ended
    // on, and the place in the Top 100 itself (the tier of the season's
    // best and the place's bracket, until 2026-12-06, before any season had
    // been closed). Read as `close_season` gives them, to the field: a
    // device says which it wears by the title whole (`Ranks::may_wear`).
    let titles = db
        .query("SELECT player, game, season, sr, top FROM rank_seasons ORDER BY season, game", &[])?
        .iter()
        .filter_map(|row| {
            let game = rank::game_numbered(row.get(1))?;
            let sr = row.get::<_, i16>(3).clamp(rank::SR_LEAST as i16, rank::SR_MOST as i16) as u16;
            let top = row.get::<_, Option<i16>>(4).map(|top| top.clamp(1, rank::TOP as i16) as u16);
            Some((
                row.get::<_, i64>(0) as u64,
                Title {
                    season: row.get::<_, i32>(2).clamp(1, i32::from(u16::MAX)) as u16,
                    game,
                    tier: Tier::of(sr),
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
    /// A season closed ([`close`]): what it gave everyone, written and
    /// their gems added, **and every rating as it was rolled into the
    /// next** (since 2026-12-06: each was a job of its own before the
    /// close's, and a server stopped between them began again in the new
    /// season with the old one never closed, its titles and gems given to
    /// nobody). All of it once, or none of it.
    Close {
        season: u16,
        given: Vec<Given>,
        rolled: Vec<(u64, Minigame, Rating)>,
    },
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

/// Writes `rating` down as `who`'s in `game`, through the connection or a
/// season's close as it is written: not for an account deleted meanwhile.
fn write_rating(db: &mut impl postgres::GenericClient, who: u64, game: Minigame, rating: &Rating) -> Result<(), postgres::Error> {
    let small = |n: Option<u16>| n.map(|n| n as i16);
    db.execute(
        "INSERT INTO ranks (player, game, season, mmr, sigma, sr, placements, games, best, guard, played, placed_ever) \
         SELECT $1::bigint, $2::smallint, $3::integer, $4::real, $5::real, $6::smallint, $7::smallint, $8::integer, \
         $9::smallint, $10::smallint, $11::bigint, $12::boolean \
         WHERE EXISTS (SELECT 1 FROM players WHERE id = $1) \
         ON CONFLICT (player, game) DO UPDATE SET season = $3, mmr = $4, sigma = $5, sr = $6, placements = $7, \
         games = $8, best = $9, guard = $10, played = $11, placed_ever = $12",
        &[
            &(who as i64),
            &rank::number(game),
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
    Ok(())
}

/// Writes `job` down: a rating of an account deleted meanwhile left
/// unwritten; a season's close once, however many times it is asked, and
/// whole or not at all: that it is closed, what it gave each player and
/// the gems with it, and every rating as it goes into the next season.
fn write(db: &mut Client, job: &Job) -> Result<(), postgres::Error> {
    match job {
        Job::Rating { who, game, rating } => write_rating(db, *who, *game, rating)?,
        Job::Close { season, given, rolled } => {
            let mut transaction = db.transaction()?;
            let first = transaction.execute(
                "INSERT INTO rank_closed (season) VALUES ($1) ON CONFLICT (season) DO NOTHING",
                &[&i32::from(*season)],
            )? == 1;
            if first {
                for one in given {
                    let kept = transaction.execute(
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
                    )? == 1;
                    // The gems go with the row that says they were given,
                    // and never without one.
                    if kept {
                        transaction.execute("UPDATE players SET gems = gems + $2 WHERE id = $1", &[&(one.who as i64), &i64::from(one.gems)])?;
                    }
                }
                for (who, game, rating) in rolled {
                    write_rating(&mut transaction, *who, *game, rating)?;
                }
            }
            transaction.commit()?;
        }
    }
    Ok(())
}

/// How many times a rating is tried before it is given up, the connection
/// made again between (the next game writes it whole again); and how many
/// tries of a season's close pass between two lines in the log about it.
const TRIES: u32 = 3;
const SAY_EVERY: u32 = 120;

/// The database's thread for ranks: writes each job as it comes, connecting
/// again whenever the connection has gone. **A season's close is tried
/// until the database has it** (since 2026-12-06; three times, as a rating
/// is, until then), everything after it waiting its turn behind it: given
/// up, the ratings of the new season would be written over a season the
/// tables never closed, and the next start would have its titles and gems
/// given to nobody. Only an answer from the database that it will not have
/// it ends the tries, which nothing should bring about.
fn work(url: &str, jobs: &Receiver<Job>) {
    let mut db: Option<Client> = None;
    for job in jobs {
        let closes = matches!(job, Job::Close { .. });
        let mut tried = 0u32;
        while closes || tried < TRIES {
            let says = tried % SAY_EVERY == 0;
            tried = tried.saturating_add(1);
            if db.is_none() {
                match crate::accounts::connect(url) {
                    Ok(client) => db = Some(client),
                    Err(error) => {
                        if says {
                            error!("ranks could not reach the database: {error}");
                        }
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
                    if client.is_closed() {
                        if says {
                            error!("ranks, the database: {error}");
                        }
                        db = None;
                    } else {
                        if let Job::Close { season, .. } = &job {
                            error!("ranks: season {season}'s close was NOT written, the database refusing it: {error}");
                        } else {
                            error!("ranks, the database: {error}");
                        }
                        break;
                    }
                }
            }
        }
    }
}

/// **A test knob of the server's environment: `RT_SEASON_SECS=<seconds>`**
/// makes every season of ranks that long, the one the tables are in ending
/// that many seconds after the server starts, so that a season's end can
/// be lived through in a run on this PC. Read once, as the server starts,
/// and said in the log as a warning. **Never on the server real players
/// use**: it would close a season every few seconds and write every one.
const SEASON_KNOB: &str = "RT_SEASON_SECS";

/// **A knob of the server's environment: `RT_LATE_SEASON=1`** says that a
/// season ended before this server started, and never closed, is to be
/// closed now all the same ([`late_first_close`]): without it, a server
/// with a database in which no season has ever been closed refuses to start
/// after the first season's end.
const LATE_KNOB: &str = "RT_LATE_SEASON";

pub(crate) fn plugin(app: &mut App, db: Option<String>) {
    let mut ranks = Ranks::default();
    // With a database: where it is, the ratings that had to be rolled on to
    // be of the tables' season, and whether a season has ever been closed
    // in it.
    let mut kept_in = None;
    if let Some(url) = db {
        let kept = match crate::accounts::connect(&url).and_then(|mut db| set_up(&mut db)) {
            Ok(kept) => kept,
            Err(error) => panic!("could not set up the ranks' tables: {error}"),
        };
        info!("{} ratings and {} season titles kept, the last season closed {:?}", kept.ratings.len(), kept.titles.len(), kept.closed);
        let never_closed = kept.closed.is_none();
        let (read, rolled) = Ranks::of(kept);
        ranks = read;
        kept_in = Some((url, rolled, never_closed));
    }
    if let Some(secs) = std::env::var(SEASON_KNOB).ok().and_then(|secs| secs.trim().parse::<u64>().ok()).filter(|&secs| secs > 0) {
        ranks.calendar = rank::Calendar {
            first: ranks.season,
            first_ends: unix_now().saturating_add(secs),
            length: secs,
            before: None,
        };
        warn!("{SEASON_KNOB}={secs}: a season of ranks every {secs} s, season {} ending first, for trying a season's end out; never on a server real players use", ranks.season);
    }
    let never_closed = kept_in.as_ref().is_some_and(|&(_, _, never_closed)| never_closed);
    let meant = std::env::var(LATE_KNOB).is_ok_and(|said| said.trim() == "1");
    let now = unix_now();
    if let Some(why) = late_first_close(never_closed, &ranks, now, meant) {
        error!("{why}");
        panic!("{why}");
    }
    if meant && late_first_close(never_closed, &ranks, now, false).is_some() {
        warn!("ranks: {LATE_KNOB}=1: season {} ended before this start and was never closed: it is closed now, late, as meant", ranks.season);
    }
    let keeper = match kept_in {
        Some((url, rolled, _)) => {
            let (jobs, to_worker) = channel();
            std::thread::Builder::new()
                .name("ranks".into())
                .spawn(move || work(&url, &to_worker))
                .expect("a thread for the ranks' database");
            let keeper = Keeper(Some(jobs));
            if !rolled.is_empty() {
                warn!("ranks: {} ratings kept as of a season before {} rolled into it", rolled.len(), ranks.season);
            }
            for (who, game, rating) in rolled {
                keeper.keep(Job::Rating { who, game, rating });
            }
            keeper
        }
        None => Keeper(None),
    };
    let season = ranks.calendar.at(unix_now());
    info!("ranks: the tables are in season {}, the clock in season {} (which ends in {} s)", ranks.season, season.number, season.ends.saturating_sub(unix_now()));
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

/// Why a server is not to start, if it is not (since 2026-12-06, the
/// coordinator's call on a checker's finding): **with a database in which
/// no season has ever been closed** (`never_closed`; production's, until
/// the first close), **once the clock is past the end of the season the
/// tables are in**, which would be closed the moment it started, days
/// late it may be, its titles and gems given by everyone's SR as it is
/// then; unless the server is told it is meant ([`LATE_KNOB`], `meant`).
/// The first season's end is a number built in (`rank::SEASON_1_ENDS`),
/// to be set as the deploy is: a build deployed after it, the number left
/// as it was, would close a season nobody had been told was ending. Never
/// without a database (a test, a server on this PC), whose seasons nobody
/// keeps; and never in a run of [`SEASON_KNOB`]'s, whose first season ends
/// after the start.
fn late_first_close(never_closed: bool, ranks: &Ranks, now: u64, meant: bool) -> Option<String> {
    let clock = ranks.calendar.at(now).number;
    if !never_closed || meant || clock <= ranks.season {
        return None;
    }
    let ended = ranks.calendar.ends(ranks.season);
    let ago = now.saturating_sub(ended);
    Some(format!(
        "ranks: NOT STARTING. Season {season} ended {hours} h {minutes} min ago (at {ended}, seconds since 1970; rank::SEASON_1_ENDS is {first}), \
         and no season has ever been closed in this database: started, this server would close season {season} at once, \
         late, giving its titles and gems by everyone's SR as it is now. If that is meant, start it with {LATE_KNOB}=1 \
         (in /etc/roundtown/env on the VM); if not, build it with rank::SEASON_1_ENDS a midnight in Korea after the deploy.",
        season = ranks.season,
        hours = ago / 3600,
        minutes = ago % 3600 / 60,
        first = rank::SEASON_1_ENDS,
    ))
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
            // the title theirs with this, their first game. (Nobody is
            // kept as wearing one while those are no titles,
            // `rank::RANK_TITLES`.)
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
            let change =
                rank::apply(played.game, rating, rated.players[at][seat], side.place, played.sides.len(), rated.score[at], side.bonus, now);
            changes.push((who, change));
        }
    }
    changes
}

/// Every season over: closed, one after another, the oldest first (since
/// 2026-11-30, `rank::Season`; one, and on to the clock's, until
/// 2026-12-06, with a season two months long). Everyone who played a game
/// of it is given its title for that game and gems by the best tier they
/// reached in it, or a Top 100 place at its end ([`close_season`]), written
/// down and the gems added to their account, once; and every rating is
/// rolled into the next season, softly reset (`Rating::roll_into`). What a
/// close gives and what it does to every rating are written together
/// ([`Job::Close`]).
///
/// A server started after the ends of two seasons closes both, in order:
/// the second gives nothing, nobody having played a game of it, and pulls
/// nothing, a rating being pulled only out of a season it was played in.
#[allow(clippy::too_many_arguments)]
fn close(
    mut ranks: ResMut<Ranks>,
    keeper: Res<Keeper>,
    social: Res<Social>,
    everyone: Res<Everyone>,
    mut holds: Query<(&Body, &mut Holds)>,
    watchers: Res<crate::bag::Watchers>,
    mut towns: ResMut<Towns>,
    time: Res<Time>,
    mut since: Local<f32>,
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    *since += time.delta_secs();
    if *since < LOOK_EVERY {
        return;
    }
    *since = 0.0;
    let season = ranks.calendar.at(unix_now()).number;
    while ranks.season < season {
        let closing = ranks.season;
        let given = close_season(&mut ranks, closing, &social);
        info!("ranks: season {closing} closed, {} titles given, season {} begins", given.len(), ranks.season);
        // While their rank in a game is a title (`rank::RANK_TITLES`):
        // nobody has played a game of the new season, whoever wore theirs
        // wears Newcomer until they have, and every channel is told. A
        // season's title is as it was, and a new one is worn by nobody
        // until they choose it.
        if rank::RANK_TITLES {
            for channel in 0..towns.channels() {
                towns.stir(channel);
            }
        }
        // Whoever is here has the gems at once, and their device is told its
        // bag with them, as a purchase's answer tells it (since 2026-12-06:
        // it showed them only as it next came online); the database has
        // them either way.
        let mut gems: HashMap<u64, u32> = HashMap::new();
        for one in &given {
            *gems.entry(one.who).or_insert(0) += one.gems;
        }
        for (who, gems) in gems {
            if let Some((body, mut held)) = everyone.0.get(&Who(who)).and_then(|&body| holds.get_mut(body).ok()) {
                held.gift_gems(gems);
                if let Some(client) = body.client {
                    held.tell_unasked(client, &watchers, &mut tells);
                }
            }
        }
        let mut rolled: Vec<(u64, Minigame, Rating)> = ranks.ratings.iter().map(|(&(who, game), &rating)| (who, game, rating)).collect();
        rolled.sort_by_key(|&(who, game, _)| (who, rank::number(game)));
        keeper.keep(Job::Close { season: closing, given, rolled });
    }
}

/// Closes season `closing` of `ranks`, which is the one its ratings are of,
/// and rolls every rating into the next: what it gave everyone who played
/// a game of it, for each game they played.
///
/// **The title** (since 2026-12-06; Hajun, 2026-12-05: "at end of season,
/// the top 100 leaderboard ppl get "S1 Top 2 Bridge Wars" and other ppl
/// get sth like "S1 Grandmaster Bridge Wars" ... as the rank that u
/// finished that season with for each minigame that u atleast played 1
/// game"): the tier of the SR they ended the season on, as it was shown as
/// the season ended, decay and all; and their place in the game's Top 100
/// then, if they had one, the place itself (the tier of the best SR of the
/// season and the place's bracket, until then, no season having closed).
/// **The gems** are as they were: by the best tier reached in the season,
/// or for a Top 100 place at its end ([`rank::gems_for`]).
fn close_season(ranks: &mut Ranks, closing: u16, social: &Social) -> Vec<Given> {
    // Only the season the ratings are of is there to close: one closed
    // already has given what it gave.
    if closing != ranks.season || closing == u16::MAX {
        return Vec::new();
    }
    let next = closing + 1;
    // As the season ended, however long after it this is.
    let ended = ranks.calendar.ends(closing);
    let mut given = Vec::new();
    for game in rank::GAMES {
        let board = ranks.placed(game, ended, social);
        let middle = ranks.middle(game);
        let mut placed: Vec<(u64, Rating)> = ranks
            .ratings
            .iter()
            .filter(|((_, of), rating)| *of == game && rating.season == closing && rating.sr.is_some() && rating.games > 0)
            .map(|((who, _), rating)| (*who, *rating))
            .collect();
        placed.sort_by_key(|(who, _)| *who);
        for (who, rating) in placed {
            let sr = rating.shown(ended).unwrap_or(rank::SR_LEAST);
            let best = rating.best.unwrap_or(sr).max(sr);
            let place = top_place(&board, who).map(|top| top.place);
            let title = Title {
                season: closing,
                game,
                tier: Tier::of(sr),
                top: place,
            };
            let titles = ranks.titles.entry(who).or_default();
            if !titles.contains(&title) {
                titles.push(title);
            }
            given.push(Given {
                who,
                game,
                sr,
                best,
                top: place,
                gems: rank::gems_for(Tier::of(best), place),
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
    use crate::accounts::{Record, Snapshot};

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
            sides: seats.into_iter().zip(places).map(|(sat, place)| PlayedSide { place, seats: vec![sat], bonus: 0 }).collect(),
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
                PlayedSide { place: 2, seats: vec![Sat::Person(7), Sat::Person(8)], bonus: 0 },
                PlayedSide { place: 0, seats: vec![Sat::Computer(Tier::Gold), Sat::Computer(Tier::Gold)], bonus: 0 },
                PlayedSide { place: 0, seats: vec![Sat::Person(9), Sat::Computer(Tier::Gold)], bonus: 0 },
                PlayedSide { place: 3, seats: vec![Sat::Computer(Tier::Gold), Sat::Computer(Tier::Gold)], bonus: 0 },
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
        *world.get_mut::<Venue>(body).unwrap() = Venue::Arena(roundtown_net::ArenaMap::Town);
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
    fn what_someone_says_they_wear_is_kept_if_it_is_a_season_s_title_of_theirs_and_their_rank_as_it_is_now_is_none() {
        use bevy::ecs::message::Messages;

        // Hajun, 2026-12-05: "remove the current title thing where the title
        // is based on the current rank - it should instead only be given out
        // at the end of season".
        let now = unix_now();
        let mut ranks = Ranks::default();
        let title = Title {
            season: 1,
            game: Minigame::BridgeWars,
            tier: Tier::Diamond,
            top: None,
        };
        let second = Title {
            season: 1,
            game: Minigame::KnockOff,
            tier: Tier::Master,
            top: Some(2),
        };
        ranks.titles.insert(7, vec![title, second]);
        // Newcomer is anyone's; a season's title only whose it is, as it
        // was given, to the place.
        assert_eq!(ranks.may_wear(7, Worn::Newcomer), Worn::Newcomer);
        assert_eq!(ranks.may_wear(7, Worn::Season(title)), Worn::Season(title));
        assert_eq!(ranks.may_wear(7, Worn::Season(second)), Worn::Season(second));
        assert_eq!(ranks.may_wear(8, Worn::Season(title)), Worn::Newcomer, "another's");
        assert_eq!(ranks.may_wear(7, Worn::Season(Title { top: Some(3), ..title })), Worn::Newcomer, "made up");
        assert_eq!(ranks.may_wear(7, Worn::Season(Title { top: Some(1), ..second })), Worn::Newcomer, "a better place than theirs");
        // Their rank in a game as it is now is no title: whoever says it
        // (an app's choice kept from before, or one made up) is kept as
        // Newcomer, whatever they have played, and nothing breaks.
        won(&mut ranks, 7, Minigame::KnockOff, 3, now);
        assert_ne!(ranks.tier(7, Minigame::KnockOff, now), Tier::Bronze);
        let said = Worn::Rank {
            game: Minigame::KnockOff,
            tier: Tier::Grandmaster,
        };
        assert_eq!(ranks.may_wear(7, said), Worn::Newcomer);
        let unrated = Worn::Rank {
            game: Minigame::LastStand,
            tier: Tier::Gold,
        };
        assert_eq!(ranks.may_wear(7, unrated), Worn::Newcomer);
        // Nor is one shown that a body was somehow kept as wearing.
        assert_eq!(ranks.worn(7, said, now), Worn::Newcomer);
        assert_eq!(ranks.worn(7, Worn::Season(title), now), Worn::Season(title));
        // A channel is told of everyone but those in Newcomer.
        let people = [(7, Worn::Season(second)), (8, Worn::Newcomer), (9, said)];
        assert_eq!(ranks.wearing(people.into_iter(), now), [Wearing { who: 7, title: Worn::Season(second) }]);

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
        assert_eq!(say(&mut world, Worn::Season(title)), (Worn::Season(title), vec![channel]));
        assert!(world.resource::<Ranks>().sees_titles(client));
        assert_eq!(say(&mut world, Worn::Season(Title { season: 9, ..title })), (Worn::Newcomer, vec![channel]));
        assert_eq!(say(&mut world, Worn::Season(second)), (Worn::Season(second), vec![channel]));
        // Their rank in a game, said: Newcomer, and the channel told, as
        // whoever saw them in a title sees them in none.
        assert_eq!(say(&mut world, said), (Worn::Newcomer, vec![channel]));
        // Away in a game, it is kept for when they are back, and no
        // channel is told: sitting down in one again tells it.
        world.get_mut::<Body>(body).unwrap().room = Room::Table(Minigame::KnockOff, 0);
        assert_eq!(say(&mut world, Worn::Season(title)), (Worn::Season(title), vec![]));
        // Nothing of it is told the device itself here: its channel is,
        // by `players::tell_channels`.
        assert!(world.resource_mut::<Messages<ToClients<Tell>>>().drain().next().is_none());

        // A season over: a season's title is worn on as it was, into the
        // next season and every one after it.
        let (mut ranks, social) = (world.remove_resource::<Ranks>().unwrap(), social(&[7]));
        for _ in 0..3 {
            let closing = ranks.season;
            close_season(&mut ranks, closing, &social);
            assert_eq!(ranks.may_wear(7, Worn::Season(title)), Worn::Season(title));
            assert_eq!(ranks.worn(7, Worn::Season(title), now), Worn::Season(title));
        }
    }

    #[test]
    fn a_channel_s_devices_that_said_what_they_wear_are_told_what_everyone_in_it_wears() {
        use bevy::ecs::message::Messages;

        let now = unix_now();
        let mut ranks = Ranks::default();
        won(&mut ranks, 4, Minigame::BridgeWars, 3, now);
        let title = Title {
            season: 1,
            game: Minigame::KnockOff,
            tier: Tier::Grandmaster,
            top: Some(2),
        };
        let theirs = Worn::Season(title);
        ranks.titles.insert(2, vec![title]);
        let mut world = World::new();
        world.init_resource::<Towns>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        // Four in a channel of the town: 1 said Newcomer; 2 a season's
        // title of theirs; 3's app is one that says nothing; and 4 their
        // rank in Bridge Wars as it is now, three games of it played,
        // which is no title (since 2026-12-06) and is kept as Newcomer.
        let knock_off = ranks.may_wear(2, theirs);
        let bridge_wars = ranks.may_wear(4, Worn::Rank { game: Minigame::BridgeWars, tier: Tier::Master });
        assert_eq!((knock_off, bridge_wars), (theirs, Worn::Newcomer));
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
        // Back: told again.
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
        // (What is behind `rank::RANK_TITLES`, off since 2026-12-06, kept
        // working: nobody is kept as wearing their rank in a game while it
        // is off, and these bodies are written so by hand.)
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
            bonus: 0,
        };
        let computers = |place| PlayedSide {
            place,
            seats: vec![Sat::Computer(Tier::Gold), Sat::Computer(Tier::Gold)],
            bonus: 0,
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
        let social = social(&[1, 2, 3, 4]);
        // Nobody: about where everyone begins.
        assert_eq!(ranks.average(Minigame::KnockOff, &[], now), rank::START);
        for (who, sr, games) in [(1, 2100, 30), (2, 1600, 25), (3, 1800, 4), (4, 1900, 0)] {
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
        // Everyone who has played a game of the season is on the board;
        // only 1 is in the Top 100 (3 has fewer than five games, 2 is
        // under Master). 4, whose SR a new season left where it softly
        // reset it and who has not played since, is not on it, nor has a
        // row of their own under it.
        assert_eq!(order, [(1, true), (3, false), (2, false)]);
        assert_eq!(ranks.board(Minigame::KnockOff, 4, &social, now).mine, None);
        // Their card has their SR all the same, with no game played.
        let idle = ranks.standings(4, &social, now);
        let idle = idle.games.iter().find(|standing| standing.game == Minigame::KnockOff).unwrap();
        assert_eq!((idle.sr, idle.games, idle.top), (Some(1900), 0, None));
        // With a fifth game 3 is in the Top 100.
        ranks.ratings.get_mut(&(3, Minigame::KnockOff)).unwrap().games = 5;
        assert!(ranks.board(Minigame::KnockOff, 2, &social, now).rows.iter().any(|row| row.who == 3 && row.top));
        ranks.ratings.get_mut(&(3, Minigame::KnockOff)).unwrap().games = 4;
        let mine = ranks.standings(1, &social, now);
        let knock_off = mine.games.iter().find(|standing| standing.game == Minigame::KnockOff).unwrap();
        assert_eq!((knock_off.sr, knock_off.top, knock_off.group), (Some(2100), Some(1), None));
    }

    #[test]
    fn whoever_is_in_the_top_100_is_told_the_sr_of_the_places_over_and_under_theirs() {
        // Hajun, 2026-12-05: "the text below ur sr should say "10 more to
        // Top 1" or if ur top 1, then it should say "10 above Top 2"".
        let mut ranks = Ranks::default();
        let now = 1_796_040_000;
        let social = social(&[1, 2, 3, 4, 5]);
        // Four in Knock Off's Top 100, two of them level, whom the board
        // orders by their games; and one under Master, who is not in it.
        for (who, sr, games) in [(1, 2110, 30), (2, 2100, 30), (3, 1900, 40), (4, 1900, 30), (5, 1700, 30)] {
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
        let of = |ranks: &Ranks, who: u64, game: Minigame| *ranks.standings(who, &social, now).games.iter().find(|standing| standing.game == game).unwrap();
        let said = |ranks: &Ranks, who: u64| {
            let standing = of(ranks, who, Minigame::KnockOff);
            (standing.top, standing.above, standing.below)
        };
        assert_eq!(said(&ranks, 1), (Some(1), None, Some(2100)));
        assert_eq!(said(&ranks, 2), (Some(2), Some(2110), Some(1900)));
        assert_eq!(said(&ranks, 3), (Some(3), Some(2100), Some(1900)));
        // Under the last of the Top 100 is whoever is under them on the
        // board, in it or not.
        assert_eq!(said(&ranks, 4), (Some(4), Some(1900), Some(1700)));
        assert_eq!(said(&ranks, 5), (None, None, None));
        // As their cards say it: the same ten from either side, and one
        // more to pass whoever is level and ahead by their games.
        assert_eq!(of(&ranks, 1, Minigame::KnockOff).under(), rank::Under::AboveTop(10, 2));
        assert_eq!(of(&ranks, 2, Minigame::KnockOff).under(), rank::Under::MoreToTop(10, 1));
        assert_eq!(of(&ranks, 3, Minigame::KnockOff).under(), rank::Under::MoreToTop(200, 2));
        assert_eq!(of(&ranks, 4, Minigame::KnockOff).under(), rank::Under::MoreToTop(1, 3));
        assert_eq!(of(&ranks, 5, Minigame::KnockOff).under(), rank::Under::MoreTo(50, Tier::Master));
        // A game they have not played: where everyone begins, in no Top.
        let other = of(&ranks, 1, Minigame::BridgeWars);
        assert_eq!((other.top, other.above, other.below, other.under()), (None, None, None, rank::Under::MoreTo(150, Tier::Silver)));
        // Alone in it: nobody over or under.
        ranks.ratings.retain(|(who, _), _| *who == 3);
        assert_eq!(said(&ranks, 3), (Some(1), None, None));
    }

    #[test]
    fn a_top_100_place_is_the_place_on_the_board_whoever_stands_over_it() {
        // The checker's finding of 2026-12-06: someone over Master with too
        // few games for the Top 100 stands on the board over whoever is in
        // it, and was counted out of their places. They are counted in now,
        // on the card, in "more to Top", and in a season's title alike.
        let mut ranks = Ranks::default();
        ranks.season = 1;
        let ended = rank::season_ends(1);
        let now = ended - 600;
        let wars = Minigame::BridgeWars;
        let people: Vec<u64> = (1..=103).collect();
        let social = social(&people);
        let rate = |sr: u16, games: u32| Rating {
            sr: Some(sr),
            best: Some(sr),
            games,
            played: now,
            placing: 0,
            ..Rating::new(1)
        };
        // 1, over Master with four games; 2 and 3 in the Top 100, ten SR
        // apart under it.
        ranks.ratings.insert((1, wars), rate(2400, 4));
        ranks.ratings.insert((2, wars), rate(2250, 10));
        ranks.ratings.insert((3, wars), rate(2240, 10));
        let card = |ranks: &Ranks, who: u64| *ranks.standings(who, &social, now).games.iter().find(|standing| standing.game == wars).unwrap();
        let board = ranks.board(wars, 2, &social, now);
        let rows: Vec<(u16, u64, bool)> = board.rows.iter().map(|row| (row.place, row.who, row.top)).collect();
        assert_eq!(rows, [(1, 1, false), (2, 2, true), (3, 3, true)]);
        let (first, second, third) = (card(&ranks, 1), card(&ranks, 2), card(&ranks, 3));
        assert_eq!((first.top, first.above, first.below), (None, None, None), "not in the Top 100: no place of it");
        assert_eq!((second.top, second.above, second.below), (Some(2), Some(2400), Some(2240)));
        assert_eq!(second.under(), rank::Under::MoreToTop(150, 1), "level with the board's first");
        assert_eq!((third.top, third.under()), (Some(3), rank::Under::MoreToTop(10, 2)));
        // 1 fallen under them: 2 and 3 are first and second.
        ranks.ratings.insert((1, wars), rate(2100, 4));
        assert_eq!((card(&ranks, 2).top, card(&ranks, 2).under()), (Some(1), rank::Under::AboveTop(10, 2)));
        assert_eq!(card(&ranks, 3).top, Some(2));
        ranks.ratings.insert((1, wars), rate(2400, 4));

        // The season's end gives the board's places.
        let mut closing = Ranks { season: 1, ..Ranks::default() };
        closing.ratings = ranks.ratings.clone();
        let given = close_season(&mut closing, 1, &social);
        let tops: Vec<(u64, Option<u16>)> = given.iter().map(|one| (one.who, one.top)).collect();
        assert_eq!(tops, [(1, None), (2, Some(2)), (3, Some(3))]);
        assert_eq!(closing.titles[&2][0].top, Some(2));

        // A hundred in the Top 100 under 1: the hundredth of them is a
        // hundred and first on the board, in no Top place, and given the
        // tier's title.
        for who in 4..=103u64 {
            ranks.ratings.insert((who, wars), rate(2200 - who as u16, 10));
        }
        ranks.ratings.remove(&(2, wars));
        ranks.ratings.remove(&(3, wars));
        let board = ranks.board(wars, 103, &social, now);
        assert_eq!(board.rows.len(), rank::TOP);
        assert_eq!((board.rows[99].who, board.rows[99].top), (102, true));
        let mine = board.mine.expect("103's own row under the board");
        assert_eq!((mine.place, mine.who, mine.top), (101, 103, false));
        assert_eq!(card(&ranks, 102).top, Some(100));
        assert_eq!((card(&ranks, 103).top, card(&ranks, 103).above), (None, None));
        let mut closing = Ranks { season: 1, ..Ranks::default() };
        closing.ratings = ranks.ratings.clone();
        let given = close_season(&mut closing, 1, &social);
        let of = |who: u64| given.iter().find(|one| one.who == who).map(|one| one.top);
        assert_eq!((of(1), of(4), of(102), of(103)), (Some(None), Some(Some(2)), Some(Some(100)), Some(None)));
        assert_eq!(closing.titles[&103][0], Title { season: 1, game: wars, tier: Tier::Grandmaster, top: None });
    }

    #[test]
    fn a_server_with_nothing_ever_closed_refuses_to_start_past_the_season_s_end_unless_told_it_is_meant() {
        let mut ranks = Ranks::default();
        ranks.season = 1;
        let end = rank::SEASON_1_ENDS;
        // Before the end: it starts, and closes the season as it ends.
        assert_eq!(late_first_close(true, &ranks, end - 60, false), None);
        // After it, no season ever closed in its database: it refuses,
        // saying why and how to tell it the late close is meant.
        let why = late_first_close(true, &ranks, end + 3 * 3600 + 120, false).expect("refused");
        assert!(why.contains("Season 1 ended 3 h 2 min ago") && why.contains("RT_LATE_SEASON=1"), "{why}");
        // Told so, it starts. So it does where a season was closed before,
        // a later one's close as it starts being what it always was, and
        // with no database (`plugin` passing false for both).
        assert_eq!(late_first_close(true, &ranks, end + 3600, true), None);
        assert_eq!(late_first_close(false, &ranks, end + 3600, false), None);
        // A run of RT_SEASON_SECS's: its first season ends after the start.
        ranks.calendar = rank::Calendar {
            first: 1,
            first_ends: end + 3600 + 90,
            length: 90,
            before: None,
        };
        assert_eq!(late_first_close(true, &ranks, end + 3600, false), None);
        // A database with no rating in it is in the clock's season:
        // nothing to close.
        let fresh = Ranks {
            season: rank::season_at(end + 3600).number,
            ..Ranks::default()
        };
        assert_eq!(late_first_close(true, &fresh, end + 3600, false), None);
    }

    /// A rating of season 1 at `sr`, the season's best `best`, with `games`
    /// of it played, the last a minute before the season ended.
    fn ended_on(sr: u16, best: u16, games: u32, mmr: f32) -> Rating {
        Rating {
            sr: Some(sr),
            best: Some(best),
            games,
            mmr,
            sigma: 70.0,
            placing: 0,
            played: if games > 0 { rank::season_ends(1) - 60 } else { 0 },
            ..Rating::new(1)
        }
    }

    /// Season 1 as it might end: five people in Bridge Wars and Knock Off.
    ///
    /// 1. in the Top 100 of both, first in each;
    /// 2. a Grandmaster in Bridge Wars with four games of the season, too
    ///    few for the Top 100, and in Knock Off ended on Platinum having
    ///    been Diamond at the season's best;
    /// 3. one game of each played, a newcomer still climbing;
    /// 4. no game of either played, a rating of Bridge Wars all the same;
    /// 5. in Bridge Wars' Top 100, third on its board, under 2, and
    ///    nothing of Knock Off.
    fn season_one() -> (Ranks, Social) {
        let mut ranks = Ranks::default();
        ranks.season = 1;
        let wars = Minigame::BridgeWars;
        let knock_off = Minigame::KnockOff;
        ranks.ratings.insert((1, wars), ended_on(2300, 2300, 30, 2250.0));
        ranks.ratings.insert((1, knock_off), ended_on(1800, 1850, 12, 1700.0));
        ranks.ratings.insert((2, wars), ended_on(2150, 2150, 4, 2000.0));
        ranks.ratings.insert((2, knock_off), ended_on(1300, 1520, 12, 1400.0));
        ranks.ratings.insert((3, wars), Rating { placing: 1, ..ended_on(760, 760, 1, 1080.0) });
        ranks.ratings.insert((3, knock_off), Rating { placing: 1, ..ended_on(630, 630, 1, 950.0) });
        ranks.ratings.insert((4, wars), Rating::new(1));
        ranks.ratings.insert((5, wars), ended_on(2000, 2250, 9, 2100.0));
        (ranks, social(&[1, 2, 3, 4, 5]))
    }

    #[test]
    fn a_season_s_close_gives_everyone_who_played_a_title_for_each_game_and_softly_resets_them() {
        // Hajun, 2026-12-05: "at end of season, the top 100 leaderboard ppl
        // get "S1 Top 2 Bridge Wars" and other ppl get sth like "S1
        // Grandmaster Bridge Wars" sth like that ... only be given out at
        // the end of season, as the rank that u finished that season with
        // for each minigame that u atleast played 1 game."
        let (mut ranks, social) = season_one();
        let (wars, knock_off) = (Minigame::BridgeWars, Minigame::KnockOff);
        let given = close_season(&mut ranks, 1, &social);
        assert_eq!(ranks.season, 2);
        let title = |game, tier, top| Title { season: 1, game, tier, top };
        // The Top 100's title is the place itself, on the board, where 2,
        // too few games played for the Top 100, stands over 5; everyone
        // else's the tier of the SR they ended on, whatever the season's
        // best was.
        assert_eq!(ranks.titles[&1], [title(wars, Tier::Grandmaster, Some(1)), title(knock_off, Tier::Master, Some(1))]);
        assert_eq!(ranks.titles[&2], [title(wars, Tier::Grandmaster, None), title(knock_off, Tier::Platinum, None)]);
        assert_eq!(ranks.titles[&3], [title(wars, Tier::Silver, None), title(knock_off, Tier::Bronze, None)]);
        assert_eq!(ranks.titles.get(&4), None, "no game of the season played, no title");
        assert_eq!(ranks.titles[&5], [title(wars, Tier::Grandmaster, Some(3))]);
        // What is written of each, and the gems: as they were, by the best
        // tier of the season, or a Top 100 place at its end.
        let got: Vec<(u64, Minigame, u16, u16, Option<u16>, u32)> = given.iter().map(|one| (one.who, one.game, one.sr, one.best, one.top, one.gems)).collect();
        assert_eq!(got, [
            (1, wars, 2300, 2300, Some(1), 150),
            (2, wars, 2150, 2150, None, rank::gems_for(Tier::Grandmaster, None)),
            (3, wars, 760, 760, None, rank::gems_for(Tier::Silver, None)),
            (5, wars, 2000, 2250, Some(3), 150),
            (1, knock_off, 1800, 1850, Some(1), 150),
            (2, knock_off, 1300, 1520, None, rank::gems_for(Tier::Diamond, None)),
            (3, knock_off, 630, 630, None, rank::gems_for(Tier::Bronze, None)),
        ]);
        // Every rating is of season 2, softly reset: SR 35% of the way
        // back to 600, MMR a tenth of the way to the game's middle (where
        // everyone begins, with so few), the season's own things begun
        // again, and no climb begun again.
        for ((who, game), sr) in [((1, wars), 1705), ((1, knock_off), 1380), ((2, wars), 1608), ((2, knock_off), 1055), ((3, wars), 704), ((3, knock_off), 620), ((5, wars), 1510)] {
            let rating = ranks.rating(who, game);
            assert_eq!((rating.season, rating.sr, rating.best, rating.games, rating.guard), (2, Some(sr), Some(sr), 0, 0), "{who} {game:?}");
        }
        assert_eq!((ranks.rating(1, wars).placing, ranks.rating(3, wars).placing), (0, 1), "nobody's climb begins again; a newcomer's goes on");
        assert!((ranks.rating(1, wars).mmr - 2125.0).abs() < 0.01 && (ranks.rating(2, knock_off).mmr - 1360.0).abs() < 0.01);
        assert_eq!(ranks.rating(4, wars), Rating { season: 2, placed_ever: true, ..Rating::new(1) });
        // What each may wear from here on: Newcomer and their own, as
        // given, and nothing else.
        for (who, titles) in &ranks.titles {
            for &title in titles {
                assert_eq!(ranks.may_wear(*who, Worn::Season(title)), Worn::Season(title));
                assert_eq!(ranks.may_wear(4, Worn::Season(title)), Worn::Newcomer);
            }
        }
        assert_eq!(ranks.may_wear(5, Worn::Season(title(wars, Tier::Grandmaster, Some(1)))), Worn::Newcomer, "the first's");
        assert_eq!(ranks.may_wear(1, Worn::Rank { game: wars, tier: Tier::Grandmaster }), Worn::Newcomer);
        // As their devices are told it a moment into season 2: the season,
        // the titles, and SR on their cards with no game of it played.
        let now = rank::season_ends(1) + 5;
        let mine = ranks.standings(1, &social, now);
        assert_eq!((mine.season.number, mine.season.begins, mine.season.ends), (2, rank::season_ends(1), rank::season_ends(2)));
        assert_eq!(mine.titles, ranks.titles[&1]);
        let card = mine.games.iter().find(|standing| standing.game == wars).unwrap();
        assert_eq!((card.sr, card.games, card.top), (Some(1705), 0, None));
        // The new season's board has nobody on it until someone plays.
        assert!(ranks.board(wars, 1, &social, now).rows.is_empty());
        // (Should the tables be ahead of the clock, the season said is the
        // tables', until the clock comes to its end.)
        let early = ranks.standings(1, &social, rank::season_ends(1) - 500).season;
        assert_eq!((early.number, early.ends), (2, rank::season_ends(2)));

        // Closing season 1 again changes nothing and gives nothing.
        let (ratings, titles) = (ranks.ratings.clone(), ranks.titles.clone());
        assert!(close_season(&mut ranks, 1, &social).is_empty());
        assert_eq!((&ranks.ratings, &ranks.titles, ranks.season), (&ratings, &titles, 2));

        // Season 2: 1 alone plays, a game of Knock Off, which is calm for
        // someone who has played before (no climb's 160). Its close gives
        // them its title, and nobody else anything; whoever sat it out is
        // where season 1's end left them.
        let before = ranks.rating(1, knock_off).sr.unwrap();
        won(&mut ranks, 1, knock_off, 1, now);
        let ended = ranks.rating(1, knock_off).sr.unwrap();
        assert!(ended > before && ended - before < 60, "calm: {before} -> {ended}");
        let given = close_season(&mut ranks, 2, &social);
        assert_eq!(given.iter().map(|one| (one.who, one.game)).collect::<Vec<_>>(), [(1, knock_off)]);
        assert_eq!(ranks.titles[&1].len(), 3);
        assert_eq!(ranks.titles[&1][2], Title { season: 2, game: knock_off, tier: Tier::of(ended), top: None });
        assert_eq!(ranks.rating(1, knock_off).sr, Some(rank::soft_reset(ended)));
        assert_eq!(ranks.rating(1, wars), Rating { season: 3, ..ratings[&(1, wars)] });
        assert_eq!(ranks.rating(5, wars), Rating { season: 3, ..ratings[&(5, wars)] });

        // Three seasons nobody plays in, one after another: nothing given,
        // nothing pulled, every title kept.
        let (ratings, titles) = (ranks.ratings.clone(), ranks.titles.clone());
        for closing in 3..6 {
            assert!(close_season(&mut ranks, closing, &social).is_empty());
        }
        assert_eq!((ranks.season, &ranks.titles), (6, &titles));
        for (key, rating) in &ratings {
            assert_eq!(ranks.ratings[key], Rating { season: 6, ..*rating }, "{key:?}");
        }
    }

    #[test]
    fn a_server_started_after_two_seasons_have_ended_closes_both_in_order_and_writes_each_whole() {
        let (mut ranks, social) = season_one();
        // Seasons of a hundred seconds, the first having ended a hundred
        // and fifty ago: the clock is in season 3, the tables in season 1.
        let now = unix_now();
        ranks.calendar = rank::Calendar {
            first: 1,
            first_ends: now - 150,
            length: 100,
            before: None,
        };
        for rating in ranks.ratings.values_mut() {
            if rating.played > 0 {
                rating.played = now - 200;
            }
        }
        assert_eq!(ranks.calendar.at(now).number, 3);
        let before = ranks.ratings.clone();
        let (jobs, written) = channel();
        let mut world = World::new();
        world.insert_resource(ranks);
        world.insert_resource(Keeper(Some(jobs)));
        world.insert_resource(social);
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Time>();
        world.init_resource::<crate::bag::Watchers>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        // 1 is here: the gems of both their games come to them at once.
        let device = world.spawn_empty().id();
        let mut here = Body::bot(Room::Town(0), 0, 0.0);
        (here.client, here.who) = (Some(device), Who(1));
        let body = world.spawn((here, Holds::of(&Record { gems: 20, ..Record::made_up() }))).id();
        world.resource_mut::<Everyone>().0.insert(Who(1), body);
        let close = world.register_system(close);
        // Looked at once a second.
        world.run_system(close).expect("the close");
        assert!(written.try_recv().is_err());
        world.resource_mut::<Time>().advance_by(Duration::from_secs(2));
        world.run_system(close).expect("the close");
        let jobs: Vec<Job> = written.try_iter().collect();
        let [Job::Close { season: 1, given: first, rolled: second_season }, Job::Close { season: 2, given: none, rolled: third_season }] = &jobs[..] else {
            panic!("{jobs:?}");
        };
        // Season 1 gives its seven titles and writes every rating as it is
        // in season 2; season 2 gives nothing, and writes every rating as
        // it is in season 3, which is as season 1's end left it.
        assert_eq!((first.len(), none.len()), (7, 0));
        assert_eq!((second_season.len(), third_season.len()), (before.len(), before.len()));
        for (who, game, rating) in second_season {
            let mut rolled = before[&(*who, *game)];
            rolled.roll_into(2, rank::START);
            assert_eq!(*rating, rolled, "{who} {game:?}");
            assert!(third_season.contains(&(*who, *game, Rating { season: 3, ..rolled })));
        }
        assert_eq!(world.get::<Holds>(body).unwrap().bag.gems, 20 + 150 + 150);
        let ranks = world.resource::<Ranks>();
        assert_eq!(ranks.season, 3);
        assert_eq!(ranks.titles.values().map(Vec::len).sum::<usize>(), 7);
        assert!(ranks.titles.values().flatten().all(|title| title.season == 1));
        // Nothing more until the next season's end.
        world.resource_mut::<Time>().advance_by(Duration::from_secs(2));
        world.run_system(close).expect("the close");
        assert!(written.try_recv().is_err());
        // Their rank in a game being no title, a close stirs no channel.
        assert!(!world.resource::<Towns>().is_stirred());
    }

    #[test]
    fn the_season_the_tables_are_in_is_the_one_after_the_last_closed_whatever_the_clock_says() {
        let rating = |season: u16, sr: u16, games: u32| Rating {
            season,
            sr: Some(sr),
            best: Some(sr),
            games,
            mmr: 1200.0,
            placing: 0,
            played: 1_796_000_000,
            ..Rating::new(season)
        };
        let wars = Minigame::BridgeWars;
        // As production is before the first season's end: every rating of
        // season 1, nothing closed. Season 1, whatever the clock says, and
        // nothing is touched: `close` closes it when its end has passed.
        let kept = Kept {
            ratings: vec![(1, wars, rating(1, 1400, 9)), (2, wars, rating(1, 700, 2))],
            titles: Vec::new(),
            closed: None,
        };
        let (ranks, rolled) = Ranks::of(kept);
        assert_eq!((ranks.season, rolled.len()), (1, 0));
        assert_eq!(ranks.rating(1, wars), rating(1, 1400, 9));
        // After a close written whole: the season after it, every rating
        // of it already, the titles as they were given.
        let title = Title {
            season: 1,
            game: wars,
            tier: Tier::Platinum,
            top: None,
        };
        let kept = Kept {
            ratings: vec![(1, wars, rating(2, 1120, 0)), (2, wars, rating(2, 665, 3))],
            titles: vec![(1, title)],
            closed: Some(1),
        };
        let (ranks, rolled) = Ranks::of(kept);
        assert_eq!((ranks.season, rolled.len()), (2, 0));
        assert_eq!(ranks.may_wear(1, Worn::Season(title)), Worn::Season(title));
        // A rating kept as of a season before the tables' (a close that
        // was not written whole, by a server from before 2026-12-06):
        // rolled into it as it is read, softly reset if it was played in
        // the season it was left in, and to be written down.
        let kept = Kept {
            ratings: vec![(1, wars, rating(3, 1120, 4)), (2, wars, rating(1, 1000, 5)), (3, wars, rating(2, 1000, 0))],
            titles: Vec::new(),
            closed: Some(2),
        };
        let (ranks, rolled) = Ranks::of(kept);
        assert_eq!(ranks.season, 3);
        assert_eq!(rolled.iter().map(|&(who, _, rating)| (who, rating.season, rating.sr, rating.games)).collect::<Vec<_>>(), [(2, 3, Some(860), 0), (3, 3, Some(1000), 0)]);
        assert_eq!(ranks.rating(2, wars).sr, Some(860));
        // Seasons closed and nobody rated since; and nothing kept at all,
        // which is the clock's season.
        let (ranks, _) = Ranks::of(Kept {
            closed: Some(3),
            ..Kept::default()
        });
        assert_eq!(ranks.season, 4);
        let (ranks, _) = Ranks::of(Kept::default());
        assert_eq!(ranks.season, rank::season_at(unix_now()).number);
    }

    /// What the tables say of ranks, for comparing before and after:
    /// every rating, every season's row, the seasons closed, and everyone's
    /// gems.
    #[derive(PartialEq, Debug)]
    struct Tables {
        ratings: Vec<(u64, Minigame, Rating)>,
        seasons: Vec<(i64, i16, i32, i16, i16, Option<i16>, i32)>,
        closed: Vec<i32>,
        gems: Vec<(i64, i64)>,
    }

    fn tables(db: &mut Client) -> Tables {
        let mut ratings = set_up(db).expect("the ranks' tables").ratings;
        ratings.sort_by_key(|&(who, game, _)| (who, rank::number(game)));
        Tables {
            ratings,
            seasons: db
                .query("SELECT player, game, season, sr, best, top, gems FROM rank_seasons ORDER BY season, game, player", &[])
                .expect("the seasons")
                .iter()
                .map(|row| (row.get(0), row.get(1), row.get(2), row.get(3), row.get(4), row.get(5), row.get(6)))
                .collect(),
            closed: db.query("SELECT season FROM rank_closed ORDER BY season", &[]).expect("the closed").iter().map(|row| row.get(0)).collect(),
            gems: db.query("SELECT id, gems FROM players ORDER BY id", &[]).expect("the accounts").iter().map(|row| (row.get(0), row.get(1))).collect(),
        }
    }

    /// The season the tables of `db` are in, closed as the server closes
    /// it, and everything about that checked against the tables: read as
    /// the server reads them as it starts; closed in memory; written;
    /// what is there compared with what was given; written again, which
    /// changes nothing; and read again as the next start would, which
    /// finds the season after, every rating of it and every title as
    /// given. The ranks as they are after it, and what the close gave.
    fn close_the_tables(db: &mut Client) -> (Ranks, Vec<Given>) {
        let snapshot = crate::accounts::set_up(db).expect("the accounts' tables");
        let social = Social::new(snapshot);
        let kept = set_up(db).expect("the ranks' tables");
        let titles_before = kept.titles.len();
        let (mut ranks, stale) = Ranks::of(kept);
        for (who, game, rating) in stale {
            write(db, &Job::Rating { who, game, rating }).expect("a rating rolled as it was read");
        }
        let before = tables(db);
        let closing = ranks.season;
        assert!(!before.closed.contains(&i32::from(closing)), "season {closing} is closed in the tables already");
        let given = close_season(&mut ranks, closing, &social);
        let mut rolled: Vec<(u64, Minigame, Rating)> = ranks.ratings.iter().map(|(&(who, game), &rating)| (who, game, rating)).collect();
        rolled.sort_by_key(|&(who, game, _)| (who, rank::number(game)));
        let job = Job::Close {
            season: closing,
            given: given.clone(),
            rolled: rolled.clone(),
        };
        write(db, &job).expect("the season's close");
        let after = tables(db);
        // The season is closed, and no other.
        let mut closed = before.closed.clone();
        closed.push(i32::from(closing));
        assert_eq!(after.closed, closed);
        // A row for each thing given, as given, and the rows there were.
        let mut seasons = before.seasons.clone();
        seasons.extend(given.iter().map(|one| {
            (one.who as i64, rank::number(one.game), i32::from(closing), one.sr as i16, one.best as i16, one.top.map(|top| top as i16), one.gems as i32)
        }));
        seasons.sort_by_key(|row| (row.2, row.1, row.0));
        assert_eq!(after.seasons, seasons);
        // Everyone's gems: what they had, and what each of their games
        // gave; nobody else's a gem different.
        for &(id, gems) in &before.gems {
            let more: i64 = given.iter().filter(|one| one.who as i64 == id).map(|one| i64::from(one.gems)).sum();
            assert_eq!(after.gems.iter().find(|&&(who, _)| who == id), Some(&(id, gems + more)), "{id}'s gems");
        }
        // Every rating is of the next season, as it is in memory.
        assert_eq!(after.ratings, rolled);
        assert!(after.ratings.iter().all(|(.., rating)| rating.season == closing + 1 && rating.games == 0));
        // Everyone with a game of the season played has a row for it, and
        // nobody else.
        for (who, game, rating) in &before.ratings {
            let has = given.iter().any(|one| one.who == *who && one.game == *game);
            assert_eq!(has, rating.season == closing && rating.games > 0 && rating.sr.is_some(), "{who} {game:?}");
        }
        // Written again, as a server stopped in the middle might: nothing
        // changes, and nobody has their gems twice.
        write(db, &job).expect("the season's close, again");
        assert_eq!(tables(db), after);
        // As the next start reads it: the season after, every rating as
        // it was left, and every title as it was given, to the field.
        let kept = set_up(db).expect("the ranks' tables");
        assert_eq!(kept.closed, Some(closing));
        assert_eq!(kept.titles.len(), titles_before + given.len());
        let (read, stale) = Ranks::of(kept);
        assert_eq!((read.season, stale.len()), (closing + 1, 0));
        assert_eq!(read.ratings, ranks.ratings);
        let sorted = |titles: &HashMap<u64, Vec<Title>>| {
            let mut all: Vec<(u64, Title)> = titles.iter().flat_map(|(who, titles)| titles.iter().map(|title| (*who, *title))).collect();
            all.sort_by_key(|&(who, title)| (who, title.season, rank::number(title.game)));
            all
        };
        assert_eq!(sorted(&read.titles), sorted(&ranks.titles));
        (ranks, given)
    }

    /// The scratch database `RT_TEST_DB` names (as `RT_DB` is written),
    /// which has to be called something ending in `_scratch`.
    fn scratch() -> Client {
        let url = std::env::var("RT_TEST_DB").expect("RT_TEST_DB: a scratch database");
        let mut db = crate::accounts::connect(&url).expect("the scratch database");
        let name: String = db.query_one("SELECT current_database()", &[]).expect("its name").get(0);
        assert!(name.ends_with("_scratch"), "{name} is not a scratch database: its name has to end in _scratch");
        db
    }

    /// A season's close against a real Postgres, from tables as the
    /// server's own are before the first is closed (2026-12-06: every
    /// rating of season 1, `rank_seasons` and `rank_closed` empty), made
    /// here: the three tables of ranks are dropped and made again, and
    /// six accounts called "Rank test ..." put in. `RT_TEST_DB`, a name
    /// ending in `_scratch`, as `accounts`' tests take.
    #[test]
    #[ignore = "needs a scratch Postgres: RT_TEST_DB"]
    fn the_database_closes_season_1_whole_and_once_from_tables_as_production_has_them() {
        let mut db = scratch();
        crate::accounts::set_up(&mut db).expect("the accounts' tables");
        db.batch_execute("DROP TABLE IF EXISTS ranks, rank_seasons, rank_closed; DELETE FROM players WHERE name LIKE 'Rank test %';")
            .expect("the tables emptied");
        set_up(&mut db).expect("the ranks' tables");
        let mut ids = Vec::new();
        for at in 1..=6i16 {
            let row = db
                .query_one(
                    "INSERT INTO players (name, look, coins, tag) VALUES ($1, 'boy', 1000, $2) RETURNING id",
                    &[&format!("Rank test {at}"), &(4000 + at)],
                )
                .expect("an account");
            ids.push(row.get::<_, i64>(0) as u64);
        }
        let who = |at: usize| ids[at - 1];
        // As `season_one` has them, by these accounts, written as the
        // server that is running wrote them: one statement a rating.
        let (ranks, _) = season_one();
        for (&(person, game), rating) in &ranks.ratings {
            let small = |n: Option<u16>| n.map(|n| n as i16);
            db.execute(
                "INSERT INTO ranks (player, game, season, mmr, sigma, sr, placements, games, best, guard, played, placed_ever) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
                &[
                    &(who(person as usize) as i64),
                    &rank::number(game),
                    &1i32,
                    &rating.mmr,
                    &rating.sigma,
                    &small(rating.sr),
                    &i16::from(rating.placing),
                    &(rating.games as i32),
                    &small(rating.best),
                    &i16::from(rating.guard),
                    &(rating.played as i64),
                    &rating.placed_ever,
                ],
            )
            .expect("a rating");
        }
        let before = tables(&mut db);
        assert_eq!((before.ratings.len(), before.seasons.len(), before.closed.len()), (8, 0, 0));
        assert!(before.ratings.iter().all(|(.., rating)| rating.season == 1));
        let (wars, knock_off) = (Minigame::BridgeWars, Minigame::KnockOff);
        let (closed, given) = close_the_tables(&mut db);
        assert_eq!((closed.season, given.len()), (2, 7));
        // The titles, by account: as the unit test of the close has them.
        let title = |game, tier, top| Title { season: 1, game, tier, top };
        assert_eq!(closed.titles[&who(1)], [title(wars, Tier::Grandmaster, Some(1)), title(knock_off, Tier::Master, Some(1))]);
        assert_eq!(closed.titles[&who(2)], [title(wars, Tier::Grandmaster, None), title(knock_off, Tier::Platinum, None)]);
        assert_eq!(closed.titles[&who(3)], [title(wars, Tier::Silver, None), title(knock_off, Tier::Bronze, None)]);
        assert_eq!(closed.titles.get(&who(4)), None);
        // The fifth 3rd on the board, under the second, who has too few
        // games for the Top 100 (2nd of the worthy until later on
        // 2026-12-06).
        assert_eq!(closed.titles[&who(5)], [title(wars, Tier::Grandmaster, Some(3))]);
        // Ten gems each to begin with, and what the season gave.
        let gems = |db: &mut Client, id: u64| db.query_one("SELECT gems FROM players WHERE id = $1", &[&(id as i64)]).expect("the account").get::<_, i64>(0);
        assert_eq!(gems(&mut db, who(1)), 10 + 150 + 150);
        assert_eq!(gems(&mut db, who(2)), 10 + i64::from(rank::gems_for(Tier::Grandmaster, None) + rank::gems_for(Tier::Diamond, None)));
        assert_eq!(gems(&mut db, who(4)), 10);
        // The SR in the table, softly reset.
        let sr = |db: &mut Client, id: u64, game: Minigame| {
            db.query_one("SELECT season, sr, games, best FROM ranks WHERE player = $1 AND game = $2", &[&(id as i64), &rank::number(game)])
                .map(|row| (row.get::<_, i32>(0), row.get::<_, Option<i16>>(1), row.get::<_, i32>(2), row.get::<_, Option<i16>>(3)))
                .expect("the rating")
        };
        assert_eq!(sr(&mut db, who(1), wars), (2, Some(1705), 0, Some(1705)));
        assert_eq!(sr(&mut db, who(5), wars), (2, Some(1510), 0, Some(1510)));
        assert_eq!(sr(&mut db, who(4), wars), (2, Some(600), 0, Some(600)));

        // Season 2: the sixth account plays a game and is deleted with the
        // close on its way to the database; the first plays one too. The
        // close goes through, with nothing for the account that is gone.
        let gone = who(6);
        let mut ranks = closed;
        let now = rank::season_ends(1) + 500;
        for player in [who(1), gone] {
            let played = Played {
                game: knock_off,
                ..four(&[player], [0, 1, 2, 3], Tier::Gold)
            };
            for (person, _) in rate(&mut ranks, &played, now) {
                let rating = ranks.rating(person, knock_off);
                write(&mut db, &Job::Rating { who: person, game: knock_off, rating }).expect("a rating");
            }
        }
        let social = Social::new(crate::accounts::set_up(&mut db).expect("the accounts"));
        let given = close_season(&mut ranks, 2, &social);
        assert_eq!(given.iter().map(|one| one.who).collect::<Vec<_>>(), [who(1), gone]);
        db.execute("DELETE FROM players WHERE id = $1", &[&(gone as i64)]).expect("an account deleted");
        let rolled: Vec<(u64, Minigame, Rating)> = ranks.ratings.iter().map(|(&(person, game), &rating)| (person, game, rating)).collect();
        write(&mut db, &Job::Close { season: 2, given, rolled }).expect("the second season's close");
        let after = tables(&mut db);
        assert_eq!(after.closed, [1, 2]);
        assert_eq!(after.seasons.iter().filter(|row| row.2 == 2).map(|row| row.0 as u64).collect::<Vec<_>>(), [who(1)]);
        assert!(after.ratings.iter().all(|&(player, _, rating)| player != gone && rating.season == 3));
        assert_eq!(after.ratings.len(), 8);
        // And as the next start reads it: season 3, the first with three
        // titles.
        let (read, stale) = Ranks::of(set_up(&mut db).expect("the ranks' tables"));
        assert_eq!((read.season, stale.len(), read.titles[&who(1)].len()), (3, 0, 3));
    }

    /// **Before a deploy that changes how a season closes: on a copy of
    /// the server's own database** (`RT_TEST_DB`, its name ending in
    /// `_scratch`). Whatever season the copy's tables are in is closed in
    /// the copy as the server will close it, and everything about that is
    /// checked ([`close_the_tables`]); what it gave is printed
    /// (`--nocapture`). Nothing is dropped; the copy is left with the
    /// season closed.
    #[test]
    #[ignore = "needs a copy of the database: RT_TEST_DB"]
    fn the_database_as_it_is_closes_its_season_whole_and_once() {
        let mut db = scratch();
        let (ranks, given) = close_the_tables(&mut db);
        println!("season {} closed in the copy: {} titles given, {} ratings rolled into season {}", ranks.season - 1, given.len(), ranks.ratings.len(), ranks.season);
        for one in &given {
            println!("  {} {:?}: ended on {} SR (best {}), Top {:?}, {} gems", one.who, one.game, one.sr, one.best, one.top, one.gems);
        }
    }
}
