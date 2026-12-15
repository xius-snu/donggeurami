//! Accounts: who each player is from one connection to the next, and what
//! they have (`MULTIPLAYER.md`, phase 2).
//!
//! With a database (`RT_DB`), a player is a row of `players`, found by the
//! device they play on (`devices`, which keeps only a hash of each device's
//! secret), and their coins change only in one transaction with a line of
//! `coin_changes` saying how much and why. The login (`login`) makes the row
//! the first time a device asks to play, and hands it a token naming the
//! account; the game server loads the row when the device connects with it.
//!
//! Without a database, for trying the server out, everyone is made up afresh
//! on connecting, with [`STARTING_BALANCE`] coins kept in memory.
//!
//! The database is only ever reached from a thread of its own ([`work`]): the
//! game's loop sends it what to do and picks up the answers as they come, so
//! that a slow query holds up nobody's walking.
//!
//! **Friends, and what goes with them** (`social`, since 2026-11-13): every
//! account has a tag, the number after its name (`players.tag`), and what it
//! has earned toward its level (`players.xp`); who is whose friend
//! (`friends`), who has asked whom (`friend_requests`) and what has been
//! written and not yet seen off (`messages`) each have a table. The game's
//! loop holds all of that in memory, read once as the server starts
//! ([`Snapshot`]), and goes by its own copy, so that nothing about friends
//! waits on a query; every change it makes is written here after the fact
//! ([`Keep`]), in the order it was made. That is right for the few thousand
//! accounts one server holds; with many more, friends would be asked of the
//! database as accounts are.
//!
//! **What an account owns** (`bag`, since 2026-11-21): its gems
//! (`players.gems`, ten to begin with) and its bag, what it owns of the
//! things there are and what of that stands on its plot of the town, which
//! is one JSON document (`players.bag`, as `bag::Kept` writes it; none until
//! the account first buys, sells or stands something, and then what
//! everyone begins with). An account is loaded with both; a purchase or a
//! sale changes the coins and the bag in one transaction, with its line of
//! `coin_changes` ([`Bank::deal`]); what only moves about the plot is
//! written after the fact ([`Bank::keep_bag`]).
//!
//! **The coins in piggy banks** (since later on 2026-11-27): those on an
//! account's plot are one document (`players.banked`, `bag::Banked`), and
//! whoever puts coins into one or takes them out, its owner or anyone else,
//! does so in one transaction that reads and writes that document as well
//! as their coins, with its line of `coin_changes` ([`Bank::piggy`]).

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use bevy::prelude::*;
use postgres::{Client, NoTls};
use roundtown_net::Minigame;
use roundtown_net::land::{Place, Sign};
use roundtown_net::rules::STARTING_BALANCE;
use roundtown_net::social::{TAG_FIRST, TAG_LAST};

/// The tables, made if they are not there yet. Run every time the server
/// starts: each statement leaves what is already there alone.
pub(crate) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS players (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    look TEXT NOT NULL,
    coins BIGINT NOT NULL CHECK (coins >= 0),
    created TIMESTAMPTZ NOT NULL DEFAULT now(),
    seen TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS devices (
    secret BYTEA PRIMARY KEY,
    player BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    created TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS devices_player ON devices (player);
CREATE TABLE IF NOT EXISTS coin_changes (
    id BIGSERIAL PRIMARY KEY,
    player BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    amount BIGINT NOT NULL,
    reason TEXT NOT NULL,
    game BIGINT,
    at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS coin_changes_player ON coin_changes (player);
ALTER TABLE players ADD COLUMN IF NOT EXISTS tag SMALLINT CHECK (tag BETWEEN 1000 AND 9999);
ALTER TABLE players ADD COLUMN IF NOT EXISTS xp BIGINT NOT NULL DEFAULT 0 CHECK (xp >= 0);
CREATE TABLE IF NOT EXISTS friends (
    a BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    b BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    since TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (a, b),
    CHECK (a < b)
);
CREATE INDEX IF NOT EXISTS friends_b ON friends (b);
CREATE TABLE IF NOT EXISTS friend_requests (
    sender BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    receiver BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (sender, receiver),
    CHECK (sender <> receiver)
);
CREATE INDEX IF NOT EXISTS friend_requests_receiver ON friend_requests (receiver);
CREATE TABLE IF NOT EXISTS messages (
    id BIGINT PRIMARY KEY,
    sender BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    receiver BIGINT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    body TEXT NOT NULL,
    at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS messages_receiver ON messages (receiver);
ALTER TABLE players ADD COLUMN IF NOT EXISTS gems BIGINT NOT NULL DEFAULT 10 CHECK (gems >= 0);
ALTER TABLE players ADD COLUMN IF NOT EXISTS bag TEXT;
ALTER TABLE players ADD COLUMN IF NOT EXISTS workings TEXT;
ALTER TABLE players ADD COLUMN IF NOT EXISTS banked TEXT;
ALTER TABLE players ADD COLUMN IF NOT EXISTS sign TEXT;
ALTER TABLE players ADD COLUMN IF NOT EXISTS place TEXT;
";

/// What is made once every account has its tag ([`give_tags`]): no two
/// accounts with both the same name, whatever its capitals, and the same
/// tag. The server's own copy of who is called what keeps to that
/// (`social`); this is what holds the login to it as well, and anything
/// that ever writes the table by hand.
pub(crate) const SCHEMA_AFTER: &str = "
CREATE UNIQUE INDEX IF NOT EXISTS players_name_tag ON players (lower(name), tag);
";

/// How many times a job is tried before it is given up, with the connection
/// made again between.
const TRIES: u32 = 3;

/// Sets accounts up, and gives back everything kept about who is whose
/// friend ([`Snapshot`]): nothing, without a database.
pub(crate) fn plugin(app: &mut App, db: Option<String>) -> Snapshot {
    let mut snapshot = Snapshot::default();
    let bank = match db {
        Some(url) => {
            match connect(&url).and_then(|mut db| set_up(&mut db)) {
                Ok(read) => snapshot = read,
                // Without the tables nothing can be kept: better to stop here,
                // and have systemd say so, than to take anyone's coins.
                Err(error) => panic!("could not set up the database: {error}"),
            }
            let (jobs, to_worker) = channel();
            let (from_worker, done) = channel();
            std::thread::Builder::new()
                .name("accounts".into())
                .spawn(move || work(&url, &to_worker, &from_worker))
                .expect("a thread for the database");
            info!("accounts are kept in the database");
            Bank::Database {
                jobs,
                done: std::sync::Mutex::new(done),
            }
        }
        None => {
            warn!("no RT_DB: everyone is made up afresh, and coins are kept in memory");
            Bank::Memory
        }
    };
    app.insert_resource(bank)
        .add_message::<Loaded>()
        .add_message::<Charged>()
        .add_message::<Credited>()
        .add_message::<Dealt>()
        .add_systems(PreUpdate, answers);
    snapshot
}

/// Makes the tables, gives every account that has none its tag, and reads
/// what is kept about friends: as the server starts, before anyone is let
/// in.
pub(crate) fn set_up(db: &mut Client) -> Result<Snapshot, postgres::Error> {
    db.batch_execute(SCHEMA)?;
    let given = give_tags(db)?;
    if given > 0 {
        info!("{given} accounts were given their tags");
    }
    db.batch_execute(SCHEMA_AFTER)?;
    // Every house that lay in a bag, paid back (`bag`, since 2026-12-06):
    // before anyone's land is read.
    crate::bag::settle_houses(db)?;
    let snapshot = Snapshot::read(db)?;
    info!(
        "{} accounts, {} friendships, {} requests and {} messages waiting, {} bags kept, {} signs changed",
        snapshot.people.len(),
        snapshot.friends.len(),
        snapshot.requests.len(),
        snapshot.letters.len(),
        snapshot.lands.len(),
        snapshot.signs.len()
    );
    Ok(snapshot)
}

/// Gives every account that has no tag one, at random, that nobody of its
/// name has: every account from before there were tags (2026-11-13), the
/// first time the server starts after. How many were given one.
fn give_tags(db: &mut Client) -> Result<usize, postgres::Error> {
    let without = db.query("SELECT id, lower(name) FROM players WHERE tag IS NULL ORDER BY id", &[])?;
    if without.is_empty() {
        return Ok(0);
    }
    let mut taken: HashMap<String, HashSet<u16>> = HashMap::new();
    for row in db.query("SELECT lower(name), tag FROM players WHERE tag IS NOT NULL", &[])? {
        let tag: i16 = row.get(1);
        taken.entry(row.get(0)).or_default().insert(tag as u16);
    }
    let mut transaction = db.transaction()?;
    for row in &without {
        let (id, name): (i64, String) = (row.get(0), row.get(1));
        let of_name = taken.entry(name).or_default();
        let tag = free_tag(of_name, &mut || fastrand::u16(TAG_FIRST..=TAG_LAST));
        of_name.insert(tag);
        transaction.execute("UPDATE players SET tag = $2 WHERE id = $1", &[&id, &(tag as i16)])?;
    }
    transaction.commit()?;
    Ok(without.len())
}

/// A tag that is not among `taken`, as `throw` throws them: a few throws,
/// and then the first free one from where the last landed. With all of
/// them taken, [`TAG_FIRST`], which nine thousand accounts of one name
/// have come to.
pub(crate) fn free_tag(taken: &HashSet<u16>, throw: &mut impl FnMut() -> u16) -> u16 {
    let mut tag = TAG_FIRST;
    for _ in 0..32 {
        tag = throw().clamp(TAG_FIRST, TAG_LAST);
        if !taken.contains(&tag) {
            return tag;
        }
    }
    let all = TAG_LAST - TAG_FIRST + 1;
    (0..all)
        .map(|step| TAG_FIRST + (tag - TAG_FIRST + step) % all)
        .find(|tag| !taken.contains(tag))
        .unwrap_or(TAG_FIRST)
}

/// Everything kept about who is whose friend, as it is read when the server
/// starts: every account's name, tag, what it has earned and when it was
/// last here; every pair of friends; every request not yet answered, oldest
/// first; and every message not yet seen off, oldest first.
#[derive(Default, Debug, Clone, PartialEq)]
pub(crate) struct Snapshot {
    pub people: Vec<Kept>,
    pub friends: Vec<(u64, u64)>,
    /// Who asked, and whom.
    pub requests: Vec<(u64, u64)>,
    pub letters: Vec<Letter>,
    /// Every account that has ever changed its bag, and so may have land
    /// with something standing on it: what the town's plots are filled
    /// with when their owners are not there (`rooms::Towns`, since
    /// 2026-11-23).
    pub lands: Vec<Land>,
    /// What the sign of every account that has changed its own says, by
    /// account: the word after its name that it chose (`players.place`,
    /// since later on 2026-12-06, its `land::Place::key`), or words of its
    /// own (`players.sign`, from the morning of that day: a new line
    /// between two lines; what is read of an account that has both). An
    /// account with neither has the sign every plot begins with, "land",
    /// and is not here, nor is one whose word is none there is. Whether or
    /// not it keeps a bag: a sign stands on the plot of whoever is in the
    /// town.
    pub signs: Vec<(u64, Sign)>,
}

/// One account's land as it is kept: who, what they go by and how they
/// look, their bag's own document (`players.bag`), what is at work among
/// what stands on it (`players.workings`, since 2026-11-27: none until
/// something is first put into something there or a light switched), and
/// the coins in its piggy banks (`players.banked`, since later that day:
/// none until some are first put in one).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Land {
    pub id: u64,
    pub name: String,
    pub look: String,
    pub bag: String,
    pub workings: Option<String>,
    pub banked: Option<String>,
}

/// One account, as far as its friends are concerned.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Kept {
    pub id: u64,
    pub name: String,
    pub tag: u16,
    pub xp: u32,
    /// When it was last here, in seconds since 1970.
    pub seen: u64,
}

/// One message kept for whoever it was written to.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Letter {
    pub id: u64,
    pub from: u64,
    pub to: u64,
    pub text: String,
}

impl Snapshot {
    fn read(db: &mut Client) -> Result<Self, postgres::Error> {
        // An account is the table's own number for it, read back just as
        // it is written wherever one is asked for (`id as i64`), whatever
        // its sign. The table counts accounts up from 1; a server run
        // without the login takes a device's own bytes for its account
        // (`players::who`), which is any number at all, and read as nothing
        // under nought, every such account past the middle was one account.
        let account = |n: i64| n as u64;
        let whole = |n: i64| n.max(0) as u64;
        let people = db
            .query(
                "SELECT id, name, tag, xp, extract(epoch FROM seen)::bigint FROM players ORDER BY id",
                &[],
            )?
            .iter()
            .map(|row| Kept {
                id: account(row.get(0)),
                name: row.get(1),
                tag: row.get::<_, Option<i16>>(2).map_or(0, |tag| tag as u16),
                xp: row.get::<_, i64>(3).clamp(0, i64::from(u32::MAX)) as u32,
                seen: whole(row.get(4)),
            })
            .collect();
        let pairs = |db: &mut Client, sql: &str| -> Result<Vec<(u64, u64)>, postgres::Error> {
            Ok(db
                .query(sql, &[])?
                .iter()
                .map(|row| (account(row.get(0)), account(row.get(1))))
                .collect())
        };
        let friends = pairs(db, "SELECT a, b FROM friends ORDER BY a, b")?;
        let requests = pairs(db, "SELECT sender, receiver FROM friend_requests ORDER BY at, sender, receiver")?;
        let letters = db
            .query("SELECT id, sender, receiver, body FROM messages ORDER BY id", &[])?
            .iter()
            .map(|row| Letter {
                id: whole(row.get(0)),
                from: account(row.get(1)),
                to: account(row.get(2)),
                text: row.get(3),
            })
            .collect();
        let lands = db
            .query("SELECT id, name, look, bag, workings, banked FROM players WHERE bag IS NOT NULL ORDER BY id", &[])?
            .iter()
            .map(|row| Land {
                id: account(row.get(0)),
                name: row.get(1),
                look: row.get(2),
                bag: row.get(3),
                workings: row.get(4),
                banked: row.get(5),
            })
            .collect();
        let signs = db
            .query("SELECT id, sign, place FROM players WHERE sign IS NOT NULL OR place IS NOT NULL ORDER BY id", &[])?
            .iter()
            .filter_map(|row| {
                let (words, place): (Option<String>, Option<String>) = (row.get(1), row.get(2));
                let sign = match (words, place) {
                    (Some(words), _) => Sign::Words(words),
                    (None, place) => Sign::Says(Place::from_key(&place?)?),
                };
                Some((account(row.get(0)), sign))
            })
            .collect();
        Ok(Self {
            people,
            friends,
            requests,
            letters,
            lands,
            signs,
        })
    }
}

/// Something about friends to be written down after the fact, the game's
/// loop having gone by its own copy already (`social`). Nothing comes back.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Keep {
    /// This account's tag, given it here rather than by the login.
    Tag { id: u64, tag: u16 },
    /// This account was here until now.
    Seen(u64),
    /// This account has earned this much more toward its level.
    Xp { id: u64, amount: u32 },
    /// These two are friends now, or no longer.
    Friends { a: u64, b: u64 },
    Unfriend { a: u64, b: u64 },
    /// `from` has asked `to` to be friends, or that is answered or taken
    /// back.
    Request { from: u64, to: u64 },
    Unrequest { from: u64, to: u64 },
    /// A message written, or seen off.
    Letter(Letter),
    Unletter(u64),
}

/// Where accounts are kept.
#[derive(Resource)]
pub(crate) enum Bank {
    /// Nowhere: made up on connecting, coins in memory.
    Memory,
    /// In the database, by way of its thread.
    Database {
        jobs: Sender<Job>,
        done: std::sync::Mutex<Receiver<Done>>,
    },
}

impl Bank {
    pub(crate) fn kept(&self) -> bool {
        matches!(self, Self::Database { .. })
    }

    /// Asks for the account `id`; the answer comes as [`Loaded`].
    pub(crate) fn load(&self, id: u64) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Load(id));
        }
    }

    /// Takes `amount` from the account `id` if it has that much, saying why:
    /// the fee for a game of `game`, to be seated in the one numbered `into`
    /// (by that game's own count), which the line saying why is kept with.
    /// The answer comes as [`Charged`], saying the same, so that whoever
    /// seats the payer is the game they paid for (since 2026-11-18, when
    /// House Builder stopped being the only game with a fee, and took every
    /// answer for its own).
    pub(crate) fn charge(&self, id: u64, amount: u32, why: &'static str, game: Minigame, into: Option<u32>) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Charge {
                id,
                amount,
                why,
                game,
                into,
            });
        }
    }

    /// Gives the account `id` `amount` more, saying why; the answer comes as
    /// [`Credited`].
    pub(crate) fn credit(&self, id: u64, amount: u32, why: &'static str, game: Option<u32>) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Credit {
                id,
                amount,
                why,
                game,
            });
        }
    }

    /// Takes `amount` from the account `id`, or as much of it as it has,
    /// never leaving it below nothing, saying why: what last place in a game
    /// loses (since 2026-12-06; Hajun: "the last place is -100 coin, but ur
    /// balance cannot become less than 0, so u can still play when u have 50
    /// coin, but if ur last place, ur balance would become 0"). Its line in
    /// `coin_changes` says what was taken. The answer comes as [`Credited`],
    /// as a credit's does, with what is left.
    pub(crate) fn lose(&self, id: u64, amount: u32, why: &'static str, game: Option<u32>) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Lose {
                id,
                amount,
                why,
                game,
            });
        }
    }

    /// Keeps the name and the look the account `id`'s owner chose
    /// (`Ask::Profile`), both checked already, and the tag that goes with
    /// the name, which `social` has seen is nobody else's of that name.
    /// Nothing comes back: the account carries them from its next load.
    pub(crate) fn profile(&self, id: u64, name: &str, look: &str, tag: u16) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Profile {
                id,
                name: name.to_string(),
                look: look.to_string(),
                tag,
            });
        }
    }

    /// Writes down something about friends that the game's loop has
    /// already gone by (`social`). Nothing comes back.
    pub(crate) fn keep(&self, keep: Keep) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Keep(keep));
        }
    }

    /// A purchase or a sale (`bag`): changes the account `id`'s coins by
    /// `amount` and its gems by `gems`, less than nothing for something
    /// bought, if that leaves neither less than nothing, and with them keeps
    /// its bag as it is after, `bag`, and, if the coins changed, a line
    /// saying `why`: all of it or none. (A thing sold for gems, since
    /// 2026-11-25, changes the gems alone, and no line is written: the
    /// lines are of coins.) The answer comes as [`Dealt`].
    pub(crate) fn deal(&self, id: u64, amount: i64, gems: i64, why: &'static str, bag: String) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Deal { id, amount, gems, why, bag });
        }
    }

    /// Keeps the account `id`'s bag as it is now, `bag`, the game's loop
    /// having gone by it already (`bag`): something stood on its plot,
    /// moved there or taken back. Nothing comes back.
    pub(crate) fn keep_bag(&self, id: u64, bag: String) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Bag { id, bag });
        }
    }

    /// Coins into a piggy bank or out of one (`bag`, since later on
    /// 2026-11-27): `into` coins of the account `id`'s into the piggy bank
    /// standing under `bank` on the plot of the account `owner`, or, less
    /// than none, out of it into `id`'s; if that leaves neither `id`'s coins
    /// nor the piggy bank's less than nothing, nor the piggy bank's more
    /// than the most (`bag::PIGGY_MOST`), with a line saying `why`: all of
    /// it or none, the piggy bank's coins read and written in the same
    /// transaction (`players.banked`), so that two people's at once are
    /// both counted. The answer comes as [`Dealt`], with what is in the
    /// piggy bank after.
    pub(crate) fn piggy(&self, id: u64, owner: u64, bank: u32, into: i64, why: &'static str) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Piggy { id, owner, bank, into, why });
        }
    }

    /// Keeps what is at work on the plot of the account `owner` as it is
    /// now, `workings` (`bag`, since 2026-11-27), and with it, if it is
    /// given, the bag of the account `bag.0` as it is now, `bag.1`: whoever
    /// put something into one of its things or took something out, its
    /// owner or anyone else, in one transaction, so that nothing is ever
    /// in both or in neither. The game's loop has gone by it already.
    /// Nothing comes back.
    pub(crate) fn keep_workings(&self, owner: u64, workings: String, bag: Option<(u64, String)>) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Workings { owner, workings, bag });
        }
    }

    /// Keeps what the sign on the account `id`'s plot says, `sign`: the word
    /// after its name that it chose (`players.place`, since later on
    /// 2026-12-06; nothing for "land", as every sign begins), or words of
    /// its own, checked already (`roundtown_net::land::sign`; `players.sign`,
    /// from that morning), either one the other's going. The game's loop
    /// has gone by it already (`rooms::Towns`), and reads it again only as
    /// the server next starts. Nothing comes back.
    pub(crate) fn keep_sign(&self, id: u64, sign: Sign) {
        if let Self::Database { jobs, .. } = self {
            let _ = jobs.send(Job::Sign { id, sign });
        }
    }
}

/// One player's account.
#[derive(Clone, Debug)]
pub(crate) struct Record {
    pub name: String,
    pub look: String,
    pub coins: u32,
    /// The number after its name, if it has been given one.
    pub tag: Option<u16>,
    /// What it has earned toward its level.
    pub xp: u32,
    /// Its gems, and its bag as it is kept (`bag::Kept`): since 2026-12-15
    /// what it began with as it is made; none, of an account made before
    /// that has not changed it since, which has what everyone began with
    /// then (`bag::read`).
    pub gems: u32,
    pub bag: Option<String>,
}

impl Record {
    /// Someone new, not kept anywhere.
    pub(crate) fn made_up() -> Self {
        Self {
            name: crate::players::new_name(),
            look: roundtown_net::PLAYER_LOOK.into(),
            coins: STARTING_BALANCE,
            tag: None,
            xp: 0,
            gems: roundtown_net::bag::GEMS,
            bag: Some(crate::bag::kept(&roundtown_net::bag::Bag::new(), &roundtown_net::bag::Paints::default())),
        }
    }
}

/// The account asked for: `None` if there is none, deleted, say.
#[derive(Message)]
pub(crate) struct Loaded {
    pub id: u64,
    pub record: Option<Record>,
}

/// What the account was left with, or `None` if it had not got the coins;
/// and what the charge was for, as it was asked ([`Bank::charge`]): the fee
/// of a game of `game`, to be seated in the one numbered `into`. Each game
/// that takes a fee seats only those whose answers are its own.
#[derive(Message)]
pub(crate) struct Charged {
    pub id: u64,
    pub left: Option<u32>,
    pub game: Minigame,
    pub into: Option<u32>,
}

/// What the account has now, or `None` if nothing could be given it: there is
/// no such account any more, say.
#[derive(Message)]
pub(crate) struct Credited {
    pub id: u64,
    pub left: Option<u32>,
}

/// What a purchase or a sale left the account with ([`Bank::deal`]), its
/// bag kept as it is after; or `None` if nothing was changed: it had not
/// the coins, or there is no such account any more. Coins into a piggy bank
/// or out of one ([`Bank::piggy`]) are answered the same way, with how many
/// are in the piggy bank after (`bank`).
#[derive(Message)]
pub(crate) struct Dealt {
    pub id: u64,
    pub left: Option<u32>,
    pub bank: Option<u32>,
}

pub(crate) enum Job {
    Load(u64),
    Charge {
        id: u64,
        amount: u32,
        why: &'static str,
        game: Minigame,
        into: Option<u32>,
    },
    Credit {
        id: u64,
        amount: u32,
        why: &'static str,
        game: Option<u32>,
    },
    Lose {
        id: u64,
        amount: u32,
        why: &'static str,
        game: Option<u32>,
    },
    Profile {
        id: u64,
        name: String,
        look: String,
        tag: u16,
    },
    Keep(Keep),
    Deal {
        id: u64,
        amount: i64,
        gems: i64,
        why: &'static str,
        bag: String,
    },
    Bag {
        id: u64,
        bag: String,
    },
    Workings {
        owner: u64,
        workings: String,
        bag: Option<(u64, String)>,
    },
    Piggy {
        id: u64,
        owner: u64,
        bank: u32,
        into: i64,
        why: &'static str,
    },
    Sign {
        id: u64,
        sign: Sign,
    },
}

pub(crate) enum Done {
    Loaded(Loaded),
    Charged(Charged),
    Credited(Credited),
    Dealt(Dealt),
}

/// Passes on what the database's thread has answered.
pub(crate) fn answers(
    bank: Res<Bank>,
    mut loaded: MessageWriter<Loaded>,
    mut charged: MessageWriter<Charged>,
    mut credited: MessageWriter<Credited>,
    mut dealt: MessageWriter<Dealt>,
) {
    let Bank::Database { done, .. } = &*bank else {
        return;
    };
    let Ok(done) = done.lock() else {
        return;
    };
    while let Ok(answer) = done.try_recv() {
        match answer {
            Done::Loaded(answer) => {
                loaded.write(answer);
            }
            Done::Charged(answer) => {
                charged.write(answer);
            }
            Done::Credited(answer) => {
                credited.write(answer);
            }
            Done::Dealt(answer) => {
                dealt.write(answer);
            }
        }
    }
}

pub(crate) fn connect(url: &str) -> Result<Client, postgres::Error> {
    Client::connect(url, NoTls)
}

/// The database's thread: does each job as it comes, connecting again
/// whenever the connection has gone.
fn work(url: &str, jobs: &Receiver<Job>, done: &Sender<Done>) {
    let mut db: Option<Client> = None;
    for job in jobs {
        let mut answer = None;
        let mut finished = false;
        for _ in 0..TRIES {
            if db.is_none() {
                match connect(url) {
                    Ok(client) => db = Some(client),
                    Err(error) => {
                        error!("could not reach the database: {error}");
                        std::thread::sleep(Duration::from_millis(500));
                        continue;
                    }
                }
            }
            let Some(client) = db.as_mut() else {
                continue;
            };
            match run(client, &job) {
                Ok(result) => {
                    answer = result;
                    finished = true;
                    break;
                }
                Err(error) => {
                    error!("the database: {error}");
                    if client.is_closed() {
                        db = None;
                    } else {
                        break;
                    }
                }
            }
        }
        // Given up: nothing loaded, nothing taken, nothing given and nothing
        // kept.
        if !finished {
            answer = match job {
                Job::Load(id) => Some(Done::Loaded(Loaded { id, record: None })),
                Job::Charge { id, game, into, .. } => Some(Done::Charged(Charged {
                    id,
                    left: None,
                    game,
                    into,
                })),
                Job::Credit { id, .. } | Job::Lose { id, .. } => Some(Done::Credited(Credited { id, left: None })),
                Job::Profile { id, name, .. } => {
                    error!("could not keep {id}'s name, {name}");
                    None
                }
                Job::Keep(keep) => {
                    // The game's loop has gone by it already: it holds until
                    // the server starts again, and reads what was kept.
                    error!("could not keep {keep:?}");
                    None
                }
                Job::Deal { id, .. } | Job::Piggy { id, .. } => Some(Done::Dealt(Dealt { id, left: None, bank: None })),
                Job::Bag { id, .. } => {
                    // As with friends: the game's loop holds it until the
                    // account is next loaded, and its next change is kept
                    // whole.
                    error!("could not keep {id}'s bag");
                    None
                }
                Job::Workings { owner, bag, .. } => {
                    // The same: the game's loop holds both until the server
                    // starts again, and the next change is kept whole.
                    error!("could not keep what works on {owner}'s plot, nor {:?}'s bag with it", bag.map(|(id, _)| id));
                    None
                }
                Job::Sign { id, .. } => {
                    // The same: the game's loop holds it until the server
                    // starts again, and then the sign says what was last
                    // kept.
                    error!("could not keep what {id}'s sign says");
                    None
                }
            };
        }
        if let Some(answer) = answer
            && done.send(answer).is_err()
        {
            return;
        }
    }
}

/// Does `job`: what it answers, if it answers at all.
fn run(db: &mut Client, job: &Job) -> Result<Option<Done>, postgres::Error> {
    match *job {
        Job::Load(id) => {
            let row = db.query_opt(
                "UPDATE players SET seen = now() WHERE id = $1 RETURNING name, look, coins, tag, xp, gems, bag",
                &[&(id as i64)],
            )?;
            Ok(Some(Done::Loaded(Loaded {
                id,
                record: row.map(|row| Record {
                    name: row.get(0),
                    look: row.get(1),
                    coins: row.get::<_, i64>(2).clamp(0, i64::from(u32::MAX)) as u32,
                    tag: row.get::<_, Option<i16>>(3).map(|tag| tag as u16),
                    xp: row.get::<_, i64>(4).clamp(0, i64::from(u32::MAX)) as u32,
                    gems: row.get::<_, i64>(5).clamp(0, i64::from(u32::MAX)) as u32,
                    bag: row.get(6),
                }),
            })))
        }
        Job::Profile {
            id,
            ref name,
            ref look,
            tag,
        } => {
            db.execute(
                "UPDATE players SET name = $2, look = $3, tag = $4 WHERE id = $1",
                &[&(id as i64), name, look, &(tag as i16)],
            )?;
            Ok(None)
        }
        Job::Keep(ref keep) => {
            keep_it(db, keep)?;
            Ok(None)
        }
        Job::Deal {
            id,
            amount,
            gems,
            why,
            ref bag,
        } => {
            // The coins, the gems, the bag and the line saying why change
            // together, or not at all; and neither the coins nor the gems
            // below nothing.
            let mut transaction = db.transaction()?;
            let left = transaction.query_opt(
                "UPDATE players SET coins = coins + $2, gems = gems + $4, bag = $3 WHERE id = $1 AND coins + $2 >= 0 AND gems + $4 >= 0 RETURNING coins",
                &[&(id as i64), &amount, bag, &gems],
            )?;
            let Some(left) = left else {
                return Ok(Some(Done::Dealt(Dealt { id, left: None, bank: None })));
            };
            if amount != 0 {
                transaction.execute(
                    "INSERT INTO coin_changes (player, amount, reason) VALUES ($1, $2, $3)",
                    &[&(id as i64), &amount, &why],
                )?;
            }
            transaction.commit()?;
            Ok(Some(Done::Dealt(Dealt {
                id,
                left: Some(left.get::<_, i64>(0).clamp(0, i64::from(u32::MAX)) as u32),
                bank: None,
            })))
        }
        Job::Piggy { id, owner, bank, into, why } => {
            // The piggy bank's coins, read and locked; whoever's coins with
            // them; and the line saying why: together or not at all.
            let refused = Ok(Some(Done::Dealt(Dealt { id, left: None, bank: None })));
            let mut transaction = db.transaction()?;
            let Some(row) = transaction.query_opt("SELECT banked FROM players WHERE id = $1 FOR UPDATE", &[&(owner as i64)])? else {
                return refused;
            };
            let mut banked = row
                .get::<_, Option<String>>(0)
                .and_then(|kept| serde_json::from_str::<roundtown_net::bag::Banked>(&kept).ok())
                .unwrap_or_default();
            let now = i64::from(banked.of(bank)) + into;
            if !(0..=i64::from(roundtown_net::bag::PIGGY_MOST)).contains(&now) {
                return refused;
            }
            let left = transaction.query_opt(
                "UPDATE players SET coins = coins - $2 WHERE id = $1 AND coins - $2 >= 0 RETURNING coins",
                &[&(id as i64), &into],
            )?;
            let Some(left) = left else {
                return refused;
            };
            banked.set(bank, now as u32);
            let kept = serde_json::to_string(&banked).unwrap_or_default();
            transaction.execute("UPDATE players SET banked = $2 WHERE id = $1", &[&(owner as i64), &kept])?;
            transaction.execute(
                "INSERT INTO coin_changes (player, amount, reason) VALUES ($1, $2, $3)",
                &[&(id as i64), &-into, &why],
            )?;
            transaction.commit()?;
            Ok(Some(Done::Dealt(Dealt {
                id,
                left: Some(left.get::<_, i64>(0).clamp(0, i64::from(u32::MAX)) as u32),
                bank: Some(now as u32),
            })))
        }
        Job::Bag { id, ref bag } => {
            db.execute("UPDATE players SET bag = $2 WHERE id = $1", &[&(id as i64), bag])?;
            Ok(None)
        }
        Job::Sign { id, ref sign } => {
            match sign {
                Sign::Says(place) => {
                    let place = (*place != Place::Land).then(|| place.key());
                    db.execute("UPDATE players SET place = $2, sign = NULL WHERE id = $1", &[&(id as i64), &place])?;
                }
                Sign::Words(words) => {
                    db.execute("UPDATE players SET sign = $2, place = NULL WHERE id = $1", &[&(id as i64), words])?;
                }
            }
            Ok(None)
        }
        Job::Workings {
            owner,
            ref workings,
            ref bag,
        } => {
            // What works on the plot and the bag of whoever put something in
            // or took it out, together or not at all.
            let mut transaction = db.transaction()?;
            transaction.execute("UPDATE players SET workings = $2 WHERE id = $1", &[&(owner as i64), workings])?;
            if let Some((id, bag)) = bag {
                transaction.execute("UPDATE players SET bag = $2 WHERE id = $1", &[&(*id as i64), bag])?;
            }
            transaction.commit()?;
            Ok(None)
        }
        Job::Charge {
            id,
            amount,
            why,
            game,
            into,
        } => {
            // The coins and the line saying why change together, or not at
            // all; and never below nothing.
            let mut transaction = db.transaction()?;
            let left = transaction.query_opt(
                "UPDATE players SET coins = coins - $2 WHERE id = $1 AND coins >= $2 RETURNING coins",
                &[&(id as i64), &i64::from(amount)],
            )?;
            let Some(left) = left else {
                return Ok(Some(Done::Charged(Charged {
                    id,
                    left: None,
                    game,
                    into,
                })));
            };
            transaction.execute(
                "INSERT INTO coin_changes (player, amount, reason, game) VALUES ($1, $2, $3, $4)",
                &[
                    &(id as i64),
                    &-i64::from(amount),
                    &why,
                    &into.map(i64::from),
                ],
            )?;
            transaction.commit()?;
            Ok(Some(Done::Charged(Charged {
                id,
                left: Some(left.get::<_, i64>(0).clamp(0, i64::from(u32::MAX)) as u32),
                game,
                into,
            })))
        }
        Job::Credit {
            id,
            amount,
            why,
            game,
        } => {
            // The coins and the line saying why change together, or not at
            // all.
            let mut transaction = db.transaction()?;
            let now = transaction.query_opt(
                "UPDATE players SET coins = coins + $2 WHERE id = $1 RETURNING coins",
                &[&(id as i64), &i64::from(amount)],
            )?;
            let Some(now) = now else {
                return Ok(Some(Done::Credited(Credited { id, left: None })));
            };
            transaction.execute(
                "INSERT INTO coin_changes (player, amount, reason, game) VALUES ($1, $2, $3, $4)",
                &[&(id as i64), &i64::from(amount), &why, &game.map(i64::from)],
            )?;
            transaction.commit()?;
            Ok(Some(Done::Credited(Credited {
                id,
                left: Some(now.get::<_, i64>(0).clamp(0, i64::from(u32::MAX)) as u32),
            })))
        }
        Job::Lose {
            id,
            amount,
            why,
            game,
        } => {
            // As much of it as there is: the row held while it is read and
            // written, the coins and the line saying how many went changing
            // together, and no line where none went.
            let mut transaction = db.transaction()?;
            let had = transaction.query_opt("SELECT coins FROM players WHERE id = $1 FOR UPDATE", &[&(id as i64)])?;
            let Some(had) = had else {
                return Ok(Some(Done::Credited(Credited { id, left: None })));
            };
            let had: i64 = had.get(0);
            let taken = i64::from(amount).min(had).max(0);
            let left = had - taken;
            if taken > 0 {
                transaction.execute("UPDATE players SET coins = $2 WHERE id = $1", &[&(id as i64), &left])?;
                transaction.execute(
                    "INSERT INTO coin_changes (player, amount, reason, game) VALUES ($1, $2, $3, $4)",
                    &[&(id as i64), &-taken, &why, &game.map(i64::from)],
                )?;
            }
            transaction.commit()?;
            Ok(Some(Done::Credited(Credited {
                id,
                left: Some(left.clamp(0, i64::from(u32::MAX)) as u32),
            })))
        }
    }
}

/// Writes `keep` down. Each can be written twice and leave what once would;
/// and what names an account that has been deleted meanwhile is left
/// unwritten, rather than refused by the table it would go in.
pub(crate) fn keep_it(db: &mut Client, keep: &Keep) -> Result<(), postgres::Error> {
    let row = |id: u64| id as i64;
    // Two friends as the table has them, the lesser first as the table
    // counts (`a < b`), which is by the numbers it holds.
    let pair = |a: u64, b: u64| (row(a).min(row(b)), row(a).max(row(b)));
    const BOTH_THERE: &str = "EXISTS (SELECT 1 FROM players WHERE id = $1) AND EXISTS (SELECT 1 FROM players WHERE id = $2)";
    match *keep {
        Keep::Tag { id, tag } => {
            db.execute("UPDATE players SET tag = $2 WHERE id = $1", &[&row(id), &(tag as i16)])?;
        }
        Keep::Seen(id) => {
            db.execute("UPDATE players SET seen = now() WHERE id = $1", &[&row(id)])?;
        }
        Keep::Xp { id, amount } => {
            db.execute("UPDATE players SET xp = xp + $2 WHERE id = $1", &[&row(id), &i64::from(amount)])?;
        }
        Keep::Friends { a, b } => {
            let (a, b) = pair(a, b);
            db.execute(
                &format!("INSERT INTO friends (a, b) SELECT $1::bigint, $2::bigint WHERE {BOTH_THERE} ON CONFLICT DO NOTHING"),
                &[&a, &b],
            )?;
        }
        Keep::Unfriend { a, b } => {
            let (a, b) = pair(a, b);
            db.execute("DELETE FROM friends WHERE a = $1 AND b = $2", &[&a, &b])?;
        }
        Keep::Request { from, to } => {
            db.execute(
                &format!("INSERT INTO friend_requests (sender, receiver) SELECT $1::bigint, $2::bigint WHERE {BOTH_THERE} ON CONFLICT DO NOTHING"),
                &[&row(from), &row(to)],
            )?;
        }
        Keep::Unrequest { from, to } => {
            db.execute("DELETE FROM friend_requests WHERE sender = $1 AND receiver = $2", &[&row(from), &row(to)])?;
        }
        Keep::Letter(ref letter) => {
            db.execute(
                &format!("INSERT INTO messages (sender, receiver, id, body) SELECT $1::bigint, $2::bigint, $3::bigint, $4::text WHERE {BOTH_THERE} ON CONFLICT DO NOTHING"),
                &[&row(letter.from), &row(letter.to), &row(letter.id), &letter.text],
            )?;
        }
        Keep::Unletter(id) => {
            db.execute("DELETE FROM messages WHERE id = $1", &[&row(id)])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_free_tag_is_one_nobody_of_the_name_has() {
        // Nobody of the name: whatever is thrown.
        let none = HashSet::new();
        assert_eq!(free_tag(&none, &mut || 4321), 4321);
        // Thrown one that is taken, again and again: the next free one on
        // from it, round past the last to the first.
        let taken: HashSet<u16> = [4321, 4322, TAG_LAST].into();
        assert_eq!(free_tag(&taken, &mut || 4321), 4323);
        assert_eq!(free_tag(&taken, &mut || TAG_LAST), TAG_FIRST);
        // A throw outside the tags there are is brought inside them.
        assert_eq!(free_tag(&none, &mut || 12), TAG_FIRST);
        // All but one taken: that one, wherever the throws land.
        let mut nearly: HashSet<u16> = (TAG_FIRST..=TAG_LAST).collect();
        nearly.remove(&7777);
        assert_eq!(free_tag(&nearly, &mut || 1000), 7777);
        // Thrown fairly, every tag given is free and in range.
        let mut given = HashSet::new();
        for _ in 0..500 {
            let tag = free_tag(&given, &mut || fastrand::u16(TAG_FIRST..=TAG_LAST));
            assert!((TAG_FIRST..=TAG_LAST).contains(&tag));
            assert!(given.insert(tag), "{tag} was given twice");
        }
    }

    /// The database a test is to be run on, which has to be called something
    /// ending in `_scratch`: these tests drop tables and change accounts, and
    /// must never be pointed at the server's own.
    fn scratch(url: &str) -> Client {
        let mut db = connect(url).expect("the scratch database");
        let name: String = db.query_one("SELECT current_database()", &[]).expect("its name").get(0);
        assert!(name.ends_with("_scratch"), "{name} is not a scratch database: its name has to end in _scratch");
        db
    }

    /// Everything this writes and reads, against a real Postgres: an empty
    /// database nobody else is using, its name ending in `_scratch`, named
    /// by `RT_TEST_DB` (as `RT_DB` is written), which this empties, fills
    /// and leaves filled. Run on the server's own machine before a deploy
    /// that changes the tables:
    /// `RT_TEST_DB="host=/var/run/postgresql user=... dbname=..._scratch" <test binary> --ignored the_database`.
    #[test]
    #[ignore = "needs a scratch Postgres: RT_TEST_DB"]
    fn the_database_keeps_tags_friends_requests_and_messages() {
        let url = std::env::var("RT_TEST_DB").expect("RT_TEST_DB: a scratch database");
        let mut db = scratch(&url);
        // As it was before tags: the tables of 2026-11-12, with accounts in
        // them, two of one name.
        db.batch_execute(
            "DROP TABLE IF EXISTS messages, friend_requests, friends, coin_changes, devices, players CASCADE;
             CREATE TABLE players (
                 id BIGSERIAL PRIMARY KEY, name TEXT NOT NULL, look TEXT NOT NULL,
                 coins BIGINT NOT NULL CHECK (coins >= 0),
                 created TIMESTAMPTZ NOT NULL DEFAULT now(), seen TIMESTAMPTZ NOT NULL DEFAULT now());
             INSERT INTO players (name, look, coins) VALUES
                 ('Mochi 482', 'blue', 1000), ('mochi 482', 'girl', 900), ('Hajooon', 'boy', 1325), ('Bobby', 'boy', 5);",
        )
        .expect("the old tables");
        // Starting up gives every account its tag, no two of one name the
        // same, and reads nobody's friends.
        let first = set_up(&mut db).expect("set up");
        assert_eq!(first.people.len(), 4);
        assert!(first.people.iter().all(|person| (TAG_FIRST..=TAG_LAST).contains(&person.tag)), "{first:?}");
        assert_ne!(first.people[0].tag, first.people[1].tag, "two Mochi 482s");
        assert!(first.friends.is_empty() && first.requests.is_empty() && first.letters.is_empty());
        let (a, b, c, d) = (first.people[0].id, first.people[1].id, first.people[2].id, first.people[3].id);
        // Starting again changes nothing.
        assert_eq!(set_up(&mut db).expect("set up again"), first);
        // The table itself will not have two of one name and tag, whatever
        // their capitals.
        let same = db.execute(
            "UPDATE players SET name = 'MOCHI 482', tag = $2 WHERE id = $1",
            &[&(b as i64), &(first.people[0].tag as i16)],
        );
        assert!(same.is_err(), "two accounts with one name and tag");
        // Everything `social` asks to be kept.
        let done = |db: &mut Client, job: Job| run(db, &job).expect("a job");
        done(&mut db, Job::Profile { id: c, name: "Hajun".into(), look: "girl".into(), tag: 4242 });
        for keep in [
            Keep::Tag { id: d, tag: 1234 },
            Keep::Xp { id: c, amount: 70 },
            Keep::Xp { id: c, amount: 50 },
            Keep::Friends { a: c, b: a },
            Keep::Friends { a, b: c },
            Keep::Friends { a: b, b: d },
            Keep::Unfriend { a: d, b },
            Keep::Request { from: d, to: c },
            Keep::Request { from: d, to: c },
            Keep::Request { from: b, to: c },
            Keep::Unrequest { from: b, to: c },
            Keep::Letter(Letter { id: 11, from: a, to: c, text: "play at 9?".into() }),
            Keep::Letter(Letter { id: 12, from: a, to: c, text: "ok".into() }),
            Keep::Unletter(11),
            Keep::Seen(a),
            // About an account that is not there: left unwritten, no error.
            Keep::Friends { a, b: 999_999 },
            Keep::Request { from: 999_999, to: a },
            Keep::Letter(Letter { id: 13, from: a, to: 999_999, text: "hello?".into() }),
        ] {
            keep_it(&mut db, &keep).unwrap_or_else(|error| panic!("{keep:?}: {error}"));
        }
        let kept = Snapshot::read(&mut db).expect("read back");
        let person = |id: u64| kept.people.iter().find(|person| person.id == id).expect("an account");
        assert_eq!((person(c).name.as_str(), person(c).tag, person(c).xp), ("Hajun", 4242, 120));
        assert_eq!(person(d).tag, 1234);
        assert!(person(a).seen > 1_700_000_000, "seen is seconds since 1970: {}", person(a).seen);
        assert_eq!(kept.friends, vec![(a.min(c), a.max(c))]);
        assert_eq!(kept.requests, vec![(d, c)]);
        assert_eq!(kept.letters, vec![Letter { id: 12, from: a, to: c, text: "ok".into() }]);
        // An account loads with its tag and what it has earned.
        let Some(Done::Loaded(loaded)) = done(&mut db, Job::Load(c)) else {
            panic!("no answer to a load");
        };
        let record = loaded.record.expect("the account");
        assert_eq!((record.name.as_str(), record.look.as_str(), record.coins, record.tag, record.xp), ("Hajun", "girl", 1325, Some(4242), 120));
        // An account from before there were bags has ten gems and has kept
        // no bag, which is what everyone begins with (`bag`).
        assert_eq!((record.gems, record.bag.as_deref()), (10, None));
        // A purchase takes its price and keeps the bag as it is after,
        // with a line saying why; one there are not the coins for changes
        // nothing; a sale gives; and what only moves about the plot is
        // kept by itself.
        let dealt = |db: &mut Client, amount: i64, why: &'static str, bag: &str| match done(db, Job::Deal { id: c, amount, gems: 0, why, bag: bag.into() }) {
            Some(Done::Dealt(dealt)) => dealt.left,
            _ => panic!("no answer to a deal"),
        };
        let mut bag = roundtown_net::bag::Bag::new();
        let left = bag.buy("singlebed", 1325).expect("a bed");
        assert_eq!(dealt(&mut db, -150, "bought a thing", &crate::bag::kept(&bag, &Default::default())), Some(left));
        assert_eq!(dealt(&mut db, -5_000, "bought a thing", "{}"), None);
        let after = bag.sell("streetlamp", left).expect("the lamp sold");
        assert_eq!(dealt(&mut db, 1_250, "sold a thing", &crate::bag::kept(&bag, &Default::default())), Some(after));
        bag.put(1, "singlebed", roundtown_net::At::Ground { x: 1.5, y: 0.0, z: -2.25, yaw: 0.785 }).expect("the bed stood");
        done(&mut db, Job::Bag { id: c, bag: crate::bag::kept(&bag, &Default::default()) });
        let Some(Done::Loaded(loaded)) = done(&mut db, Job::Load(c)) else {
            panic!("no answer to a load");
        };
        let record = loaded.record.expect("the account");
        assert_eq!((record.coins, record.gems), (2_425, 10));
        assert_eq!(crate::bag::Holds::of(&record).bag, bag);
        let lines: Vec<(i64, String)> = db
            .query("SELECT amount, reason FROM coin_changes WHERE player = $1 ORDER BY id", &[&(c as i64)])
            .expect("the lines")
            .iter()
            .map(|row| (row.get(0), row.get(1)))
            .collect();
        assert_eq!(lines, vec![(-150, "bought a thing".to_string()), (1_250, "sold a thing".to_string())]);
        // A thing sold for gems (since 2026-11-25): the gems change and the
        // coins do not, and no line is written; more gems than there are
        // changes nothing.
        let gem_deal = |db: &mut Client, gems: i64| match done(db, Job::Deal { id: c, amount: 0, gems, why: "bought a thing", bag: "{}".into() }) {
            Some(Done::Dealt(dealt)) => dealt.left,
            _ => panic!("no answer to a deal"),
        };
        assert_eq!(gem_deal(&mut db, -50), None);
        assert_eq!(gem_deal(&mut db, -8), Some(2_425));
        assert_eq!(gem_deal(&mut db, 4), Some(2_425));
        let row = db.query_one("SELECT coins, gems FROM players WHERE id = $1", &[&(c as i64)]).expect("the account");
        assert_eq!((row.get::<_, i64>(0), row.get::<_, i64>(1)), (2_425, 6));
        let count: i64 = db.query_one("SELECT count(*) FROM coin_changes WHERE player = $1", &[&(c as i64)]).expect("the lines").get(0);
        assert_eq!(count, 2);
        // Coins into a piggy bank on c's plot and out of it (since later on
        // 2026-11-27), by c and by b: whoever's coins and the piggy bank's
        // together, each with its line, and none of it where either would go
        // under nothing; for an owner who is not there, nothing.
        let coins_of = |db: &mut Client, id: u64| -> i64 { db.query_one("SELECT coins FROM players WHERE id = $1", &[&(id as i64)]).expect("the account").get(0) };
        let banked_of = |db: &mut Client| -> Option<String> { db.query_one("SELECT banked FROM players WHERE id = $1", &[&(c as i64)]).expect("the account").get(0) };
        let piggy = |db: &mut Client, id: u64, owner: u64, into: i64| {
            let why = if into > 0 { "put coins in a piggy bank" } else { "took coins out of a piggy bank" };
            match done(db, Job::Piggy { id, owner, bank: 3, into, why }) {
                Some(Done::Dealt(dealt)) => (dealt.left, dealt.bank),
                _ => panic!("no answer to a piggy bank"),
            }
        };
        let b_had = coins_of(&mut db, b);
        assert!(b_had >= 100, "b has {b_had}");
        assert_eq!(banked_of(&mut db), None);
        assert_eq!(piggy(&mut db, b, c, 100), (Some((b_had - 100) as u32), Some(100)));
        assert_eq!(piggy(&mut db, c, c, 25), (Some(2_400), Some(125)));
        assert_eq!(banked_of(&mut db).as_deref(), Some("[[3,125]]"));
        let lands = Snapshot::read(&mut db).expect("read back").lands;
        assert_eq!(lands.iter().find(|land| land.id == c).and_then(|land| land.banked.clone()).as_deref(), Some("[[3,125]]"));
        // Out more than is in it, in more than b has, or into the piggy bank
        // of nobody: nothing changes, and no line is written.
        assert_eq!(piggy(&mut db, b, c, -126), (None, None));
        assert_eq!(piggy(&mut db, b, c, b_had - 99), (None, None));
        assert_eq!(piggy(&mut db, b, 999_999, 5), (None, None));
        assert_eq!((coins_of(&mut db, b), coins_of(&mut db, c), banked_of(&mut db).as_deref()), (b_had - 100, 2_400, Some("[[3,125]]")));
        assert_eq!(piggy(&mut db, b, c, -125), (Some((b_had + 25) as u32), Some(0)));
        assert_eq!(banked_of(&mut db).as_deref(), Some("[]"));
        let lines = |db: &mut Client, id: u64| -> Vec<(i64, String)> {
            db.query("SELECT amount, reason FROM coin_changes WHERE player = $1 AND reason LIKE '%piggy bank' ORDER BY id", &[&(id as i64)])
                .expect("the lines")
                .iter()
                .map(|row| (row.get(0), row.get(1)))
                .collect()
        };
        assert_eq!(lines(&mut db, b), vec![(-100, "put coins in a piggy bank".to_string()), (125, "took coins out of a piggy bank".to_string())]);
        assert_eq!(lines(&mut db, c), vec![(-25, "put coins in a piggy bank".to_string())]);
        // A deal for an account that is not there changes nothing.
        assert!(matches!(done(&mut db, Job::Deal { id: 999_999, amount: 5, gems: 0, why: "sold a thing", bag: "{}".into() }), Some(Done::Dealt(Dealt { left: None, .. }))));
        // What last place loses (since 2026-12-06, `Job::Lose`; Hajun: "ur
        // balance cannot become less than 0, so u can still play when u have
        // 50 coin, but if ur last place, ur balance would become 0"): as much
        // as there is and no more, its line saying how much went; no line
        // where nothing went; and nothing for an account that is not there.
        let lose = |db: &mut Client, id: u64| match done(db, Job::Lose { id, amount: 100, why: "Knock Off loss", game: Some(7) }) {
            Some(Done::Credited(credited)) => credited.left,
            _ => panic!("no credit's answer"),
        };
        let lost = |db: &mut Client, id: u64| -> Vec<i64> {
            db.query("SELECT amount FROM coin_changes WHERE player = $1 AND reason = 'Knock Off loss' ORDER BY id", &[&(id as i64)])
                .expect("the lines")
                .iter()
                .map(|row| row.get(0))
                .collect()
        };
        db.execute("UPDATE players SET coins = 50 WHERE id = $1", &[&(b as i64)]).expect("fifty coins");
        assert_eq!(lose(&mut db, b), Some(0));
        assert_eq!((coins_of(&mut db, b), lost(&mut db, b)), (0, vec![-50]));
        assert_eq!(lose(&mut db, b), Some(0));
        assert_eq!((coins_of(&mut db, b), lost(&mut db, b)), (0, vec![-50]));
        db.execute("UPDATE players SET coins = 250 WHERE id = $1", &[&(b as i64)]).expect("coins");
        assert_eq!(lose(&mut db, b), Some(150));
        assert_eq!((coins_of(&mut db, b), lost(&mut db, b)), (150, vec![-50, -100]));
        assert_eq!(lose(&mut db, 999_999), None);
        // What a sign says (`players.place`, since later on 2026-12-06, and
        // `players.sign`, that morning's words): "land" for everyone until
        // it is changed; the word chosen kept, and read back as the server
        // starts, whether or not the account keeps a bag; words, a new
        // line and Hangul with them, beside it; one for the other, either
        // way; "land" again, which is nothing kept; and nothing kept for an
        // account that is not there.
        let words = || Sign::Words("Hajun\n\u{AC00}\u{AC8C}".into());
        assert!(Snapshot::read(&mut db).expect("read back").signs.is_empty());
        done(&mut db, Job::Sign { id: c, sign: words() });
        done(&mut db, Job::Sign { id: b, sign: Sign::Says(Place::Wonderland) });
        done(&mut db, Job::Sign { id: 999_999, sign: Sign::Says(Place::Shop) });
        assert_eq!(Snapshot::read(&mut db).expect("read back").signs, [(b, Sign::Says(Place::Wonderland)), (c, words())]);
        done(&mut db, Job::Sign { id: b, sign: words() });
        done(&mut db, Job::Sign { id: c, sign: Sign::Says(Place::Lounge) });
        assert_eq!(Snapshot::read(&mut db).expect("read back").signs, [(b, words()), (c, Sign::Says(Place::Lounge))]);
        done(&mut db, Job::Sign { id: b, sign: Sign::default() });
        assert_eq!(Snapshot::read(&mut db).expect("read back").signs, [(c, Sign::Says(Place::Lounge))]);
        // A word kept that is none there is, which no server writes: read
        // as nothing, "land".
        db.execute("UPDATE players SET place = 'castle' WHERE id = $1", &[&(b as i64)]).expect("a word there is not");
        assert_eq!(Snapshot::read(&mut db).expect("read back").signs, [(c, Sign::Says(Place::Lounge))]);
        db.execute("UPDATE players SET place = NULL WHERE id = $1", &[&(b as i64)]).expect("nothing again");
        // Starting again leaves it as it is.
        assert_eq!(set_up(&mut db).expect("set up again").signs, [(c, Sign::Says(Place::Lounge))]);
        // An account deleted takes its friends, what it asked and what was
        // written to and by it with it.
        db.execute("DELETE FROM players WHERE id = $1", &[&(c as i64)]).expect("delete");
        let after = Snapshot::read(&mut db).expect("read back");
        assert!(after.friends.is_empty() && after.requests.is_empty() && after.letters.is_empty(), "{after:?}");
        assert_eq!(after.people.len(), 3);
        // The login makes a new device an account with a tag nobody of its
        // name has, a device and its starting coins; and finds it again.
        let mut made = Vec::new();
        for device in 0..40u8 {
            let secret = [device; 32];
            let id = crate::login::account_of(&mut db, &secret).expect("the login").expect("an account");
            assert_eq!(crate::login::account_of(&mut db, &secret).expect("the login"), Some(id), "the same device again");
            made.push(id as u64);
        }
        let with_them = Snapshot::read(&mut db).expect("read back");
        assert_eq!(with_them.people.len(), 43);
        let mut handles = HashSet::new();
        for person in &with_them.people {
            assert!((TAG_FIRST..=TAG_LAST).contains(&person.tag), "{person:?}");
            assert!(handles.insert((person.name.to_lowercase(), person.tag)), "{person:?} twice");
        }
        let coins: i64 = db
            .query_one("SELECT coins FROM players WHERE id = $1", &[&(made[0] as i64)])
            .expect("the account")
            .get(0);
        assert_eq!(coins, i64::from(STARTING_BALANCE));
        // And ten gems, and no bag kept yet.
        let row = db.query_one("SELECT gems, bag FROM players WHERE id = $1", &[&(made[0] as i64)]).expect("the account");
        assert_eq!((row.get::<_, i64>(0), row.get::<_, Option<String>>(1)), (10, None));
    }

    /// The tables as they stand, with the accounts in them, taken through
    /// starting up: for a copy of the server's own database, its name ending
    /// in `_scratch`, before the server is first started on the real one
    /// with tags (`RT_TEST_DB`, as above; this drops nothing, and changes
    /// only what starting up changes). It says how many accounts there are
    /// and nothing of whose.
    #[test]
    #[ignore = "needs a copy of the database: RT_TEST_DB"]
    fn the_accounts_there_are_take_their_tags() {
        let url = std::env::var("RT_TEST_DB").expect("RT_TEST_DB: a copy of the database");
        let mut db = scratch(&url);
        // Everything about every account but its tag, as it stands.
        let rows = |db: &mut Client| -> Vec<(i64, String, String, i64)> {
            db.query("SELECT id, name, look, coins FROM players ORDER BY id", &[])
                .expect("players")
                .iter()
                .map(|row| (row.get(0), row.get(1), row.get(2), row.get(3)))
                .collect()
        };
        let count = |db: &mut Client, table: &str| -> i64 {
            db.query_one(&format!("SELECT count(*) FROM {table}"), &[]).expect("a count").get(0)
        };
        let mut before = rows(&mut db);
        let (devices, changes) = (count(&mut db, "devices"), count(&mut db, "coin_changes"));
        // Starting up pays back every house that lay in a bag (`bag`, since
        // 2026-12-06): those coins, with a line for each account paid, and
        // no others.
        let mut paid = 0;
        for (id, _, settling) in crate::bag::would_settle(&mut db).expect("the bags") {
            let coins = settling.ok().flatten().map_or(0, |settling| i64::from(settling.settled.coins));
            if let Some(row) = before.iter_mut().find(|row| row.0 == id) {
                row.3 += coins;
            }
            paid += i64::from(coins > 0);
        }
        let first = set_up(&mut db).expect("set up");
        assert_eq!(rows(&mut db), before, "an account's name, look or coins changed, or an account came or went");
        assert_eq!(count(&mut db, "devices"), devices, "a device came or went");
        assert_eq!(count(&mut db, "coin_changes"), changes + paid, "a coin change came or went");
        assert_eq!(first.people.len(), before.len());
        // Everyone's land comes with them, for the town's plots to be
        // filled with (since 2026-11-23): every account that keeps a bag,
        // each of which reads. It says how many, and nothing of whose.
        let bags: i64 = db.query_one("SELECT count(*) FROM players WHERE bag IS NOT NULL", &[]).expect("bags").get(0);
        assert_eq!(first.lands.len() as i64, bags);
        let standing = first
            .lands
            .iter()
            .filter(|land| !crate::bag::lot_kept(land.id, &land.name, &land.look, &land.bag).stands.is_empty())
            .count();
        println!("{bags} accounts keep a bag, {standing} of them with something standing on their land");
        // Every account has its gems, ten for one from before there were
        // any, and no bag kept that was not kept before.
        let gems: i64 = db.query_one("SELECT count(*) FROM players WHERE gems IS NULL OR gems < 0", &[]).expect("gems").get(0);
        assert_eq!(gems, 0);
        let mut handles = HashSet::new();
        for person in &first.people {
            assert!((TAG_FIRST..=TAG_LAST).contains(&person.tag), "account {}: tag {}", person.id, person.tag);
            assert!(handles.insert((person.name.to_lowercase(), person.tag)), "account {}: its name and tag twice", person.id);
        }
        // (Until 2026-11-22 this also held every account to have earned
        // nothing and to have no friends, which was so of the accounts
        // there were before tags and friends, 2026-11-13, and is not of
        // any copy since.)
        // Starting again gives nobody another tag.
        assert_eq!(set_up(&mut db).expect("set up again"), first);
        // And the login still makes an account in it, and finds it again:
        // taken out after, so that the copy is left as starting up left it.
        let secret = [0xA5u8; 32];
        let made = crate::login::account_of(&mut db, &secret).expect("the login").expect("an account");
        assert_eq!(crate::login::account_of(&mut db, &secret).expect("the login"), Some(made));
        assert_eq!(rows(&mut db).len(), before.len() + 1);
        db.execute("DELETE FROM players WHERE id = $1", &[&made]).expect("delete");
        assert_eq!(rows(&mut db), before);
        assert_eq!(count(&mut db, "devices"), devices, "the device made went with its account");
        let names: HashSet<String> = before.iter().map(|row| row.1.to_lowercase()).collect();
        println!(
            "{} accounts ({} names among them), {} devices and {} coin changes: each account has its tag, and nothing else of it changed",
            before.len(),
            names.len(),
            devices,
            changes
        );
    }
}
