//! Bags: what each person owns, what they buy and sell, and what of it
//! stands on their plot of the town (since 2026-11-21; Hajun: "im gonna
//! change the emote button in the lobby to a inventory/shop panel ... the
//! placed inventory, after pressing the check button, gets placed in ur plot
//! and saved so each time u reopen the app it stays there and other ppl can
//! see that item in ur plot in that exact location too").
//!
//! The rules are `roundtown_net::bag`'s, which the game plays by itself
//! offline: here they are played with the account's own coins. A person's
//! bag is on their body for as long as that is here ([`Holds`]), read with
//! the account as they are let in (`accounts::Record`), and the game's loop
//! goes by its own copy:
//!
//! * **A purchase or a sale** changes the coins and the bag together. With
//!   a database that is one transaction on its thread (`Bank::deal`), and
//!   the body's own copy changes when it answers ([`dealt`]); whatever else
//!   that person asks of their bag meanwhile waits its turn
//!   ([`Holds::waiting`]), so that each thing is done on the bag the one
//!   before it left. Without one, it is done at once.
//! * **Standing a thing on the plot, moving it there and taking it back**
//!   change the bag alone: done at once, and written after the fact
//!   (`Bank::keep_bag`).
//!
//! **Who is told what** ([`bag::Tell`]), and only a device that has asked
//! ([`bag::Ask::Watch`], [`Watchers`]): its own bag, whole, as its body sits
//! down in the town ([`seat_news`]) and once in answer to each thing it
//! asks after, done or not, with how many of its asks that answers; and
//! what stands on the plot of everyone else in its channel, as it sits down
//! among them or they do, and whenever any of it changes. Which plot is
//! whose is the seat's, which the channel is told of already
//! (`players::tell_channels`); where on it a thing stands is in the plot's
//! own space, and the server, which has no map, only keeps it.
//!
//! **Colours** (since 2026-11-22; Hajun: "u can tap objects and it will
//! paint it to that color ... color gets reset if u trash that item and
//! place it back, but stays if u leave it and also the new color should be
//! visible to other players"): what a person has painted of what stands on
//! their plot ([`bag::Paints`]) is on their body beside the bag, kept in the
//! same document, changed by [`bag::Ask::Paint`], and let go of for whatever
//! is taken back into the bag. It is told ([`bag::Tell::Painted`]) only to a
//! device that has asked for colours too ([`bag::Ask::Colours`],
//! [`Colourers`]): after its own bag, each time that is said, and after
//! what stands on anyone else's plot, and whenever they paint. An app from
//! before there were colours never asks, and is told what it always was.
//!
//! **What works** (since 2026-11-27; Hajun: "cabinets can have storage
//! inventory that is like a chest - u can put items in there, any anyone
//! can open it and take it out or put sth there", the lamps "toggle light on
//! off rather than day/night", the sink's tap run): what is kept in what
//! keeps things on each plot, and which of its lights are on
//! ([`bag::Workings`]), is the server's own, kept by whose plot it is
//! ([`Workshop`]) whether or not they are here, and in a column of its own
//! (`players.workings`), so that it can be written for someone who is not.
//! **Anyone in a channel may use what works on any plot of it**
//! ([`bag::Ask::Stow`], `Unstow`, `Switch`, `Run`): a thing put in comes out
//! of their bag, and one taken out goes into it, the bag and the plot's
//! workings written together (`Bank::keep_workings`). It is told
//! ([`bag::Tell::Workings`]) only to a device that asked
//! ([`bag::Ask::Workings`], [`Workers`]): after what stands on each plot it
//! is told of, and to everyone in the channel whenever it changes; and
//! whoever took something out is told what came ([`bag::Tell::Got`]). A
//! sink run is told to the channel ([`bag::Tell::Ran`]) and kept by nobody.
//! A thing that keeps things taken back off its plot takes what was in it
//! into its owner's bag ([`bag::take_back`]), and is not taken back if that
//! would not fit.
//!
//! **Piggy banks** (since later on 2026-11-27; Hajun: "for the piggybank,
//! make a proximity thing similar to the cabinet/storage, but this time
//! instead of items its coin. so u choose how much coin to put in the piggy
//! bank and anyone can take it out or put more"): the coins in each on a
//! plot ([`bag::Banked`]) are kept by whose plot it is, beside what works
//! there ([`Workshop`]), and in a column of their own (`players.banked`).
//! Anyone in the channel may put coins in or take them out
//! ([`bag::Ask::Deposit`], `Withdraw`): with a database that is a deal, as a
//! purchase is, one transaction that reads and writes the piggy bank's
//! coins with theirs (`Bank::piggy`), answered in [`dealt`]; without one,
//! done at once. It is told ([`bag::Tell::Banked`]) only to a device that
//! asked ([`bag::Ask::Banked`]), as what works is, and whoever's coins
//! changed is told by how many ([`bag::Tell::Coins`]). A piggy bank with
//! coins in it, or coins on their way into it or out of it, is not taken
//! back into the bag.
//!
//! **The house of a plot** (since 2026-12-06; Hajun, 2026-12-05: "i think for
//! the house shape, remove it from the inventory and shop. instead i will
//! make it so its not an item, but rather like a plot setting. so every plot
//! will always have 1 house shape"): a house is chosen and changed for
//! another ([`bag::Ask::House`], `bag::choose`), never bought, sold or taken
//! back, and what it may be is how many floors of its shape are unlocked
//! ([`bag::Ask::Unlock`], a deal with the database as a purchase is). Which
//! of what stands in a house still fits the one it is changed for is the
//! device's to say, the shapes of things being its alone: **taken on trust**
//! are which things it names to go back into the bag, and where each thing
//! it names as kept differently stands in the new house (a door's wall and
//! its place in it); everything else is the rules' own (`bag::choose`). And
//! **every house that lay in a bag is paid back** as the server starts
//! ([`settle_houses`]; Hajun's: "only the house standing on a plot counts
//! toward unlocked floors; every house item lying in a bag is paid back in
//! full"), a row at a time, the coins, the gems, the bag and what works on
//! its plot in one transaction; what that would do to a document is
//! [`settling`], which writes nothing, for whoever tries it on a copy first.

use std::collections::{HashMap, HashSet, VecDeque};

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use postgres::Client;
use roundtown_net::bag::{self, Bag, Banked, Floors, Paint, Paints, Standing, Workings};
use roundtown_net::land::Lot;
use roundtown_net::{Ask, Member, Tell};
use serde::{Deserialize, Serialize};

use crate::accounts::{Bank, Dealt, Land, Record};
use crate::players::{Account, Body, Everyone, Plays, Who, tell};
use crate::rooms::{Room, Towns};

/// A bag as it is kept with its account (`players.bag`): what is owned,
/// what of it stands on the plot, what of that is painted (nothing, in a
/// bag kept before 2026-11-22), and how many floors of each shape of house
/// are unlocked (none said, in one kept before 2026-12-06). The gems are a
/// column of their own. **The house of the plot is kept among what is
/// owned, once, as it was while houses were bought** (`Bag::owned_as_kept`):
/// a server of before, put back for a day, finds it as it knew houses.
#[derive(Serialize, Deserialize, Default)]
struct Kept {
    owned: Vec<(String, u16)>,
    stands: Vec<Standing>,
    #[serde(default)]
    paints: Paints,
    #[serde(default)]
    floors: Option<Floors>,
}

/// `bag`, and the colours on its plot, as they are kept with their account.
pub(crate) fn kept(bag: &Bag, paints: &Paints) -> String {
    let kept = Kept {
        owned: bag.owned_as_kept(),
        stands: bag.stands.clone(),
        paints: paints.clone(),
        floors: Some(bag.floors),
    };
    serde_json::to_string(&kept).unwrap_or_default()
}

/// The bag of an account with `gems` gems that keeps `kept` (`players.bag`),
/// and the colours on its plot: with nothing kept, what everyone began
/// with until 2026-12-15, the red sports car among it (`Bag::of_an_old_account`:
/// an account made since has its bag kept as it is made, `login`); and
/// whatever was kept wrongly, or cannot be read, put right
/// (`bag::read_kept`, [`Paints::sane`]). **Nothing is paid back here**, where
/// there is nobody to pay: a house that lay in a bag is paid back as the
/// server starts ([`settle_houses`]), before any bag is read; and should one
/// ever be read here all the same, it stays among what is owned, where
/// nothing can be done with it, until the server next starts.
pub(crate) fn read(gems: u32, kept: Option<&str>) -> (Bag, Paints) {
    let (bag, paints) = match kept.map(serde_json::from_str::<Kept>) {
        Some(Ok(kept)) => (bag::read_kept(gems, kept.owned, kept.stands, kept.floors), kept.paints),
        Some(Err(error)) => {
            warn!("a bag that will not read ({error}): begun afresh");
            (Bag { gems, ..Bag::new() }, Paints::default())
        }
        None => (Bag { gems, ..Bag::of_an_old_account() }, Paints::default()),
    };
    let paints = paints.sane(&bag.stands);
    (bag, paints)
}

/// What settling the bag one account keeps comes to ([`settling`]): what is
/// paid back, and the account's documents as they are to be kept with it.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Settling {
    /// Whether the bag was kept before 2026-12-06, with no floors said.
    pub from_before: bool,
    /// What its owner is paid back, and the house that stands.
    pub settled: bag::Settled,
    /// The floors unlocked from here on.
    pub floors: Floors,
    /// The bag as it is to be kept (`players.bag`).
    pub bag: String,
    /// What works on the plot as it is to be kept (`players.workings`), if
    /// a house was paid back out of something there.
    pub workings: Option<String>,
    /// Whatever else of what was kept is not in the bag as it is read, and
    /// was not before either, said for whoever tries this on a copy first:
    /// of a kind there is not, more of a kind than may be owned, standing
    /// unowned. Nothing, of a bag this server kept.
    pub let_go: Vec<String>,
}

impl Settling {
    /// What this does, in a line.
    pub(crate) fn says(&self) -> String {
        let mut line = format!("{}; floors unlocked: square {}, flat {}", self.settled.says(), self.floors.square, self.floors.flat);
        if !self.from_before {
            line.push_str(" (kept since 2026-12-06)");
        }
        if !self.let_go.is_empty() {
            line.push_str(&format!("; NOT READ, AS IT WAS NOT BEFORE: {}", self.let_go.join(", ")));
        }
        line
    }
}

/// What settling the houses of one account would do, which keeps the bag
/// `kept` (`players.bag`) and, on its plot, `workings` (`players.workings`):
/// **nothing is written here**. `Ok(None)` for a bag that is as it should
/// be already, kept since 2026-12-06 with no house lying in it; an error,
/// in words, for one that will not read, which is left as it is.
///
/// A bag from before is read as it always was and kept again with its
/// floors, those of the house that stands on its plot, which stays as it is
/// with everything in it; and every house that lies in a bag, from before or
/// not, is paid back in full and gone (`bag::from_kept`). The colours are
/// kept as they were, and what works on the plot too, but for a house put
/// away in something there.
pub(crate) fn settling(kept: &str, workings: Option<&str>) -> Result<Option<Settling>, String> {
    let was: Kept = serde_json::from_str(kept).map_err(|error| error.to_string())?;
    // What works there, if it reads: what does not is left as it is, and
    // nothing is paid back out of it.
    let works_were = workings.and_then(|workings| serde_json::from_str::<Workings>(workings).ok());
    let mut works = works_were.clone().unwrap_or_default();
    let (bag, settled) = bag::from_kept(0, was.owned.clone(), was.stands.clone(), was.floors, &mut works);
    let from_before = was.floors.is_none();
    if !from_before && settled.is_nothing() {
        return Ok(None);
    }
    let paid_out_of_things = works_were.is_some_and(|were| were.sane(&bag.stands) != works);
    // Whatever else is not as it was kept.
    let mut let_go = Vec::new();
    let mut kinds: Vec<&str> = was.owned.iter().map(|(kind, _)| kind.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    for kind in kinds.into_iter().filter(|kind| !bag::is_house(kind)) {
        let had: u32 = was.owned.iter().filter(|(of, _)| of == kind).map(|(_, count)| u32::from(*count)).sum();
        let has = u32::from(bag.count(kind));
        if has < had {
            let_go.push(format!("{} of {kind} owned", had - has));
        }
    }
    for stood in &was.stands {
        if !bag.stands.contains(stood) && !(bag::is_house(&stood.kind) && settled.paid.iter().any(|(kind, _)| *kind == stood.kind)) {
            let_go.push(format!("the {} standing under {}", stood.kind, stood.id));
        }
    }
    let paints = was.paints.clone().sane(&bag.stands);
    if paints.0.len() < was.paints.0.len() {
        let_go.push(format!("{} colours", was.paints.0.len() - paints.0.len()));
    }
    Ok(Some(Settling {
        from_before,
        floors: bag.floors,
        bag: self::kept(&bag, &paints),
        workings: paid_out_of_things.then(|| kept_workings(&works)),
        settled,
        let_go,
    }))
}

/// What settling the houses of every account that keeps a bag would do
/// ([`settling`]), by account, **with nothing written**: for whoever tries
/// it on a copy of the database first, and what [`settle_houses`] goes by.
pub(crate) fn would_settle(db: &mut Client) -> Result<Vec<(i64, String, Result<Option<Settling>, String>)>, postgres::Error> {
    Ok(db
        .query("SELECT id, bag, workings FROM players WHERE bag IS NOT NULL ORDER BY id", &[])?
        .iter()
        .map(|row| {
            let (id, kept, workings): (i64, String, Option<String>) = (row.get(0), row.get(1), row.get(2));
            let settling = settling(&kept, workings.as_deref());
            (id, kept, settling)
        })
        .collect())
}

/// What is written against the coins paid back for houses (`coin_changes`).
const PAID_BACK: &str = "houses paid back";

/// Settles the houses of every account that keeps a bag, as the server
/// starts and before anything is read of anyone's land (`accounts::set_up`):
/// each bag kept before 2026-12-06 is kept again with its floors, and every
/// house that lay in a bag is paid back in full, in coins or in gems, and
/// gone ([`settling`]). **One transaction an account**: its coins, its gems,
/// its bag, what works on its plot and the line saying why change together
/// or not at all, and only if its bag is still what was read. A line is
/// logged for each. How many were written, and the coins and gems paid.
///
/// Started again, it finds every bag as it should be and writes nothing:
/// a house is paid back by being taken out of what is owned, so there is
/// never one to pay for twice.
pub(crate) fn settle_houses(db: &mut Client) -> Result<(usize, u64, u64), postgres::Error> {
    let (mut written, mut coins, mut gems) = (0, 0u64, 0u64);
    for (id, was, settling) in would_settle(db)? {
        let settling = match settling {
            Ok(Some(settling)) => settling,
            Ok(None) => continue,
            Err(error) => {
                warn!("account {id}: a bag that will not read ({error}): left as it is");
                continue;
            }
        };
        let (paid, paid_gems) = (i64::from(settling.settled.coins), i64::from(settling.settled.gems));
        let mut transaction = db.transaction()?;
        let done = transaction.execute(
            "UPDATE players SET coins = coins + $2, gems = gems + $3, bag = $4, workings = COALESCE($5, workings) WHERE id = $1 AND bag = $6",
            &[&id, &paid, &paid_gems, &settling.bag, &settling.workings, &was],
        )?;
        if done != 1 {
            transaction.rollback()?;
            warn!("account {id}: its bag changed while its houses were being settled: left for the next start");
            continue;
        }
        if paid != 0 {
            transaction.execute("INSERT INTO coin_changes (player, amount, reason) VALUES ($1, $2, $3)", &[&id, &paid, &PAID_BACK])?;
        }
        transaction.commit()?;
        info!("account {id}: {}", settling.says());
        written += 1;
        coins += u64::from(settling.settled.coins);
        gems += u64::from(settling.settled.gems);
    }
    if written > 0 {
        info!("the houses of {written} accounts were settled: {coins} coins and {gems} gems paid back");
    }
    Ok((written, coins, gems))
}

/// A person's bag, on their body, and the colours on their plot.
#[derive(Component)]
pub(crate) struct Holds {
    pub bag: Bag,
    pub paints: Paints,
    /// A purchase or a sale on its way to the database.
    dealing: Option<Dealing>,
    /// What was asked of the bag while that was on its way, in order, each
    /// with the device that asked it.
    waiting: VecDeque<(Entity, bag::Ask)>,
}

/// A purchase or a sale on its way to the database: the bag as it will be
/// if it goes through, and the device that asked for it; or coins on their
/// way into a piggy bank or out of one, the bag as it is: whose plot it is
/// on, its number there, and how many go in (less than none, out). Or a
/// house changed that its owner is paid back for (since 2026-12-06, the Wide
/// Roof House alone): the bag after, and what works on the plot after, with
/// whatever went back into the bag out of it.
struct Dealing {
    after: Bag,
    by: Entity,
    piggy: Option<(u64, u32, i64)>,
    works: Option<Workings>,
}

impl Holds {
    /// `gems` more, given (a season's close, `rank`), the database having
    /// them already: in the bag as it is, and in one on its way to the
    /// database, which would otherwise put back what it had.
    pub(crate) fn gift_gems(&mut self, gems: u32) {
        self.bag.gems = self.bag.gems.saturating_add(gems);
        if let Some(dealing) = self.dealing.as_mut() {
            dealing.after.gems = dealing.after.gems.saturating_add(gems);
        }
    }

    /// Tells the device `client` this bag as it stands, unasked, if it
    /// asked to be told of bags (since 2026-12-06: the gems a season's close
    /// gives, `rank`, were seen only as it next came online): the bag a
    /// purchase's answer tells it, and as it sits down ([`tell_its_own`]),
    /// with as many of its asks answered as have been, so that it takes it
    /// unless one of its own is on its way, whose answer has the gems too.
    pub(crate) fn tell_unasked(&self, client: Entity, watchers: &Watchers, tells: &mut MessageWriter<ToClients<Tell>>) {
        if let Some(&asked) = watchers.0.get(&client) {
            tell(tells, client, Tell::Bag(bag::Tell::Yours { asked, bag: self.bag.clone() }));
        }
    }

    /// The bag the account `record` was loaded with.
    pub(crate) fn of(record: &Record) -> Self {
        let (bag, paints) = read(record.gems, record.bag.as_deref());
        Self { paints, ..Self::holding(bag) }
    }

    fn holding(bag: Bag) -> Self {
        Self {
            bag,
            paints: Paints::default(),
            dealing: None,
            waiting: VecDeque::new(),
        }
    }

    /// Their land as it stands now, `member` being who their account is:
    /// what fills a plot of the town with it when they are not there
    /// (`land::Lot`, `Towns`).
    pub(crate) fn lot(&self, member: &Member) -> Lot {
        Lot {
            who: member.id,
            name: member.name.clone(),
            look: member.look.clone(),
            stands: self.bag.stands.clone(),
            paints: self.paints.0.clone(),
        }
    }
}

/// The land of an account as it is kept, read as the server starts
/// (`accounts::Snapshot`): what fills a plot with it before its owner has
/// ever been here this run.
pub(crate) fn lot_kept(who: u64, name: &str, look: &str, kept: &str) -> Lot {
    let (bag, paints) = read(0, Some(kept));
    Lot {
        who,
        name: name.to_string(),
        look: look.to_string(),
        stands: bag.stands,
        paints: paints.0,
    }
}

/// The devices that have asked to be told of bags ([`bag::Ask::Watch`]):
/// those whose app knows how to read it, each with how many of its asks
/// about its bag have been answered ([`bag::Tell::Yours`]).
#[derive(Resource, Default)]
pub(crate) struct Watchers(HashMap<Entity, u32>);

/// The devices among them that have asked to be told of colours too
/// ([`bag::Ask::Colours`]): those whose app knows how to read them.
#[derive(Resource, Default)]
pub(crate) struct Colourers(HashSet<Entity>);

/// With no database: everyone's bag and colours for as long as the server
/// runs, by their account, so that someone who drops and comes back finds
/// theirs.
#[derive(Resource, Default)]
struct Remembered(HashMap<u64, (Bag, Paints)>);

/// What is at work on every plot ([`bag::Workings`]), by whose plot it is:
/// what is kept in what keeps things there, and which lights are on; and
/// the coins in its piggy banks ([`bag::Banked`]). Read with everyone's land
/// as the server starts ([`Workshop::kept`]), and the server's own from
/// there, here or not: whoever is in a channel a plot is in may use it.
/// Without a database, for as long as the server runs. With one, the coins
/// in a piggy bank are the database's word, as it last answered, and how
/// many deals with each are on their way there is kept (`pending`).
#[derive(Resource, Default)]
pub(crate) struct Workshop {
    works: HashMap<u64, Workings>,
    banked: HashMap<u64, Banked>,
    pending: HashMap<(u64, u32), u32>,
}

impl Workshop {
    /// What works on each of `lands`, as it was kept (`players.workings`),
    /// and the coins in their piggy banks (`players.banked`), put right by
    /// what stands on each ([`Workings::sane`], [`Banked::sane`]).
    pub(crate) fn kept(lands: &[Land]) -> Self {
        let mut workshop = Workshop::default();
        for land in lands {
            let (bag, _) = read(0, Some(&land.bag));
            if let Some(kept) = land.workings.as_deref() {
                match serde_json::from_str::<Workings>(kept) {
                    Ok(workings) => {
                        let sane = workings.sane(&bag.stands);
                        if !sane.is_empty() {
                            workshop.works.insert(land.id, sane);
                        }
                    }
                    Err(error) => warn!("what works on {}'s plot will not read ({error}): nothing", land.id),
                }
            }
            if let Some(kept) = land.banked.as_deref() {
                match serde_json::from_str::<Banked>(kept) {
                    Ok(banked) => {
                        let sane = banked.sane(&bag.stands);
                        if !sane.is_empty() {
                            workshop.banked.insert(land.id, sane);
                        }
                    }
                    Err(error) => warn!("the piggy banks on {}'s plot will not read ({error}): nothing", land.id),
                }
            }
        }
        workshop
    }

    /// What works on `who`'s plot: nothing, for one where nothing ever has.
    fn of(&self, who: u64) -> Workings {
        self.works.get(&who).cloned().unwrap_or_default()
    }

    /// The coins in the piggy banks on `who`'s plot: none, for one where
    /// none ever were.
    fn banked_of(&self, who: u64) -> Banked {
        self.banked.get(&who).cloned().unwrap_or_default()
    }

    /// The piggy bank under `id` on `who`'s plot holds `coins` now.
    fn bank(&mut self, who: u64, id: u32, coins: u32) {
        let banked = self.banked.entry(who).or_default();
        banked.set(id, coins);
        if banked.is_empty() {
            self.banked.remove(&who);
        }
    }

    /// The coins in the piggy banks on `who`'s plot, as a piggy bank taken
    /// back into the bag is to see them: with a piggy bank that coins are on
    /// their way into or out of counted as holding some.
    fn banked_for_taking(&self, who: u64) -> Banked {
        let mut banked = self.banked_of(who);
        for &(whose, id) in self.pending.keys() {
            if whose == who && banked.of(id) == 0 {
                banked.set(id, 1);
            }
        }
        banked
    }
}

/// What works on a plot as it is kept with its account (`players.workings`).
fn kept_workings(workings: &Workings) -> String {
    serde_json::to_string(workings).unwrap_or_default()
}

/// The devices that have asked to be told what works on plots
/// ([`bag::Ask::Workings`]): those whose app knows how to show it; and those
/// that have asked to be told of piggy banks ([`bag::Ask::Banked`]).
#[derive(Resource, Default)]
pub(crate) struct Workers {
    works: HashSet<Entity>,
    banks: HashSet<Entity>,
}

/// The sinks and the bathtubs whose tap has been run, by whose plot they are
/// on and their number there, and when, by the server's own seconds: one
/// run is told once, and another not until it has filled and drained
/// ([`bag::runs`]).
#[derive(Resource, Default)]
struct Running(HashMap<(u64, u32), f64>);

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Watchers>()
        .init_resource::<Colourers>()
        .init_resource::<Remembered>()
        .init_resource::<Workshop>()
        .init_resource::<Workers>()
        .init_resource::<Running>()
        .add_observer(forget)
        .add_systems(
            PreUpdate,
            (recall, dealt, hear, register)
                .chain()
                .after(crate::players::PlayerSystems)
                .after(crate::fees::credited)
                .run_if(in_state(ServerState::Running)),
        )
        // Once everyone seated this tick is, and the channel has been told
        // who sits where; and before replicon sends (`players::tell`).
        .add_systems(
            PostUpdate,
            seat_news
                .after(crate::players::tell_channels)
                .before(ServerSystems::Send)
                .run_if(in_state(ServerState::Running)),
        );
}

/// A device has gone: it is told nothing more.
fn forget(
    remove: On<Remove, ConnectedClient>,
    mut watchers: ResMut<Watchers>,
    mut colourers: ResMut<Colourers>,
    mut workers: ResMut<Workers>,
) {
    watchers.0.remove(&remove.entity);
    colourers.0.remove(&remove.entity);
    workers.works.remove(&remove.entity);
    workers.banks.remove(&remove.entity);
}

/// With no database, gives a body just made the bag its account had when it
/// was last here.
fn recall(bank: Res<Bank>, remembered: Res<Remembered>, mut bodies: Query<(&Body, &mut Holds), Added<Holds>>) {
    if bank.kept() {
        return;
    }
    for (body, mut holds) in &mut bodies {
        if let Some((bag, paints)) = remembered.0.get(&body.who.0) {
            holds.bag = bag.clone();
            holds.paints = paints.clone();
        }
    }
}

/// Keeps what the town knows of everyone's land as their bags have it
/// (`Towns::record`): as an account is let in, as what stands on its plot
/// changes or is painted, and as it takes another name or look. It is what
/// a channel's plots are filled with as it opens (`land::Estate`), whether
/// or not its owner is here then.
#[allow(clippy::type_complexity)]
fn register(lands: Query<(&Account, &Holds), Or<(Changed<Holds>, Changed<Account>)>>, mut towns: ResMut<Towns>) {
    for (account, holds) in &lands {
        towns.record(holds.lot(&account.0));
    }
}

/// What came of something asked of a bag.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Came {
    /// Nothing changed, or only what is owned.
    Nothing,
    /// What stands on the plot changed (and with it, maybe, what works
    /// there: a thing that kept things taken back).
    Plot,
    /// What stands there is as it was, and painted another colour.
    Paint,
    /// What works on this person's plot changed: something put into one of
    /// its things or taken out, or a light switched.
    Works(u64),
    /// The tap of this sink on this person's plot has been run.
    Ran(u64, u32),
    /// The coins in a piggy bank on this person's plot have changed.
    Banked(u64),
    /// A purchase or a sale has gone to the database: answered when it has.
    Waits,
}

/// Who among the devices is told what besides their own bag: those that
/// asked to be told of bags at all, of colours, and of what works.
type Listeners<'a> = (&'a mut Watchers, &'a Colourers, &'a Workers);

/// What a plot of the town is to someone using what works on it: what stands
/// on `whose` plot, if `body` may use it: its own, or, in the town, that of
/// someone whose land is in its channel, here or not, as the town last knew
/// it (`Towns::land_of`); nothing anywhere else.
fn plot_for(whose: u64, body: &Body, holds: &Holds, towns: &Towns) -> Option<Vec<Standing>> {
    let Room::Town(channel) = body.room else {
        return None;
    };
    if whose == body.who.0 {
        return Some(holds.bag.stands.clone());
    }
    if !towns.has(channel, whose) {
        return None;
    }
    towns.land_of(whose).map(|lot| lot.stands.clone())
}

/// Does `ask`, which the device `by` asked, to the bag `holds` of the body
/// `body`: at once, but for a purchase or a sale with a database, which is
/// sent there. Whatever is done at once is answered ([`answer`]); and
/// whatever was taken out of something that keeps things is said
/// ([`bag::Tell::Got`]) after that answer. What works on any plot is the
/// `workshop`'s, and a sink's run `running`'s, `now` by the server's own
/// seconds.
#[allow(clippy::too_many_arguments)]
fn act(
    ask: &bag::Ask,
    by: Entity,
    body: &mut Body,
    holds: &mut Holds,
    bank: &Bank,
    remembered: &mut Remembered,
    (towns, workshop, running, now): (&Towns, &mut Workshop, &mut Running, f64),
    (watchers, colourers, workers): Listeners,
    tells: &mut MessageWriter<ToClients<Tell>>,
) -> Came {
    let who = body.who.0;
    // What works on someone's plot, changed: kept, and with it the bag of
    // whoever changed it if theirs changed too.
    let mut worked: Option<(u64, bool)> = None;
    let mut got = None;
    let came = match ask {
        bag::Ask::Watch | bag::Ask::Colours | bag::Ask::Workings | bag::Ask::Banked => Came::Nothing,
        bag::Ask::Buy(kind) | bag::Ask::Sell(kind) => {
            let buying = matches!(ask, bag::Ask::Buy(_));
            let mut after = holds.bag.clone();
            let deal = if buying { after.buy(kind, body.coins) } else { after.sell(kind, body.coins) };
            match deal {
                Ok(left) if bank.kept() => {
                    // In coins, or for a thing sold for gems in gems, which
                    // are a column of their own (`Bank::deal`).
                    let amount = i64::from(left) - i64::from(body.coins);
                    let gems = i64::from(after.gems) - i64::from(holds.bag.gems);
                    let why = if buying { "bought a thing" } else { "sold a thing" };
                    bank.deal(who, amount, gems, why, kept(&after, &holds.paints));
                    holds.dealing = Some(Dealing { after, by, piggy: None, works: None });
                    return Came::Waits;
                }
                Ok(left) => {
                    holds.bag = after;
                    body.coins = left;
                    if let Some(client) = body.client {
                        tell(tells, client, Tell::Balance(left));
                    }
                }
                Err(no) => debug!("{who}: {ask:?} was not done: {no:?}"),
            }
            Came::Nothing
        }
        // A floor of a house, for its price: a deal as a purchase is, the
        // coins and the bag with its floors together or not at all.
        bag::Ask::Unlock { shape, floor } => {
            let mut after = holds.bag.clone();
            match after.unlock(*shape, *floor, body.coins) {
                Ok(left) if bank.kept() => {
                    let amount = i64::from(left) - i64::from(body.coins);
                    bank.deal(who, amount, 0, "unlocked a floor of a house", kept(&after, &holds.paints));
                    holds.dealing = Some(Dealing { after, by, piggy: None, works: None });
                    return Came::Waits;
                }
                Ok(left) => {
                    holds.bag = after;
                    body.coins = left;
                    if let Some(client) = body.client {
                        tell(tells, client, Tell::Balance(left));
                    }
                }
                Err(no) => debug!("{who}: {ask:?} was not done: {no:?}"),
            }
            Came::Nothing
        }
        // The house of the plot, chosen or changed for another: by the
        // rules' own checks, and on the device's word for which things
        // still fit it and where (`bag::choose`). Done at once, as standing
        // a thing is, but where its owner is paid back for the house that
        // went, the Wide Roof House alone: that is a deal, the coins and the
        // bag together, and what works on the plot kept after it ([`dealt`]).
        bag::Ask::House { shape, floors, back, moved } => {
            let (mut after, mut workings) = (holds.bag.clone(), workshop.of(who));
            match bag::choose(&mut after, &mut workings, &workshop.banked_for_taking(who), *shape, *floors, back, moved) {
                Ok(None) => Came::Nothing,
                Ok(Some(paid_back)) if paid_back > 0 && bank.kept() => {
                    let mut paints = holds.paints.clone();
                    paints.fit(&after.stands);
                    bank.deal(who, i64::from(paid_back), 0, "a house paid back", kept(&after, &paints));
                    holds.dealing = Some(Dealing { after, by, piggy: None, works: Some(workings) });
                    return Came::Waits;
                }
                Ok(Some(paid_back)) => {
                    holds.bag = after;
                    holds.paints.fit(&holds.bag.stands);
                    if workings != workshop.of(who) {
                        workshop.works.insert(who, workings);
                        worked = Some((who, true));
                    }
                    if paid_back > 0 {
                        body.coins = body.coins.saturating_add(paid_back);
                        if let Some(client) = body.client {
                            tell(tells, client, Tell::Balance(body.coins));
                        }
                    }
                    Came::Plot
                }
                Err(no) => {
                    debug!("{who}: {ask:?} was not done: {no:?}");
                    Came::Nothing
                }
            }
        }
        bag::Ask::Put { id, kind, at } => match holds.bag.put(*id, kind, *at) {
            Ok(()) => Came::Plot,
            Err(no) => {
                debug!("{who}: {ask:?} was not done: {no:?}");
                Came::Nothing
            }
        },
        // Back in the bag, it is as it was made: its colours go, its light
        // goes out, and what was kept in it comes with it, if it fits.
        bag::Ask::Take { id } => {
            let mut workings = workshop.of(who);
            match bag::take_back(&mut holds.bag, &mut workings, &workshop.banked_for_taking(who), *id) {
                Ok(()) => {
                    holds.paints.fit(&holds.bag.stands);
                    if workings != workshop.of(who) {
                        workshop.works.insert(who, workings);
                        worked = Some((who, true));
                    }
                    Came::Plot
                }
                Err(no) => {
                    debug!("{who}: {ask:?} was not done: {no:?}");
                    Came::Nothing
                }
            }
        }
        bag::Ask::Paint { id, part, colour } => match holds.paints.set(&holds.bag.stands, *id, part, *colour) {
            Ok(()) => Came::Paint,
            Err(no) => {
                debug!("{who}: {ask:?} was not done: {no:?}");
                Came::Nothing
            }
        },
        bag::Ask::Unpaint { id, part } => {
            if holds.paints.clear(*id, part) {
                Came::Paint
            } else {
                Came::Nothing
            }
        }
        bag::Ask::Stow { who: whose, id, slot, kind, count } => {
            let mut workings = workshop.of(*whose);
            let done = plot_for(*whose, body, holds, towns)
                .ok_or(bag::No::None)
                .and_then(|stands| bag::stow(&mut holds.bag, &mut workings, &stands, *id, usize::from(*slot), kind, *count));
            match done {
                Ok(()) => {
                    workshop.works.insert(*whose, workings);
                    worked = Some((*whose, true));
                    Came::Works(*whose)
                }
                Err(no) => {
                    debug!("{who}: {ask:?} was not done: {no:?}");
                    Came::Nothing
                }
            }
        }
        bag::Ask::Unstow { who: whose, id, slot } => {
            let mut workings = workshop.of(*whose);
            let done = plot_for(*whose, body, holds, towns)
                .ok_or(bag::No::None)
                .and_then(|stands| bag::unstow(&mut holds.bag, &mut workings, &stands, *id, usize::from(*slot)));
            match done {
                Ok(stack) => {
                    workshop.works.insert(*whose, workings);
                    worked = Some((*whose, true));
                    got = Some(stack);
                    Came::Works(*whose)
                }
                Err(no) => {
                    debug!("{who}: {ask:?} was not done: {no:?}");
                    Came::Nothing
                }
            }
        }
        bag::Ask::Switch { who: whose, id, on } => {
            let mut workings = workshop.of(*whose);
            let done = plot_for(*whose, body, holds, towns)
                .ok_or(bag::No::None)
                .and_then(|stands| workings.switch(&stands, *id, *on));
            match done {
                Ok(true) => {
                    workshop.works.insert(*whose, workings);
                    worked = Some((*whose, false));
                    Came::Works(*whose)
                }
                Ok(false) => Came::Nothing,
                Err(no) => {
                    debug!("{who}: {ask:?} was not done: {no:?}");
                    Came::Nothing
                }
            }
        }
        bag::Ask::Run { who: whose, id } => {
            let cycle = plot_for(*whose, body, holds, towns)
                .and_then(|stands| stands.iter().find(|stood| stood.id == *id).and_then(|stood| bag::runs(&stood.kind)));
            let idle = |cycle: f64| running.0.get(&(*whose, *id)).is_none_or(|&then| now - then >= cycle);
            if cycle.is_some_and(idle) {
                running.0.insert((*whose, *id), now);
                Came::Ran(*whose, *id)
            } else {
                Came::Nothing
            }
        }
        bag::Ask::Deposit { who: whose, id, coins } | bag::Ask::Withdraw { who: whose, id, coins } => {
            let into = matches!(ask, bag::Ask::Deposit { .. });
            let mut banked = workshop.banked_of(*whose);
            let done = plot_for(*whose, body, holds, towns).ok_or(bag::No::None).and_then(|stands| {
                if into {
                    bag::deposit(body.coins, &mut banked, &stands, *id, *coins)
                } else {
                    bag::withdraw(body.coins, &mut banked, &stands, *id, *coins)
                }
            });
            let into = if into { i64::from(*coins) } else { -i64::from(*coins) };
            match done {
                Ok(_) if bank.kept() => {
                    // The database's to do, which reads and writes the piggy
                    // bank's coins in the same transaction: whoever else is
                    // putting coins in or taking them out meanwhile is
                    // counted too.
                    let why = if into > 0 { "put coins in a piggy bank" } else { "took coins out of a piggy bank" };
                    bank.piggy(who, *whose, *id, into, why);
                    *workshop.pending.entry((*whose, *id)).or_insert(0) += 1;
                    holds.dealing = Some(Dealing {
                        after: holds.bag.clone(),
                        by,
                        piggy: Some((*whose, *id, into)),
                        works: None,
                    });
                    return Came::Waits;
                }
                Ok(left) => {
                    workshop.bank(*whose, *id, banked.of(*id));
                    body.coins = left;
                    if let Some(client) = body.client {
                        tell(tells, client, Tell::Balance(left));
                        tell(tells, client, Tell::Bag(bag::Tell::Coins(-into)));
                    }
                    Came::Banked(*whose)
                }
                Err(no) => {
                    debug!("{who}: {ask:?} was not done: {no:?}");
                    Came::Nothing
                }
            }
        }
    };
    match worked {
        // What works there and the bag of whoever worked it, together.
        Some((whose, bag_too)) => {
            let workings = kept_workings(&workshop.of(whose));
            bank.keep_workings(whose, workings, bag_too.then(|| (who, kept(&holds.bag, &holds.paints))));
        }
        None if matches!(came, Came::Plot | Came::Paint) => bank.keep_bag(who, kept(&holds.bag, &holds.paints)),
        None => {}
    }
    if !bank.kept() {
        remembered.0.insert(who, (holds.bag.clone(), holds.paints.clone()));
    }
    answer(by, body, holds, (watchers, colourers, workers), workshop, tells);
    if let Some(stack) = got
        && body.client == Some(by)
    {
        tell(tells, by, Tell::Bag(bag::Tell::Got(stack)));
    }
    came
}

/// Tells the device `by` its bag as it stands, in answer to something it
/// asked: one more of its asks answered; and, if it asked for colours, the
/// colours on its plot after it, and if it asked what works, what works
/// there. Not if it has gone, or is no longer the device playing this body.
fn answer(
    by: Entity,
    body: &Body,
    holds: &Holds,
    (watchers, colourers, workers): Listeners,
    workshop: &Workshop,
    tells: &mut MessageWriter<ToClients<Tell>>,
) {
    let Some(asked) = watchers.0.get_mut(&by) else {
        return;
    };
    *asked += 1;
    if body.client == Some(by) {
        tell_its_own(by, *asked, body.who.0, holds, (colourers, workers), workshop, tells);
    }
}

/// Tells `device` its own bag as it stands, with `asked` of its asks
/// answered, and after it, if it asked for colours, the colours on its
/// plot, which is `who`'s; and, if it asked, what works there.
fn tell_its_own(
    device: Entity,
    asked: u32,
    who: u64,
    holds: &Holds,
    (colourers, workers): (&Colourers, &Workers),
    workshop: &Workshop,
    tells: &mut MessageWriter<ToClients<Tell>>,
) {
    tell(
        tells,
        device,
        Tell::Bag(bag::Tell::Yours {
            asked,
            bag: holds.bag.clone(),
        }),
    );
    if colourers.0.contains(&device) {
        tell(
            tells,
            device,
            Tell::Bag(bag::Tell::Painted {
                who,
                asked,
                paints: holds.paints.0.clone(),
            }),
        );
    }
    if workers.works.contains(&device) {
        tell(tells, device, Tell::Bag(bag::Tell::Workings { who, workings: workshop.of(who) }));
    }
    if workers.banks.contains(&device) {
        tell(tells, device, Tell::Bag(bag::Tell::Banked { who, banked: workshop.banked_of(who) }));
    }
}

/// Tells `device` what stands on `who`'s plot, if `stands` says, and, if it
/// asked for colours, what of it is painted, and if it asked what works
/// there, that.
#[allow(clippy::too_many_arguments)]
fn tell_of_a_plot(
    device: Entity,
    who: u64,
    stands: Option<&[Standing]>,
    paints: &[Paint],
    (colourers, workers): (&Colourers, &Workers),
    workshop: &Workshop,
    tells: &mut MessageWriter<ToClients<Tell>>,
) {
    if let Some(stands) = stands {
        tell(
            tells,
            device,
            Tell::Bag(bag::Tell::Theirs {
                who,
                stands: stands.to_vec(),
            }),
        );
    }
    if colourers.0.contains(&device) {
        tell(
            tells,
            device,
            Tell::Bag(bag::Tell::Painted {
                who,
                asked: 0,
                paints: paints.to_vec(),
            }),
        );
    }
    if workers.works.contains(&device) {
        tell(tells, device, Tell::Bag(bag::Tell::Workings { who, workings: workshop.of(who) }));
    }
    if workers.banks.contains(&device) {
        tell(tells, device, Tell::Bag(bag::Tell::Banked { who, banked: workshop.banked_of(who) }));
    }
}

/// The devices of everyone seated in `channel` but `but`, which asked to be
/// told of bags.
fn others_watching(
    towns: &Towns,
    channel: u16,
    but: Entity,
    watchers: &Watchers,
    client_of: impl Fn(Entity) -> Option<Entity>,
) -> Vec<Entity> {
    towns
        .seated(channel)
        .into_iter()
        .filter(|&(_, body)| body != but)
        .filter_map(|(_, body)| client_of(body))
        .filter(|client| watchers.0.contains_key(client))
        .collect()
}

/// Who `body` is, for the name on its land: its account's own member, and
/// `member`, the one it has on, only if it has no account. A game may have
/// a body called otherwise for as long as it is in it (by their rank, since
/// 2026-12-03, `rank::call_by_rank`; someone else altogether in Blend In,
/// `players::Disguised`), and a sign says whose land it is, not that.
fn own<'a>(accounts: &'a Query<&Account>, body: Entity, member: &'a Member) -> &'a Member {
    accounts.get(body).map_or(member, |account| &account.0)
}

/// What devices ask of their bags.
#[allow(clippy::too_many_arguments)]
fn hear(
    mut asks: MessageReader<FromClient<Ask>>,
    clients: Query<Option<&Plays>, With<ConnectedClient>>,
    mut bodies: Query<(&mut Body, &mut Holds, &Member)>,
    accounts: Query<&Account>,
    mut towns: ResMut<Towns>,
    bank: Res<Bank>,
    (time, mut remembered, mut workshop, mut running): (Res<Time>, ResMut<Remembered>, ResMut<Workshop>, ResMut<Running>),
    (mut watchers, mut colourers, mut workers): (ResMut<Watchers>, ResMut<Colourers>, ResMut<Workers>),
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    let now = time.elapsed_secs_f64();
    for ask in asks.read() {
        let Ask::Bag(asked) = &ask.message else {
            continue;
        };
        let Some(client) = ask.client_id.entity() else {
            continue;
        };
        let Ok(plays) = clients.get(client) else {
            continue;
        };
        if matches!(asked, bag::Ask::Watch | bag::Ask::Colours | bag::Ask::Workings | bag::Ask::Banked) {
            // Told from here on: its own bag and its channel's plots as it
            // sits down, which is now if it sits there already; and, having
            // asked for them, their colours, what works on them and the
            // coins in their piggy banks.
            *watchers.0.entry(client).or_insert(0) += 1;
            if *asked == bag::Ask::Colours {
                colourers.0.insert(client);
            }
            if *asked == bag::Ask::Workings {
                workers.works.insert(client);
            }
            if *asked == bag::Ask::Banked {
                workers.banks.insert(client);
            }
            if let Some(&Plays(body)) = plays
                && let Ok((body_of, ..)) = bodies.get(body)
                && let Room::Town(channel) = body_of.room
            {
                towns.announce(channel, body);
            }
            continue;
        }
        let Some(&Plays(body)) = plays else {
            // Not let in yet: there is no bag to ask anything of. Counted
            // all the same, so that the device's count and this one agree.
            if let Some(count) = watchers.0.get_mut(&client) {
                *count += 1;
            }
            continue;
        };
        let Ok((mut body_of, mut holds, member)) = bodies.get_mut(body) else {
            continue;
        };
        // One thing at a time: behind whatever of theirs is at the
        // database, and whatever waits behind that.
        if holds.dealing.is_some() {
            holds.waiting.push_back((client, asked.clone()));
            continue;
        }
        let (who, room) = (member.id, body_of.room);
        let came = act(
            asked,
            client,
            &mut body_of,
            &mut holds,
            &bank,
            &mut remembered,
            (&towns, &mut workshop, &mut running, now),
            (&mut watchers, &colourers, &workers),
            &mut tells,
        );
        if came == Came::Plot {
            // The town knows of it at once, for whoever uses what works
            // there next (`plot_for`): under who their account is, never
            // who a game has their body called (`own`).
            towns.record(holds.lot(own(&accounts, body, member)));
        }
        let plot = (holds.bag.stands.clone(), holds.paints.0.clone());
        let told = (&*watchers, &*colourers, &*workers);
        tell_what_came(came, &towns, room, body, who, (&plot.0, &plot.1), told, &workshop, &bodies, &mut tells);
    }
}

/// Tells everyone in the channel of `body`, whose device asked to be told,
/// what came of something `who` asked of their bag (`came`), what stands on
/// their plot and its colours being `plot`: everyone else what stands there
/// and what of it is painted, as either changed; everyone, `who` too, what
/// works on a plot whose workings changed, that a sink was run, and the
/// coins in the piggy banks of a plot where they changed.
#[allow(clippy::too_many_arguments)]
fn tell_what_came(
    came: Came,
    towns: &Towns,
    room: Room,
    body: Entity,
    who: u64,
    (stands, paints): (&[Standing], &[Paint]),
    (watchers, colourers, workers): (&Watchers, &Colourers, &Workers),
    workshop: &Workshop,
    bodies: &Query<(&mut Body, &mut Holds, &Member)>,
    tells: &mut MessageWriter<ToClients<Tell>>,
) {
    let Room::Town(channel) = room else {
        return;
    };
    let client_of = |other: Entity| bodies.get(other).ok().and_then(|(other, ..)| other.client);
    match came {
        Came::Plot | Came::Paint => {
            let stands = (came == Came::Plot).then_some(stands);
            for device in others_watching(towns, channel, body, watchers, client_of) {
                tell_of_a_plot(device, who, stands, paints, (colourers, workers), workshop, tells);
            }
        }
        Came::Works(whose) => {
            let workings = workshop.of(whose);
            for (_, other) in towns.seated(channel) {
                if let Some(device) = client_of(other)
                    && workers.works.contains(&device)
                {
                    tell(tells, device, Tell::Bag(bag::Tell::Workings { who: whose, workings: workings.clone() }));
                }
            }
        }
        Came::Ran(whose, id) => {
            for (_, other) in towns.seated(channel) {
                if let Some(device) = client_of(other)
                    && workers.works.contains(&device)
                {
                    tell(tells, device, Tell::Bag(bag::Tell::Ran { who: whose, id }));
                }
            }
        }
        Came::Banked(whose) => {
            let banked = workshop.banked_of(whose);
            for (_, other) in towns.seated(channel) {
                if let Some(device) = client_of(other)
                    && workers.banks.contains(&device)
                {
                    tell(tells, device, Tell::Bag(bag::Tell::Banked { who: whose, banked: banked.clone() }));
                }
            }
        }
        Came::Nothing | Came::Waits => {}
    }
}

/// A purchase or a sale has been through the database (or a floor
/// unlocked, or a house changed that its owner is paid back for): if it
/// went through, the body's bag and coins are what it left them, and its
/// device is told what it has; either way the device that asked is
/// answered, and whatever was asked of the bag meanwhile is done now, in
/// order, up to the next purchase or sale, which goes to the database in
/// its turn.
#[allow(clippy::too_many_arguments)]
fn dealt(
    mut dealt: MessageReader<Dealt>,
    everyone: Res<Everyone>,
    mut bodies: Query<(&mut Body, &mut Holds, &Member)>,
    accounts: Query<&Account>,
    mut towns: ResMut<Towns>,
    bank: Res<Bank>,
    (time, mut remembered, mut workshop, mut running): (Res<Time>, ResMut<Remembered>, ResMut<Workshop>, ResMut<Running>),
    (mut watchers, colourers, workers): (ResMut<Watchers>, Res<Colourers>, Res<Workers>),
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    let now = time.elapsed_secs_f64();
    for answered in dealt.read() {
        let Some(&body) = everyone.0.get(&Who(answered.id)) else {
            continue;
        };
        let Ok((mut body_of, mut holds, member)) = bodies.get_mut(body) else {
            continue;
        };
        let Some(dealing) = holds.dealing.take() else {
            continue;
        };
        let mut came = Vec::new();
        if let Some((whose, id, _)) = dealing.piggy
            && let Some(pending) = workshop.pending.get_mut(&(whose, id))
        {
            *pending -= 1;
            if *pending == 0 {
                workshop.pending.remove(&(whose, id));
            }
        }
        if let Some(left) = answered.left {
            // A house changed: what stands on the plot is other than it
            // was, the colours of whatever went back into the bag go, and
            // what works there is as it is without what went back, kept now
            // that the bag is (a server stopped between the two has the
            // bag, and lets go of what was kept in nothing that stands).
            let changed = holds.bag.stands != dealing.after.stands;
            holds.bag = dealing.after;
            if changed {
                let Holds { bag, paints, .. } = &mut *holds;
                paints.fit(&bag.stands);
                towns.record(holds.lot(own(&accounts, body, member)));
                came.push(Came::Plot);
            }
            if let Some(works) = dealing.works
                && works != workshop.of(answered.id)
            {
                bank.keep_workings(answered.id, kept_workings(&works), None);
                workshop.works.insert(answered.id, works);
            }
            body_of.coins = left;
            if let Some(client) = body_of.client {
                tell(&mut tells, client, Tell::Balance(left));
            }
            // Coins into a piggy bank or out: in it as the database says, and
            // said to whoever's they were, and to the channel.
            if let (Some((whose, id, into)), Some(now)) = (dealing.piggy, answered.bank) {
                workshop.bank(whose, id, now);
                if let Some(client) = body_of.client {
                    tell(&mut tells, client, Tell::Bag(bag::Tell::Coins(-into)));
                }
                came.push(Came::Banked(whose));
            }
        }
        answer(dealing.by, &body_of, &holds, (&mut watchers, &colourers, &workers), &workshop, &mut tells);
        let (who, room) = (member.id, body_of.room);
        while holds.dealing.is_none() {
            let Some((by, asked)) = holds.waiting.pop_front() else {
                break;
            };
            let one = act(
                &asked,
                by,
                &mut body_of,
                &mut holds,
                &bank,
                &mut remembered,
                (&towns, &mut workshop, &mut running, now),
                (&mut watchers, &colourers, &workers),
                &mut tells,
            );
            if one == Came::Plot {
                towns.record(holds.lot(own(&accounts, body, member)));
            }
            came.push(one);
        }
        // What stands and its colours once, as they are after all of it;
        // each change to what works, each sink and each piggy bank, as it
        // came.
        let plot = if came.contains(&Came::Plot) {
            Some(Came::Plot)
        } else {
            came.contains(&Came::Paint).then_some(Came::Paint)
        };
        let rest = came.into_iter().filter(|came| matches!(came, Came::Works(_) | Came::Ran(..) | Came::Banked(_)));
        let stood = (holds.bag.stands.clone(), holds.paints.0.clone());
        for one in plot.into_iter().chain(rest) {
            let told = (&*watchers, &*colourers, &*workers);
            tell_what_came(one, &towns, room, body, who, (&stood.0, &stood.1), told, &workshop, &bodies, &mut tells);
        }
    }
}

/// As anyone sits down in a channel of the town, come new or back from a
/// game: their device, if it asked to be told, is told its own bag, and
/// what stands on every other plot of the channel: on those of everyone
/// else of it, in the town or away, out of their own bags, and on those
/// nobody of it has, as the land that fills each has it
/// (`Towns::lots_in`). And everyone else who is in the town there, whose
/// device asked, is told what stands on the newcomer's. Each plot is told
/// of whether or not anything stands on it: a device may have been told
/// otherwise of the same owner before, their land having filled a plot
/// while they were not here. And as a plot is filled with something else
/// (`Towns::take_news`), everyone in the town there is told what stands
/// on it now. A device that asked for colours is told those of each plot
/// it is told of, its own too, after what stands there, and one that asked
/// what works, what works there. Whose each plot is has been said already
/// this tick (`players::tell_channels`).
fn seat_news(
    mut towns: ResMut<Towns>,
    bodies: Query<(&Body, &Holds, &Member)>,
    (watchers, colourers, workers): (Res<Watchers>, Res<Colourers>, Res<Workers>),
    workshop: Res<Workshop>,
    mut tells: MessageWriter<ToClients<Tell>>,
) {
    if !towns.has_sat() && !towns.has_news() {
        return;
    }
    let listening = (&*colourers, &*workers);
    for (channel, newcomer) in towns.take_sat() {
        let Ok((body, holds, member)) = bodies.get(newcomer) else {
            continue;
        };
        let held = towns.held_in(channel);
        let others = || {
            held.iter()
                .filter(|&&(_, other, _)| other != newcomer)
                .filter_map(|&(_, other, away)| Some((bodies.get(other).ok()?, away)))
        };
        if let Some(client) = body.client
            && let Some(&asked) = watchers.0.get(&client)
        {
            tell_its_own(client, asked, member.id, holds, listening, &workshop, &mut tells);
            for ((_, theirs, other), _) in others() {
                tell_of_a_plot(client, other.id, Some(&theirs.bag.stands), &theirs.paints.0, listening, &workshop, &mut tells);
            }
            for lot in towns.lots_in(channel) {
                tell_of_a_plot(client, lot.who, Some(&lot.stands), &lot.paints, listening, &workshop, &mut tells);
            }
        }
        for ((other, ..), away) in others() {
            if !away
                && let Some(device) = other.client
                && watchers.0.contains_key(&device)
            {
                tell_of_a_plot(device, member.id, Some(&holds.bag.stands), &holds.paints.0, listening, &workshop, &mut tells);
            }
        }
    }
    for (channel, lot) in towns.take_news() {
        for (_, body) in towns.seated(channel) {
            if let Ok((body, ..)) = bodies.get(body)
                && let Some(device) = body.client
                && watchers.0.contains_key(&device)
            {
                tell_of_a_plot(device, lot.who, Some(&lot.stands), &lot.paints, listening, &workshop, &mut tells);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use roundtown_net::At;
    use roundtown_net::bag::{CAR, FIRST_CAR, LAMP, Shape};

    use super::*;

    fn here() -> At {
        At::Ground {
            x: 3.25,
            y: 0.0,
            z: -4.5,
            yaw: 0.785,
        }
    }

    #[test]
    fn a_bag_is_kept_as_a_document_and_read_back_as_it_was() {
        let mut bag = Bag::new();
        bag.buy("singlebed", 1_000).unwrap();
        bag.put(4, LAMP, here()).unwrap();
        bag.put(5, "singlebed", At::Wall { wall: 1, along: -2.5, up: 1.1, face: -1 }).unwrap();
        let mut paints = Paints::default();
        paints.set(&bag.stands, 4, "lampostbody", [20, 40, 250]).unwrap();
        paints.set(&bag.stands, 5, "blanket", [255, 255, 0]).unwrap();
        let document = kept(&bag, &paints);
        assert!(document.contains("streetlamp") && !document.contains("gems"), "{document}");
        assert!(document.contains("lampostbody"), "{document}");
        assert_eq!(read(10, Some(&document)), (bag.clone(), paints));
        // The gems are the account's own column, whatever the document was
        // written with.
        assert_eq!(read(3, Some(&document)).0.gems, 3);
        // An account that has kept nothing has what everyone began with
        // until 2026-12-15, the red sports car among it: one made since has
        // its bag kept as it is made (`login::account_of`).
        assert_eq!(read(10, None), (Bag::of_an_old_account(), Paints::default()));
        assert_eq!(read(7, None).0, Bag { gems: 7, ..Bag::of_an_old_account() });
        assert_eq!(read(10, Some(&kept(&Bag::new(), &Paints::default()))).0, Bag::new());
        // One that will not read is begun afresh, and one kept wrongly put
        // right.
        assert_eq!(read(10, Some("{not json")).0, Bag::new());
        let wrong = r#"{"owned":[["a_castle",2],["streetlamp",1]],"stands":[{"id":1,"kind":"a_castle","at":{"Ground":{"x":0.0,"y":0.0,"z":0.0,"yaw":0.0}}}]}"#;
        let (put_right, painted) = read(10, Some(wrong));
        assert_eq!(put_right.owned, vec![(LAMP.to_string(), 1)]);
        assert!(put_right.stands.is_empty());
        // A bag kept before there were colours has none, and reads as it
        // did.
        assert!(painted.0.is_empty());
        let before = r#"{"owned":[["streetlamp",1]],"stands":[{"id":4,"kind":"streetlamp","at":{"Ground":{"x":3.25,"y":0.0,"z":-4.5,"yaw":0.785}}}]}"#;
        let (old, none) = read(10, Some(before));
        assert_eq!((old.stands.len(), none), (1, Paints::default()));
        // And colours kept of what does not stand are let go of.
        let stray = r#"{"owned":[["streetlamp",1]],"stands":[],"paints":[{"id":4,"part":"lampostbody","colour":[1,2,3]}]}"#;
        assert_eq!(read(10, Some(stray)).1, Paints::default());
    }

    #[test]
    fn the_house_of_a_plot_is_kept_among_what_is_owned_with_the_floors_unlocked() {
        let mut bag = Bag::new();
        bag.unlock(Shape::Square, 2, 5_000).unwrap();
        bag.unlock(Shape::Flat, 2, 5_000).unwrap();
        bag.unlock(Shape::Flat, 3, 5_000).unwrap();
        assert_eq!(bag::choose(&mut bag, &mut Workings::default(), &Banked::default(), Shape::Square, 2, &[], &[]), Ok(Some(0)));
        bag.put(9, LAMP, here()).unwrap();
        let mut paints = Paints::default();
        paints.set(&bag.stands, 1, "plain_wall@2", [1, 2, 3]).unwrap();
        let document = kept(&bag, &paints);
        assert!(document.contains(r#"["square_house_two_floor",1]"#), "{document}");
        assert!(document.contains(r#""floors":{"square":2,"flat":3}"#), "{document}");
        // Read back, it is as it was: the house standing, not owned.
        let (read_back, painted) = read(10, Some(&document));
        assert_eq!((&read_back, &painted), (&bag, &paints));
        assert_eq!(read_back.count("square_house_two_floor"), 0);
        // And kept again, the same document: as often as it is read.
        assert_eq!(kept(&read_back, &painted), document);
        // As a server of before 2026-12-06 read it: everything that stands
        // is owned, the house too, so that it lets go of nothing.
        let was: Kept = serde_json::from_str(&document).unwrap();
        for stood in &was.stands {
            assert!(was.owned.iter().any(|(kind, count)| *kind == stood.kind && *count >= 1), "{} stands unowned", stood.kind);
        }
    }

    /// A bag as it was kept before 2026-12-06: what was owned, what stood
    /// and what was painted, and nothing of floors.
    fn kept_before(owned: &[(&str, u16)], stands: &[Standing], paints: &Paints) -> String {
        serde_json::json!({ "owned": owned, "stands": stands, "paints": paints }).to_string()
    }

    fn stand(id: u32, kind: &str, at: At) -> Standing {
        Standing { id, kind: kind.into(), at }
    }

    fn on_the_floor(x: f32, y: f32) -> At {
        At::Ground { x, y, z: 0.5, yaw: 0.0 }
    }

    /// A Square House of three floors standing, a bed on each floor and a
    /// door in it, the wall of its second floor painted and a blanket; two
    /// spare houses and one bought with gems in the bag.
    fn three_floors_and_spares() -> (String, Vec<Standing>, Paints) {
        let stands = vec![
            stand(1, "square_house_three_floor", At::Ground { x: 1.0, y: 0.0, z: 2.0, yaw: 0.5 }),
            stand(2, "singlebed", on_the_floor(1.0, 0.1)),
            stand(3, "singlebed", on_the_floor(1.0, 5.1)),
            stand(4, "singlebed", on_the_floor(1.0, 10.1)),
            stand(5, "classic_door", At::Wall { wall: 0, along: 0.5, up: 0.1, face: 1 }),
        ];
        let paints = Paints(vec![
            Paint { id: 1, part: "plain_wall@2".into(), colour: [10, 20, 30] },
            Paint { id: 3, part: "blanket".into(), colour: [1, 2, 3] },
        ]);
        let owned = [
            (LAMP, 1),
            ("singlebed", 3),
            ("classic_door", 1),
            ("square_house", 1),
            ("square_house_roofless_two_floor", 1),
            ("square_house_three_floor", 1),
            ("square_house_five_floor", 1),
            (CAR, 1),
        ];
        (kept_before(&owned, &stands, &paints), stands, paints)
    }

    #[test]
    fn a_bag_from_before_keeps_its_house_and_everything_in_it_and_is_paid_back_every_house_in_the_bag() {
        let (document, stands, paints) = three_floors_and_spares();
        let settling = settling(&document, None).unwrap().expect("a bag from before");
        // 50 for the Square House and 150 for the Roof Terrace House of two
        // floors; 50 gems for the Square House of five.
        assert!(settling.from_before);
        assert_eq!((settling.settled.coins, settling.settled.gems), (200, 50));
        assert_eq!(settling.floors, Floors { square: 3, flat: 1 });
        assert_eq!(settling.workings, None);
        assert!(settling.let_go.is_empty(), "{:?}", settling.let_go);
        assert_eq!(
            settling.says(),
            "200 coins and 50 gems paid back for square_house x1, square_house_five_floor x1, square_house_roofless_two_floor x1; square_house_three_floor stands; floors unlocked: square 3, flat 1"
        );
        // Kept, it is everything that stood, where it stood, painted as it
        // was; nothing owned of houses but the one that stands, as kept;
        // and everything else owned as it was.
        let (bag, painted) = read(7, Some(&settling.bag));
        assert_eq!((&bag.stands, &painted, bag.floors, bag.gems), (&stands, &paints, Floors { square: 3, flat: 1 }, 7));
        assert_eq!(bag.owned, vec![(LAMP.to_string(), 1), ("singlebed".to_string(), 3), ("classic_door".to_string(), 1), (CAR.to_string(), 1)]);
        // Settled again, there is nothing to do: not a coin more.
        assert_eq!(super::settling(&settling.bag, None), Ok(None));
    }

    #[test]
    fn bags_from_before_with_no_house_standing_a_wide_roof_house_and_no_house_at_all() {
        // Nothing standing but a lamp, and four houses in the bag.
        let lamp = [stand(4, LAMP, here())];
        let four = kept_before(
            &[(LAMP, 1), ("square_house", 2), ("square_house_ten_floor", 1), ("square_house_roofless_seven_floor", 1), (CAR, 1)],
            &lamp,
            &Paints::default(),
        );
        let settling = super::settling(&four, None).unwrap().unwrap();
        assert_eq!((settling.settled.coins, settling.settled.gems, settling.settled.house.clone()), (100_100, 125, None));
        assert_eq!(settling.floors, Floors::default());
        let (bag, _) = read(10, Some(&settling.bag));
        assert_eq!((bag.owned.clone(), bag.stands.clone(), bag.house()), (Bag::of_an_old_account().owned, lamp.to_vec(), None));
        assert_eq!(super::settling(&settling.bag, None), Ok(None));
        // A Wide Roof House standing with a bed and a door in it, and
        // another in the bag: 50 for the one in the bag; the one that
        // stands stays as it is, to be paid back the day it is changed.
        let wide = [stand(1, bag::WIDE_ROOF, bag::MIDDLE), stand(2, "singlebed", on_the_floor(1.0, 0.1)), stand(3, "glass_door", At::Wall { wall: 1, along: 0.0, up: 0.1, face: 1 })];
        let document = kept_before(&[(bag::WIDE_ROOF, 2), ("singlebed", 1), ("glass_door", 1)], &wide, &Paints::default());
        let settling = super::settling(&document, None).unwrap().unwrap();
        assert_eq!((settling.settled.coins, settling.settled.gems, settling.settled.house.as_deref()), (50, 0, Some(bag::WIDE_ROOF)));
        assert_eq!(settling.floors, Floors::default());
        let (bag, _) = read(10, Some(&settling.bag));
        assert_eq!((bag.stands.clone(), bag.count(bag::WIDE_ROOF)), (wide.to_vec(), 0));
        assert_eq!(super::settling(&settling.bag, None), Ok(None));
        // No house at all: kept again with a floor of each shape to
        // choose, nothing paid, nothing else changed; and then left alone.
        let plain = kept_before(&[(LAMP, 1), (CAR, 1)], &lamp, &Paints::default());
        let settling = super::settling(&plain, None).unwrap().unwrap();
        assert!(settling.from_before && settling.settled.is_nothing() && settling.let_go.is_empty());
        assert_eq!(settling.says(), "nothing to pay back; no house stands; floors unlocked: square 1, flat 1");
        assert_eq!(read(10, Some(&settling.bag)), read(10, Some(&plain)));
        assert_eq!(super::settling(&settling.bag, None), Ok(None));
        // One that will not read is left as it is, and said.
        assert!(super::settling("{not json", None).is_err());
    }

    #[test]
    fn a_house_put_away_in_a_cabinet_is_paid_back_to_whose_plot_it_is_on_and_one_left_in_a_bag_since_too() {
        // A cabinet standing with two houses and a doll in it.
        let stands = [stand(1, "square_house", bag::MIDDLE), stand(2, "cabinet", on_the_floor(2.0, 0.1))];
        let document = kept_before(&[("square_house", 1), ("cabinet", 1)], &stands, &Paints::default());
        let works = Workings {
            held: vec![bag::Held {
                id: 2,
                slots: vec![
                    Some(bag::Stack { kind: "square_house_four_floor".into(), count: 2 }),
                    Some(bag::Stack { kind: "doll".into(), count: 1 }),
                ],
            }],
            lit: Vec::new(),
        };
        let settling = super::settling(&document, Some(&kept_workings(&works))).unwrap().unwrap();
        assert_eq!((settling.settled.coins, settling.settled.gems), (2_000, 0));
        assert_eq!(settling.settled.paid, [("square_house_four_floor".to_string(), 2)]);
        // What works there is kept without them, the doll where it was.
        let after: Workings = serde_json::from_str(settling.workings.as_deref().expect("what works there, changed")).unwrap();
        assert_eq!(after.slots(2)[1], Some(bag::Stack { kind: "doll".into(), count: 1 }));
        assert!(after.slots(2).iter().flatten().all(|stack| !bag::is_house(&stack.kind)));
        // Settled again with what was kept of both: nothing.
        assert_eq!(super::settling(&settling.bag, settling.workings.as_deref()), Ok(None));
        // With nothing of houses in it, what works there is left as it is.
        let dolls = Workings { held: vec![bag::Held { id: 2, slots: vec![Some(bag::Stack { kind: "doll".into(), count: 3 })] }], lit: Vec::new() };
        assert_eq!(super::settling(&document, Some(&kept_workings(&dolls))).unwrap().unwrap().workings, None);
        // And what works there that will not read is left as it is.
        assert_eq!(super::settling(&document, Some("{not json")).unwrap().unwrap().workings, None);
        // A bag kept since with a house lying in it, which nothing puts
        // there: paid back all the same, and then there is none.
        let mut since: Kept = serde_json::from_str(&settling.bag).unwrap();
        since.owned.push(("square_house_six_floor".into(), 1));
        since.owned.push(("square_house".into(), 2));
        let since = serde_json::to_string(&since).unwrap();
        let again = super::settling(&since, None).unwrap().expect("a house lying in a bag");
        assert!(!again.from_before);
        assert_eq!((again.settled.coins, again.settled.paid.clone()), (2_600, vec![("square_house".to_string(), 2), ("square_house_six_floor".to_string(), 1)]));
        assert_eq!(read(0, Some(&again.bag)).0.stands, stands);
        assert_eq!(super::settling(&again.bag, None), Ok(None));
        // What was never read is said, and is not in the bag as it is kept:
        // a kind there is not, and something standing that was not owned.
        let odd = kept_before(&[("a_castle", 2), (LAMP, 1)], &[stand(1, "singlebed", here()), stand(2, LAMP, here())], &Paints::default());
        let settling = super::settling(&odd, None).unwrap().unwrap();
        assert_eq!(settling.let_go, ["2 of a_castle owned", "the singlebed standing under 1"]);
        assert!(settling.says().ends_with("; NOT READ, AS IT WAS NOT BEFORE: 2 of a_castle owned, the singlebed standing under 1"), "{}", settling.says());
    }

    /// A server with no database, one channel of the town, and `people`
    /// seated in it, each on a device that has asked to be told of bags:
    /// their bodies and their devices, in order.
    fn town(people: u64) -> (App, Vec<Entity>, Vec<Entity>) {
        let mut app = App::new();
        app.add_message::<ToClients<Tell>>()
            .add_message::<FromClient<Ask>>()
            .add_message::<Dealt>()
            .insert_resource(Bank::Memory)
            .init_resource::<Towns>()
            .init_resource::<Everyone>()
            .init_resource::<Watchers>()
            .init_resource::<Colourers>()
            .init_resource::<Remembered>()
            .init_resource::<Workshop>()
            .init_resource::<Workers>()
            .init_resource::<Running>()
            .init_resource::<Time>();
        let (mut bodies, mut devices) = (Vec::new(), Vec::new());
        for n in 0..people {
            let body = app.world_mut().spawn_empty().id();
            let device = app.world_mut().spawn((ConnectedClient { max_size: 1_200 }, Plays(body))).id();
            let who = Who(100 + n);
            let (channel, seat) = app.world_mut().resource_mut::<Towns>().sit(body, who.0, None);
            app.world_mut().entity_mut(body).insert((
                Body::person(device, who, Room::Town(channel), seat, Some(channel), 1_000, 0.0),
                Holds::holding(Bag::new()),
                Member {
                    id: who.0,
                    name: format!("p{n}"),
                    look: "boy".into(),
                    ai: false,
                },
            ));
            app.world_mut().resource_mut::<Everyone>().0.insert(who, body);
            app.world_mut().resource_mut::<Watchers>().0.insert(device, 1);
            bodies.push(body);
            devices.push(device);
        }
        (app, bodies, devices)
    }

    /// What `device` has been told since this was last asked.
    fn told(app: &mut App, device: Entity) -> Vec<Tell> {
        let mut all = app.world_mut().resource_mut::<Messages<ToClients<Tell>>>();
        let (mut theirs, mut rest) = (Vec::new(), Vec::new());
        for told in all.drain() {
            if matches!(told.targets, SendTargets::Single(ClientId::Client(to)) if to == device) {
                theirs.push(told.message);
            } else {
                rest.push(told);
            }
        }
        for told in rest {
            all.write(told);
        }
        theirs
    }

    fn ask(app: &mut App, device: Entity, ask: bag::Ask) {
        app.world_mut().write_message(FromClient {
            client_id: ClientId::Client(device),
            message: Ask::Bag(ask),
        });
        app.world_mut().run_system_once(hear).unwrap();
        // A system run once reads from the first of what is there.
        app.world_mut().resource_mut::<Messages<FromClient<Ask>>>().clear();
    }

    /// The database's answer to a purchase or a sale, as its thread would
    /// give it.
    fn answer_the_deal(app: &mut App, left: Option<u32>) {
        app.world_mut().write_message(Dealt { id: 100, left, bank: None });
        app.world_mut().run_system_once(dealt).unwrap();
        app.world_mut().resource_mut::<Messages<Dealt>>().clear();
    }

    fn bag_of(app: &App, body: Entity) -> Bag {
        app.world().get::<Holds>(body).unwrap().bag.clone()
    }

    /// What a device has been told stands on plots, each owner and how
    /// many things, in order: those of the channel's own people, and how
    /// many plots filled with made-up land beside.
    fn plots_told(told: &[Tell]) -> (Vec<(u64, usize)>, usize) {
        let all: Vec<(u64, usize)> = told
            .iter()
            .filter_map(|tell| match tell {
                Tell::Bag(bag::Tell::Theirs { who, stands }) => Some((*who, stands.len())),
                _ => None,
            })
            .collect();
        let made_up = all.iter().filter(|(who, _)| roundtown_net::land::is_premade(*who)).count();
        (all.into_iter().filter(|(who, _)| !roundtown_net::land::is_premade(*who)).collect(), made_up)
    }

    #[test]
    fn whoever_sits_down_is_told_their_bag_and_every_plot_about_them_and_they_of_theirs() {
        let (mut app, bodies, devices) = town(3);
        // The second has a lamp standing; nobody else anything.
        app.world_mut().get_mut::<Holds>(bodies[1]).unwrap().bag.put(1, LAMP, here()).unwrap();
        app.world_mut().run_system_once(seat_news).unwrap();
        // The first: its own bag; then, as it sat among them, the plots of
        // the other two, the bare one too, and of none of the 45 others,
        // which no made-up land fills (`premade::FILLS`); and once more of
        // each of the two, as each sat down in turn: all three sat in the
        // one tick here.
        let first = told(&mut app, devices[0]);
        assert!(matches!(&first[0], Tell::Bag(bag::Tell::Yours { asked: 1, bag }) if *bag == Bag::new()), "{:?}", first[0]);
        assert_eq!(plots_told(&first), (vec![(101, 1), (102, 0), (101, 1), (102, 0)], 0));
        // The second: its own bag, the lamp standing, and everyone else's
        // plot, never its own.
        let second = told(&mut app, devices[1]);
        assert!(second.iter().any(|tell| matches!(tell, Tell::Bag(bag::Tell::Yours { bag, .. }) if bag.stands.len() == 1)));
        assert_eq!(plots_told(&second), (vec![(100, 0), (100, 0), (102, 0), (102, 0)], 0));
        // The third the same.
        let third = told(&mut app, devices[2]);
        assert!(third.iter().any(|tell| matches!(tell, Tell::Bag(bag::Tell::Yours { bag, .. }) if *bag == Bag::new())));
        assert_eq!(plots_told(&third), (vec![(100, 0), (101, 1), (100, 0), (101, 1)], 0));
        // Nothing more is said until someone sits down again.
        app.world_mut().run_system_once(seat_news).unwrap();
        assert!(told(&mut app, devices[0]).is_empty() && told(&mut app, devices[2]).is_empty());
        // A device that never asked is told nothing of any of it; one that
        // did is told of whoever sits down, whether or not they asked.
        app.world_mut().resource_mut::<Watchers>().0.remove(&devices[2]);
        app.world_mut().resource_mut::<Towns>().announce(0, bodies[1]);
        app.world_mut().resource_mut::<Towns>().announce(0, bodies[2]);
        app.world_mut().run_system_once(seat_news).unwrap();
        assert!(told(&mut app, devices[2]).is_empty());
        assert_eq!(plots_told(&told(&mut app, devices[0])), (vec![(101, 1), (102, 0)], 0));
    }

    #[test]
    fn someone_away_in_a_game_keeps_their_plot_and_a_plot_filled_anew_is_told_to_whoever_is_in_the_town() {
        use roundtown_net::land::Lot;
        let (mut app, bodies, devices) = town(3);
        app.world_mut().get_mut::<Holds>(bodies[1]).unwrap().bag.put(1, LAMP, here()).unwrap();
        app.world_mut().run_system_once(seat_news).unwrap();
        for device in &devices {
            told(&mut app, *device);
        }
        // The second goes into a game, and the third comes back from one:
        // told of every plot again, the second's among them, out of the
        // bag of whoever is away; and whoever is away is told nothing.
        app.world_mut().resource_mut::<Towns>().away(bodies[1]);
        app.world_mut().resource_mut::<Towns>().announce(0, bodies[2]);
        app.world_mut().run_system_once(seat_news).unwrap();
        assert_eq!(plots_told(&told(&mut app, devices[2])), (vec![(100, 0), (101, 1)], 0));
        assert!(told(&mut app, devices[1]).is_empty());
        assert_eq!(plots_told(&told(&mut app, devices[0])), (vec![(102, 0)], 0));
        // The third's body is gone, their land with a lamp on it: kept on
        // their plot as it was, which whoever sits down is told of with the
        // rest.
        let land = Lot {
            who: 102,
            name: "p2".into(),
            look: "boy".into(),
            stands: app.world().get::<Holds>(bodies[1]).unwrap().bag.stands.clone(),
            paints: Vec::new(),
        };
        app.world_mut().resource_mut::<Towns>().leave(bodies[2], Some(land));
        app.world_mut().resource_mut::<Towns>().announce(0, bodies[0]);
        app.world_mut().run_system_once(seat_news).unwrap();
        assert_eq!(plots_told(&told(&mut app, devices[0])), (vec![(101, 1), (102, 1)], 0));
        // Someone new takes a bare plot: no real land had to move, so
        // nobody is told of a plot filled anew.
        let newcomer = app.world_mut().spawn_empty().id();
        app.world_mut().resource_mut::<Towns>().sit(newcomer, 500, None);
        assert!(!app.world().resource::<Towns>().has_news());
    }

    #[test]
    fn buying_and_selling_change_the_coins_and_the_bag_and_are_answered_once_each() {
        let (mut app, bodies, devices) = town(2);
        // A bed for all of 1,000 (Uncommon, since 2026-12-15).
        ask(&mut app, devices[0], bag::Ask::Buy("singlebed".into()));
        assert_eq!(app.world().get::<Body>(bodies[0]).unwrap().coins, 0);
        assert_eq!(bag_of(&app, bodies[0]).count("singlebed"), 1);
        let heard = told(&mut app, devices[0]);
        assert!(matches!(heard[0], Tell::Balance(0)), "{heard:?}");
        assert!(matches!(&heard[1], Tell::Bag(bag::Tell::Yours { asked: 2, bag }) if bag.count("singlebed") == 1), "{heard:?}");
        // Nobody else is told of what someone owns.
        assert!(told(&mut app, devices[1]).is_empty());
        // What cannot be bought is answered all the same, the bag as it was.
        ask(&mut app, devices[0], bag::Ask::Buy(LAMP.into()));
        let heard = told(&mut app, devices[0]);
        assert_eq!(heard.len(), 1, "{heard:?}");
        assert!(matches!(&heard[0], Tell::Bag(bag::Tell::Yours { asked: 3, bag }) if bag.count(LAMP) == 1), "{heard:?}");
        assert_eq!(app.world().get::<Body>(bodies[0]).unwrap().coins, 0);
        // Sold: the car, the Gen everyone begins with since 2026-12-15,
        // for half of five thousand.
        ask(&mut app, devices[0], bag::Ask::Sell(FIRST_CAR.into()));
        assert_eq!(app.world().get::<Body>(bodies[0]).unwrap().coins, 2_500);
        assert!(!bag_of(&app, bodies[0]).has_car());
        let heard = told(&mut app, devices[0]);
        assert!(matches!(heard[0], Tell::Balance(2_500)), "{heard:?}");
        assert!(matches!(&heard[1], Tell::Bag(bag::Tell::Yours { asked: 4, .. })), "{heard:?}");
        // With no database the bag is remembered for when they are back.
        assert!(!app.world().resource::<Remembered>().0[&100].0.has_car());
        // No house is bought (since 2026-12-06), for coins or for gems,
        // whatever there is of either: answered, and nothing changed.
        app.world_mut().get_mut::<Holds>(bodies[0]).unwrap().bag.gems = 60;
        let _ = told(&mut app, devices[0]);
        for house in ["square_house", "square_house_five_floor", bag::WIDE_ROOF] {
            ask(&mut app, devices[0], bag::Ask::Buy(house.into()));
            assert_eq!((bag_of(&app, bodies[0]).count(house), bag_of(&app, bodies[0]).gems), (0, 60));
            assert_eq!(app.world().get::<Body>(bodies[0]).unwrap().coins, 2_500);
            let heard = told(&mut app, devices[0]);
            assert!(matches!(&heard[..], [Tell::Bag(bag::Tell::Yours { bag, .. })] if bag.gems == 60), "{heard:?}");
        }
    }

    #[test]
    fn what_is_stood_on_a_plot_is_told_to_the_channel_and_taken_back_too() {
        let (mut app, bodies, devices) = town(3);
        // The third's device never asked.
        app.world_mut().resource_mut::<Watchers>().0.remove(&devices[2]);
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: LAMP.into(), at: here() });
        assert_eq!(bag_of(&app, bodies[0]).stands.len(), 1);
        let mine = told(&mut app, devices[0]);
        assert!(matches!(&mine[0], Tell::Bag(bag::Tell::Yours { asked: 2, bag }) if bag.free(LAMP) == 0), "{mine:?}");
        assert_eq!(mine.len(), 1);
        let theirs = told(&mut app, devices[1]);
        assert!(
            matches!(&theirs[0], Tell::Bag(bag::Tell::Theirs { who: 100, stands }) if stands.len() == 1 && stands[0].at == here()),
            "{theirs:?}"
        );
        assert!(told(&mut app, devices[2]).is_empty());
        // What cannot be stood, a second lamp, is answered and told to
        // nobody else.
        ask(&mut app, devices[0], bag::Ask::Put { id: 2, kind: LAMP.into(), at: here() });
        assert_eq!(told(&mut app, devices[0]).len(), 1);
        assert!(told(&mut app, devices[1]).is_empty());
        // Taken back: the channel is told the plot is bare.
        ask(&mut app, devices[0], bag::Ask::Take { id: 1 });
        assert!(bag_of(&app, bodies[0]).stands.is_empty());
        let theirs = told(&mut app, devices[1]);
        assert!(matches!(&theirs[0], Tell::Bag(bag::Tell::Theirs { who: 100, stands }) if stands.is_empty()), "{theirs:?}");
    }

    #[test]
    fn land_is_recorded_under_who_its_owner_s_account_is_whatever_a_game_calls_them() {
        let (mut app, bodies, devices) = town(1);
        // In a rated game a body is called by its rank (`rank::call_by_rank`),
        // and its account is still who it is.
        let own = app.world().get::<Member>(bodies[0]).unwrap().clone();
        let called = Member {
            name: format!("Gold {}", own.name),
            ..own.clone()
        };
        app.world_mut().entity_mut(bodies[0]).insert((Account(own.clone()), called));
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: LAMP.into(), at: here() });
        let towns = app.world().resource::<Towns>();
        assert_eq!(towns.land_of(100).map(|lot| lot.name.as_str()), Some(own.name.as_str()));
    }

    #[test]
    fn with_a_database_a_purchase_waits_for_it_and_what_is_asked_meanwhile_waits_its_turn() {
        let (mut app, bodies, devices) = town(2);
        // A bank that keeps: nothing listens at the other end of it here,
        // and the answers are written by hand.
        let (jobs, _sent) = std::sync::mpsc::channel();
        let (_answers, done) = std::sync::mpsc::channel();
        app.insert_resource(Bank::Database {
            jobs,
            done: std::sync::Mutex::new(done),
        });
        ask(&mut app, devices[0], bag::Ask::Buy("singlebed".into()));
        // Nothing has changed yet, and nothing is said.
        assert_eq!(app.world().get::<Body>(bodies[0]).unwrap().coins, 1_000);
        assert_eq!(bag_of(&app, bodies[0]).count("singlebed"), 0);
        assert!(told(&mut app, devices[0]).is_empty());
        // Standing the lamp and the bed, asked meanwhile, wait.
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: LAMP.into(), at: here() });
        ask(&mut app, devices[0], bag::Ask::Put { id: 2, kind: "singlebed".into(), at: here() });
        assert!(bag_of(&app, bodies[0]).stands.is_empty());
        assert!(told(&mut app, devices[0]).is_empty() && told(&mut app, devices[1]).is_empty());
        // The database answers: the purchase went through.
        answer_the_deal(&mut app, Some(850));
        assert_eq!(app.world().get::<Body>(bodies[0]).unwrap().coins, 850);
        // The bed that was bought stands, with the lamp: each thing was
        // done on the bag the one before it left.
        let bag = bag_of(&app, bodies[0]);
        assert_eq!((bag.count("singlebed"), bag.stands.len()), (1, 2));
        let heard = told(&mut app, devices[0]);
        assert!(matches!(heard[0], Tell::Balance(850)), "{heard:?}");
        let answers: Vec<u32> = heard
            .iter()
            .filter_map(|tell| match tell {
                Tell::Bag(bag::Tell::Yours { asked, .. }) => Some(*asked),
                _ => None,
            })
            .collect();
        assert_eq!(answers, [2, 3, 4], "one answer to each thing asked, in order: {heard:?}");
        // The channel is told of the plot once, as it stands at the end.
        let theirs = told(&mut app, devices[1]);
        assert_eq!(theirs.len(), 1, "{theirs:?}");
        assert!(matches!(&theirs[0], Tell::Bag(bag::Tell::Theirs { who: 100, stands }) if stands.len() == 2), "{theirs:?}");
        // One the database turned down changes nothing, and is answered.
        ask(&mut app, devices[0], bag::Ask::Buy("cafechair".into()));
        answer_the_deal(&mut app, None);
        assert_eq!(app.world().get::<Body>(bodies[0]).unwrap().coins, 850);
        assert_eq!(bag_of(&app, bodies[0]).count("cafechair"), 0);
        let heard = told(&mut app, devices[0]);
        assert_eq!(heard.len(), 1, "{heard:?}");
        assert!(matches!(&heard[0], Tell::Bag(bag::Tell::Yours { asked: 5, .. })), "{heard:?}");
    }

    /// The colours a device has been told are on `who`'s plot, and with how
    /// many of its asks answered, each time it was told, in order.
    fn painted(told: &[Tell], who: u64) -> Vec<(u32, Vec<Paint>)> {
        told.iter()
            .filter_map(|tell| match tell {
                Tell::Bag(bag::Tell::Painted { who: whose, asked, paints }) if *whose == who => Some((*asked, paints.clone())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_part_painted_is_kept_and_told_to_whoever_asked_for_colours_and_to_nobody_else() {
        let (mut app, bodies, devices) = town(3);
        told(&mut app, devices[0]);
        // The first and the second have apps that know of colours; the
        // third's is from before them, and never asks.
        ask(&mut app, devices[0], bag::Ask::Colours);
        ask(&mut app, devices[1], bag::Ask::Colours);
        assert!(app.world().resource::<Colourers>().0.contains(&devices[0]));
        assert!(!app.world().resource::<Colourers>().0.contains(&devices[2]));
        // Asking is one more thing asked, as a watch is, and whoever asks
        // while seated is told as if it had just sat down: its bag, and
        // the colours on its plot, none yet.
        app.world_mut().run_system_once(seat_news).unwrap();
        let first = told(&mut app, devices[0]);
        assert!(matches!(&first[0], Tell::Bag(bag::Tell::Yours { asked: 2, .. })), "{first:?}");
        assert_eq!(painted(&first, 100), [(2, Vec::new())]);
        told(&mut app, devices[1]);
        told(&mut app, devices[2]);
        // The first stands its lamp and paints its post blue.
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: LAMP.into(), at: here() });
        told(&mut app, devices[0]);
        told(&mut app, devices[1]);
        told(&mut app, devices[2]);
        ask(&mut app, devices[0], bag::Ask::Paint { id: 1, part: "lampostbody".into(), colour: [0, 0, 255] });
        let blue = vec![Paint { id: 1, part: "lampostbody".into(), colour: [0, 0, 255] }];
        assert_eq!(app.world().get::<Holds>(bodies[0]).unwrap().paints.0, blue);
        // It is answered, its bag and then its colours, the fourth of its
        // asks; the second is told the colours and not the plot again,
        // which has not changed; the third nothing at all.
        let first = told(&mut app, devices[0]);
        assert!(matches!(&first[0], Tell::Bag(bag::Tell::Yours { asked: 4, bag }) if bag.stands.len() == 1), "{first:?}");
        assert_eq!(painted(&first, 100), [(4, blue.clone())]);
        let second = told(&mut app, devices[1]);
        assert_eq!(painted(&second, 100), [(0, blue.clone())]);
        assert_eq!(second.len(), 1, "{second:?}");
        assert!(told(&mut app, devices[2]).is_empty());
        // Painted again, it is the new colour, one to a part; what does not
        // stand, or has no name, is not painted, and is answered all the
        // same.
        ask(&mut app, devices[0], bag::Ask::Paint { id: 1, part: "lampostbody".into(), colour: [9, 9, 9] });
        ask(&mut app, devices[0], bag::Ask::Paint { id: 7, part: "lampostbody".into(), colour: [1, 1, 1] });
        ask(&mut app, devices[0], bag::Ask::Paint { id: 1, part: String::new(), colour: [1, 1, 1] });
        let grey = vec![Paint { id: 1, part: "lampostbody".into(), colour: [9, 9, 9] }];
        let first = told(&mut app, devices[0]);
        assert_eq!(painted(&first, 100), [(5, grey.clone()), (6, grey.clone()), (7, grey.clone())]);
        assert_eq!(painted(&told(&mut app, devices[1]), 100), [(0, grey.clone())]);
        // With no database it is remembered with the bag.
        assert_eq!(app.world().resource::<Remembered>().0[&100].1.0, grey);
        // The paint taken off, the part is as its model has it: the channel
        // is told, and the device answered; and taken off again, there is
        // nothing to tell.
        ask(&mut app, devices[0], bag::Ask::Unpaint { id: 1, part: "lampostbody".into() });
        assert!(app.world().get::<Holds>(bodies[0]).unwrap().paints.0.is_empty());
        assert_eq!(painted(&told(&mut app, devices[0]), 100), [(8, Vec::new())]);
        assert_eq!(painted(&told(&mut app, devices[1]), 100), [(0, Vec::new())]);
        ask(&mut app, devices[0], bag::Ask::Unpaint { id: 1, part: "lampostbody".into() });
        assert_eq!(painted(&told(&mut app, devices[0]), 100), [(9, Vec::new())]);
        assert!(told(&mut app, devices[1]).is_empty());
        ask(&mut app, devices[0], bag::Ask::Paint { id: 1, part: "lampostbody".into(), colour: [9, 9, 9] });
        told(&mut app, devices[0]);
        told(&mut app, devices[1]);
        // Someone who sits down among them is told the plot and then its
        // colours, if their app asked for colours; the third the plot
        // alone.
        app.world_mut().resource_mut::<Towns>().announce(0, bodies[1]);
        app.world_mut().resource_mut::<Towns>().announce(0, bodies[2]);
        app.world_mut().run_system_once(seat_news).unwrap();
        let second = told(&mut app, devices[1]);
        let plot = second.iter().position(|tell| matches!(tell, Tell::Bag(bag::Tell::Theirs { who: 100, .. }))).unwrap();
        assert!(matches!(&second[plot + 1], Tell::Bag(bag::Tell::Painted { who: 100, asked: 0, paints }) if *paints == grey), "{second:?}");
        let third = told(&mut app, devices[2]);
        assert!(third.iter().any(|tell| matches!(tell, Tell::Bag(bag::Tell::Theirs { who: 100, .. }))), "{third:?}");
        assert!(third.iter().all(|tell| !matches!(tell, Tell::Bag(bag::Tell::Painted { .. }))), "{third:?}");
        told(&mut app, devices[0]);
        // Taken back into the bag, the lamp is as it was made: its colours
        // go, and the channel is told the plot and its colours, bare both.
        ask(&mut app, devices[0], bag::Ask::Take { id: 1 });
        assert!(app.world().get::<Holds>(bodies[0]).unwrap().paints.0.is_empty());
        let second = told(&mut app, devices[1]);
        assert!(matches!(&second[0], Tell::Bag(bag::Tell::Theirs { who: 100, stands }) if stands.is_empty()), "{second:?}");
        assert_eq!(painted(&second, 100), [(0, Vec::new())]);
        let third = told(&mut app, devices[2]);
        assert_eq!(third.len(), 1, "{third:?}");
        // Stood again under the same number, it is not the colour it was.
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: LAMP.into(), at: here() });
        assert!(app.world().get::<Holds>(bodies[0]).unwrap().paints.0.is_empty());
        // A device that has gone is told nothing more, of colours either.
        app.add_observer(forget);
        app.world_mut().entity_mut(devices[1]).despawn();
        app.world_mut().flush();
        assert!(!app.world().resource::<Colourers>().0.contains(&devices[1]));
    }

    #[test]
    fn a_purchase_keeps_the_colours_and_a_part_painted_meanwhile_waits_its_turn() {
        let (mut app, bodies, devices) = town(2);
        // A bank that keeps, its answers written by hand.
        let (jobs, _sent) = std::sync::mpsc::channel();
        let (_answers, done) = std::sync::mpsc::channel();
        app.insert_resource(Bank::Database {
            jobs,
            done: std::sync::Mutex::new(done),
        });
        ask(&mut app, devices[0], bag::Ask::Colours);
        ask(&mut app, devices[1], bag::Ask::Colours);
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: LAMP.into(), at: here() });
        ask(&mut app, devices[0], bag::Ask::Paint { id: 1, part: "lightbulb".into(), colour: [255, 0, 0] });
        told(&mut app, devices[0]);
        told(&mut app, devices[1]);
        // A purchase is at the database: a part painted meanwhile waits
        // behind it, and is done, kept and told once it has answered.
        ask(&mut app, devices[0], bag::Ask::Buy("cafechair".into()));
        ask(&mut app, devices[0], bag::Ask::Paint { id: 1, part: "lampostbody".into(), colour: [0, 255, 0] });
        assert_eq!(app.world().get::<Holds>(bodies[0]).unwrap().paints.0.len(), 1);
        assert!(told(&mut app, devices[1]).is_empty());
        answer_the_deal(&mut app, Some(950));
        let holds = app.world().get::<Holds>(bodies[0]).unwrap();
        assert_eq!((holds.bag.count("cafechair"), holds.paints.0.len()), (1, 2));
        let second = told(&mut app, devices[1]);
        assert_eq!(painted(&second, 100).len(), 1, "{second:?}");
        assert_eq!(painted(&second, 100)[0].1.len(), 2);
        // The purchase's own answer and the paint's: the bag each time,
        // and the colours after it.
        let first = told(&mut app, devices[0]);
        let answers: Vec<u32> = painted(&first, 100).iter().map(|(asked, _)| *asked).collect();
        assert_eq!(answers, [5, 6], "{first:?}");
    }

    /// What `told` says works on `who`'s plot, each time it was said.
    fn workings_told(told: &[Tell], who: u64) -> Vec<Workings> {
        told.iter()
            .filter_map(|tell| match tell {
                Tell::Bag(bag::Tell::Workings { who: whose, workings }) if *whose == who => Some(workings.clone()),
                _ => None,
            })
            .collect()
    }

    /// Gives the body `body` `count` of `kind`, as if bought.
    fn give(app: &mut App, body: Entity, kind: &str, count: u16) {
        app.world_mut().get_mut::<Holds>(body).unwrap().bag.take_in(kind, count).unwrap();
    }

    #[test]
    fn anyone_in_the_channel_puts_things_into_a_cabinet_and_takes_them_out_and_whoever_asked_is_told() {
        let (mut app, bodies, devices) = town(3);
        give(&mut app, bodies[0], "cabinet", 1);
        give(&mut app, bodies[1], "hamburger", 5);
        for device in &devices[..2] {
            ask(&mut app, *device, bag::Ask::Workings);
        }
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: "cabinet".into(), at: here() });
        for device in &devices {
            told(&mut app, *device);
        }
        // The second puts three of their five hamburgers into the first's
        // cabinet: out of their bag, into its third slot, and both of those
        // who asked are told; the third, who never asked, is not.
        ask(&mut app, devices[1], bag::Ask::Stow { who: 100, id: 1, slot: 2, kind: "hamburger".into(), count: 3 });
        assert_eq!(bag_of(&app, bodies[1]).count("hamburger"), 2);
        let kept = app.world().resource::<Workshop>().of(100);
        assert_eq!(kept.slots(1)[2], Some(bag::Stack { kind: "hamburger".into(), count: 3 }));
        for device in &devices[..2] {
            assert_eq!(workings_told(&told(&mut app, *device), 100), [kept.clone()]);
        }
        assert!(workings_told(&told(&mut app, devices[2]), 100).is_empty());
        // Not into a slot past its eight, nor more than they have: nothing
        // changes, and only the answer is said.
        ask(&mut app, devices[1], bag::Ask::Stow { who: 100, id: 1, slot: 8, kind: "hamburger".into(), count: 1 });
        ask(&mut app, devices[1], bag::Ask::Stow { who: 100, id: 1, slot: 0, kind: "hamburger".into(), count: 3 });
        assert_eq!(app.world().resource::<Workshop>().of(100), kept);
        assert!(workings_told(&told(&mut app, devices[0]), 100).is_empty());
        told(&mut app, devices[1]);
        // The third takes them out: into their bag, said to them after
        // their bag, and the cabinet empty for everyone who asked.
        ask(&mut app, devices[2], bag::Ask::Unstow { who: 100, id: 1, slot: 2 });
        assert_eq!(bag_of(&app, bodies[2]).count("hamburger"), 3);
        let third = told(&mut app, devices[2]);
        let got = third.iter().position(|tell| matches!(tell, Tell::Bag(bag::Tell::Got(stack)) if stack.kind == "hamburger" && stack.count == 3));
        let answered = third.iter().position(|tell| matches!(tell, Tell::Bag(bag::Tell::Yours { .. })));
        assert!(got.is_some() && answered < got, "{third:?}");
        assert!(app.world().resource::<Workshop>().of(100).is_empty());
        assert_eq!(workings_told(&told(&mut app, devices[0]), 100), [Workings::default()]);
        // Nothing there to take: nothing said but the answer.
        ask(&mut app, devices[2], bag::Ask::Unstow { who: 100, id: 1, slot: 2 });
        assert!(!told(&mut app, devices[2]).iter().any(|tell| matches!(tell, Tell::Bag(bag::Tell::Got(_)))));
        // The owner takes the cabinet back with two of the second's
        // hamburgers in it: both come into the owner's bag, and everyone is
        // told what stands there and what works there.
        ask(&mut app, devices[1], bag::Ask::Stow { who: 100, id: 1, slot: 7, kind: "hamburger".into(), count: 2 });
        told(&mut app, devices[1]);
        ask(&mut app, devices[0], bag::Ask::Take { id: 1 });
        let owner = bag_of(&app, bodies[0]);
        assert_eq!((owner.count("hamburger"), owner.free("cabinet")), (2, 1));
        assert!(app.world().resource::<Workshop>().works.get(&100).is_none_or(Workings::is_empty));
        let second = told(&mut app, devices[1]);
        assert_eq!(plots_told(&second).0, [(100, 0)]);
        assert_eq!(workings_told(&second, 100), [Workings::default()]);
    }

    #[test]
    fn only_someone_in_the_channel_of_a_plot_uses_what_works_on_it() {
        let (mut app, bodies, devices) = town(2);
        give(&mut app, bodies[0], "safe", 1);
        give(&mut app, bodies[1], "doll", 1);
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: "safe".into(), at: here() });
        // Away in a game, the second may not put anything in the first's
        // safe; back in the town, they may.
        app.world_mut().get_mut::<Body>(bodies[1]).unwrap().room = Room::Arena(0);
        ask(&mut app, devices[1], bag::Ask::Stow { who: 100, id: 1, slot: 0, kind: "doll".into(), count: 1 });
        assert_eq!(bag_of(&app, bodies[1]).count("doll"), 1);
        app.world_mut().get_mut::<Body>(bodies[1]).unwrap().room = Room::Town(0);
        // Nor in the safe of someone whose land is in no channel of theirs.
        ask(&mut app, devices[1], bag::Ask::Stow { who: 555, id: 1, slot: 0, kind: "doll".into(), count: 1 });
        assert_eq!(bag_of(&app, bodies[1]).count("doll"), 1);
        ask(&mut app, devices[1], bag::Ask::Stow { who: 100, id: 1, slot: 0, kind: "doll".into(), count: 1 });
        assert_eq!(bag_of(&app, bodies[1]).count("doll"), 0);
        assert!(app.world().resource::<Workshop>().of(100).holds_anything(1));
    }

    #[test]
    fn a_light_switched_and_a_sink_run_are_told_to_everyone_in_the_channel_who_asked() {
        let (mut app, bodies, devices) = town(2);
        give(&mut app, bodies[0], "lamp_with_shade", 1);
        give(&mut app, bodies[0], bag::SINK, 1);
        for device in &devices {
            ask(&mut app, *device, bag::Ask::Workings);
        }
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: "lamp_with_shade".into(), at: here() });
        ask(&mut app, devices[0], bag::Ask::Put { id: 2, kind: bag::SINK.into(), at: here() });
        for device in &devices {
            told(&mut app, *device);
        }
        // The guest switches the owner's lamp on: kept, and told to both.
        ask(&mut app, devices[1], bag::Ask::Switch { who: 100, id: 1, on: true });
        assert!(app.world().resource::<Workshop>().of(100).is_lit(1));
        for device in &devices {
            assert_eq!(workings_told(&told(&mut app, *device), 100).last().map(|works| works.lit.clone()), Some(vec![1]));
        }
        // On again is nothing to say; the sink is no light.
        ask(&mut app, devices[1], bag::Ask::Switch { who: 100, id: 1, on: true });
        ask(&mut app, devices[1], bag::Ask::Switch { who: 100, id: 2, on: true });
        assert!(workings_told(&told(&mut app, devices[0]), 100).is_empty());
        // The sink run: told to both; run again while it fills, nothing.
        let ran = |told: &[Tell]| told.iter().filter(|tell| matches!(tell, Tell::Bag(bag::Tell::Ran { who: 100, id: 2 }))).count();
        ask(&mut app, devices[1], bag::Ask::Run { who: 100, id: 2 });
        ask(&mut app, devices[0], bag::Ask::Run { who: 100, id: 2 });
        assert_eq!((ran(&told(&mut app, devices[0])), ran(&told(&mut app, devices[1]))), (1, 1));
        // Once it has filled and drained, it runs again; the lamp never runs.
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f64(bag::SINK_SECS + 0.1));
        ask(&mut app, devices[0], bag::Ask::Run { who: 100, id: 2 });
        ask(&mut app, devices[0], bag::Ask::Run { who: 100, id: 1 });
        assert_eq!(ran(&told(&mut app, devices[1])), 1);
        // A bathtub runs as the sink does, and for longer: not again after
        // the sink's while, again after its own.
        give(&mut app, bodies[0], bag::BATH, 1);
        ask(&mut app, devices[0], bag::Ask::Put { id: 3, kind: bag::BATH.into(), at: here() });
        told(&mut app, devices[1]);
        let bath = |told: &[Tell]| told.iter().filter(|tell| matches!(tell, Tell::Bag(bag::Tell::Ran { who: 100, id: 3 }))).count();
        ask(&mut app, devices[1], bag::Ask::Run { who: 100, id: 3 });
        assert_eq!(bath(&told(&mut app, devices[1])), 1);
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f64(bag::SINK_SECS + 0.1));
        ask(&mut app, devices[1], bag::Ask::Run { who: 100, id: 3 });
        assert_eq!(bath(&told(&mut app, devices[1])), 0);
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f64(bag::BATH_SECS - bag::SINK_SECS));
        ask(&mut app, devices[1], bag::Ask::Run { who: 100, id: 3 });
        assert_eq!(bath(&told(&mut app, devices[1])), 1);
    }

    #[test]
    fn what_works_on_a_plot_is_read_as_the_server_starts_and_put_right() {
        let mut bag = Bag::new();
        bag.take_in("cabinet", 1).unwrap();
        bag.take_in("chandelier", 1).unwrap();
        bag.put(3, "cabinet", here()).unwrap();
        bag.put(4, "chandelier", here()).unwrap();
        let workings = Workings {
            held: vec![
                bag::Held { id: 3, slots: vec![None, Some(bag::Stack { kind: "doll".into(), count: 2 })] },
                bag::Held { id: 9, slots: vec![Some(bag::Stack { kind: "doll".into(), count: 2 })] },
            ],
            lit: vec![4, 3],
        };
        let land = |id: u64, workings: Option<String>, banked: Option<String>| Land {
            id,
            name: "someone".into(),
            look: "boy".into(),
            bag: kept(&bag, &Paints::default()),
            workings,
            banked,
        };
        // The coins in a piggy bank that stands, and in one under a number
        // nothing stands under, or a cabinet: the first alone is kept.
        let mut piggy = bag.clone();
        piggy.take_in(bag::PIGGY, 1).unwrap();
        piggy.put(5, bag::PIGGY, here()).unwrap();
        let banked = Banked(vec![(3, 40), (5, 120), (6, 9)]);
        let lands = [
            land(7, Some(kept_workings(&workings)), None),
            land(8, None, Some("{not json".into())),
            land(9, Some("{not json".into()), None),
            Land { bag: kept(&piggy, &Paints::default()), ..land(10, None, Some(serde_json::to_string(&banked).unwrap())) },
        ];
        let workshop = Workshop::kept(&lands);
        let seven = workshop.of(7);
        assert_eq!(seven.slots(3).len(), 8);
        assert_eq!(seven.slots(3)[1], Some(bag::Stack { kind: "doll".into(), count: 2 }));
        assert_eq!((seven.held.len(), seven.lit.clone()), (1, vec![4]));
        assert!(workshop.of(8).is_empty() && workshop.of(9).is_empty());
        assert_eq!(workshop.banked_of(10), Banked(vec![(5, 120)]));
        assert!(workshop.banked_of(7).is_empty() && workshop.banked_of(8).is_empty());
    }

    fn banked_told(told: &[Tell], who: u64) -> Vec<Banked> {
        told.iter()
            .filter_map(|tell| match tell {
                Tell::Bag(bag::Tell::Banked { who: whose, banked }) if *whose == who => Some(banked.clone()),
                _ => None,
            })
            .collect()
    }

    fn coins_of(app: &App, body: Entity) -> u32 {
        app.world().get::<Body>(body).unwrap().coins
    }

    /// Whether `told` says the balance is `balance` and that it went up by
    /// `by` out of a piggy bank (less than none, into one).
    fn coins_told(told: &[Tell], balance: u32, by: i64) -> bool {
        told.iter().any(|tell| matches!(tell, Tell::Balance(left) if *left == balance))
            && told.iter().any(|tell| matches!(tell, Tell::Bag(bag::Tell::Coins(went)) if *went == by))
    }

    #[test]
    fn anyone_in_the_channel_puts_coins_into_a_piggy_bank_and_takes_them_out_and_none_are_made_or_lost() {
        let (mut app, bodies, devices) = town(3);
        give(&mut app, bodies[0], bag::PIGGY, 1);
        give(&mut app, bodies[0], "cabinet", 1);
        for device in &devices[..2] {
            ask(&mut app, *device, bag::Ask::Banked);
        }
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: bag::PIGGY.into(), at: here() });
        ask(&mut app, devices[0], bag::Ask::Put { id: 2, kind: "cabinet".into(), at: here() });
        for device in &devices {
            told(&mut app, *device);
        }
        // The second puts 300 of their thousand into the first's piggy bank:
        // told their balance and by how much it went, and both who asked
        // what is in it; the third, who never asked, is not.
        ask(&mut app, devices[1], bag::Ask::Deposit { who: 100, id: 1, coins: 300 });
        assert_eq!(coins_of(&app, bodies[1]), 700);
        assert_eq!(app.world().resource::<Workshop>().banked_of(100), Banked(vec![(1, 300)]));
        let second = told(&mut app, devices[1]);
        assert!(coins_told(&second, 700, -300), "{second:?}");
        assert_eq!(banked_told(&second, 100), [Banked(vec![(1, 300)])]);
        assert_eq!(banked_told(&told(&mut app, devices[0]), 100), [Banked(vec![(1, 300)])]);
        assert!(banked_told(&told(&mut app, devices[2]), 100).is_empty());
        // Not more than they have, nor into the cabinet, nor out of it more
        // than is in it: nothing changes.
        ask(&mut app, devices[1], bag::Ask::Deposit { who: 100, id: 1, coins: 701 });
        ask(&mut app, devices[1], bag::Ask::Deposit { who: 100, id: 2, coins: 10 });
        ask(&mut app, devices[2], bag::Ask::Withdraw { who: 100, id: 1, coins: 301 });
        assert_eq!((coins_of(&app, bodies[1]), coins_of(&app, bodies[2])), (700, 1_000));
        assert!(banked_told(&told(&mut app, devices[0]), 100).is_empty());
        // The third takes 120 out, and the owner can not take back the piggy
        // bank with the rest in it.
        ask(&mut app, devices[2], bag::Ask::Withdraw { who: 100, id: 1, coins: 120 });
        assert_eq!(coins_of(&app, bodies[2]), 1_120);
        assert!(coins_told(&told(&mut app, devices[2]), 1_120, 120));
        ask(&mut app, devices[0], bag::Ask::Take { id: 1 });
        assert_eq!(bag_of(&app, bodies[0]).stands.len(), 2);
        // The owner takes the rest out, and then it is taken back.
        ask(&mut app, devices[0], bag::Ask::Withdraw { who: 100, id: 1, coins: 180 });
        assert_eq!(coins_of(&app, bodies[0]), 1_180);
        assert!(app.world().resource::<Workshop>().banked_of(100).is_empty());
        ask(&mut app, devices[0], bag::Ask::Take { id: 1 });
        assert_eq!(bag_of(&app, bodies[0]).stands.len(), 1);
        // Every coin is where it was or in someone's balance.
        let all: u32 = bodies.iter().map(|&body| coins_of(&app, body)).sum();
        assert_eq!(all, 3_000);
        // Away from the town, nobody's piggy bank.
        give(&mut app, bodies[0], bag::PIGGY, 1);
        ask(&mut app, devices[0], bag::Ask::Put { id: 3, kind: bag::PIGGY.into(), at: here() });
        app.world_mut().get_mut::<Body>(bodies[1]).unwrap().room = Room::Arena(0);
        ask(&mut app, devices[1], bag::Ask::Deposit { who: 100, id: 3, coins: 5 });
        assert_eq!(coins_of(&app, bodies[1]), 700);
    }

    #[test]
    fn with_a_database_coins_into_a_piggy_bank_are_a_deal_and_the_piggy_bank_is_as_the_database_answers() {
        let (mut app, bodies, devices) = town(2);
        let (sent, jobs) = std::sync::mpsc::channel();
        let (_answers, done) = std::sync::mpsc::channel();
        app.insert_resource(Bank::Database { jobs: sent, done: std::sync::Mutex::new(done) });
        give(&mut app, bodies[0], bag::PIGGY, 1);
        for device in &devices {
            ask(&mut app, *device, bag::Ask::Banked);
        }
        ask(&mut app, devices[0], bag::Ask::Put { id: 1, kind: bag::PIGGY.into(), at: here() });
        while jobs.try_recv().is_ok() {}
        for device in &devices {
            told(&mut app, *device);
        }
        // The guest puts 250 in: sent to the database, nothing changed yet,
        // and the owner may not take the piggy bank back meanwhile.
        ask(&mut app, devices[1], bag::Ask::Deposit { who: 100, id: 1, coins: 250 });
        assert!(matches!(jobs.try_recv(), Ok(crate::accounts::Job::Piggy { id: 101, owner: 100, bank: 1, into: 250, .. })));
        assert!(app.world().resource::<Workshop>().banked_of(100).is_empty());
        ask(&mut app, devices[0], bag::Ask::Take { id: 1 });
        assert_eq!(bag_of(&app, bodies[0]).stands.len(), 1);
        // (Answered with the owner's own bag, and the piggy bank as it is.)
        assert_eq!(banked_told(&told(&mut app, devices[0]), 100), [Banked::default()]);
        // The database answers: in it as it says, the guest's balance as it
        // says, and everyone told.
        app.world_mut().write_message(Dealt { id: 101, left: Some(750), bank: Some(250) });
        app.world_mut().run_system_once(dealt).unwrap();
        assert_eq!((coins_of(&app, bodies[1]), app.world().resource::<Workshop>().banked_of(100)), (750, Banked(vec![(1, 250)])));
        let guest = told(&mut app, devices[1]);
        assert!(coins_told(&guest, 750, -250), "{guest:?}");
        assert_eq!(banked_told(&told(&mut app, devices[0]), 100), [Banked(vec![(1, 250)])]);
        assert!(app.world().resource::<Workshop>().pending.is_empty());
        // Refused by the database: nothing changes.
        ask(&mut app, devices[1], bag::Ask::Withdraw { who: 100, id: 1, coins: 50 });
        assert!(matches!(jobs.try_recv(), Ok(crate::accounts::Job::Piggy { into: -50, .. })));
        app.world_mut().resource_mut::<Messages<Dealt>>().clear();
        app.world_mut().write_message(Dealt { id: 101, left: None, bank: None });
        app.world_mut().run_system_once(dealt).unwrap();
        assert_eq!((coins_of(&app, bodies[1]), app.world().resource::<Workshop>().banked_of(100)), (750, Banked(vec![(1, 250)])));
        assert!(app.world().resource::<Workshop>().pending.is_empty());
    }

    /// What `told` says stands on `who`'s plot, the last time it was said.
    fn stands_told(told: &[Tell], who: u64) -> Option<Vec<Standing>> {
        told.iter().rev().find_map(|tell| match tell {
            Tell::Bag(bag::Tell::Theirs { who: whose, stands }) if *whose == who => Some(stands.clone()),
            _ => None,
        })
    }

    /// The bag `told` says is the device's own, the last time it was said.
    fn bag_told(told: &[Tell]) -> Option<Bag> {
        told.iter().rev().find_map(|tell| match tell {
            Tell::Bag(bag::Tell::Yours { bag, .. }) => Some(bag.clone()),
            _ => None,
        })
    }

    fn choose(shape: Shape, floors: u8, back: &[u32], moved: &[(u32, At)]) -> bag::Ask {
        bag::Ask::House {
            shape,
            floors,
            back: back.to_vec(),
            moved: moved.to_vec(),
        }
    }

    #[test]
    fn a_house_is_chosen_unlocked_and_changed_and_the_channel_is_told_and_none_is_bought_or_taken_back() {
        let (mut app, bodies, devices) = town(2);
        give(&mut app, bodies[0], "singlebed", 1);
        give(&mut app, bodies[0], "classic_door", 1);
        // The Flat House, chosen: in the middle of the plot, for nothing,
        // and the other is told what stands there.
        ask(&mut app, devices[0], choose(Shape::Flat, 1, &[], &[]));
        let house = bag_of(&app, bodies[0]).house().cloned().expect("a house");
        assert_eq!((house.kind.as_str(), house.at), ("square_house_roofless", bag::MIDDLE));
        assert_eq!(coins_of(&app, bodies[0]), 1_000);
        assert_eq!(bag_told(&told(&mut app, devices[0])).and_then(|bag| bag.house().cloned()), Some(house.clone()));
        assert_eq!(stands_told(&told(&mut app, devices[1]), 100), Some(vec![house.clone()]));
        // Asked again, it is answered and nobody else is told anything.
        ask(&mut app, devices[0], choose(Shape::Flat, 1, &[], &[]));
        assert_eq!(told(&mut app, devices[0]).len(), 1);
        assert!(told(&mut app, devices[1]).is_empty());
        // A bed in it and a door in its wall; the house moved, as anything
        // is.
        let moved_to = At::Ground { x: 2.0, y: 0.0, z: -1.0, yaw: 1.5 };
        ask(&mut app, devices[0], bag::Ask::Put { id: house.id, kind: house.kind.clone(), at: moved_to });
        ask(&mut app, devices[0], bag::Ask::Put { id: 7, kind: "singlebed".into(), at: here() });
        let in_wall = |wall: u8| At::Wall { wall, along: 0.5, up: 0.1, face: 1 };
        ask(&mut app, devices[0], bag::Ask::Put { id: 8, kind: "classic_door".into(), at: in_wall(0) });
        assert_eq!(bag_of(&app, bodies[0]).stands.len(), 3);
        told(&mut app, devices[0]);
        told(&mut app, devices[1]);
        // No house is bought, sold, stood out of a bag or taken back:
        // answered each time, and nothing changes.
        let before = (bag_of(&app, bodies[0]), coins_of(&app, bodies[0]));
        for refused in [
            bag::Ask::Buy("square_house".into()),
            bag::Ask::Buy("square_house_five_floor".into()),
            bag::Ask::Sell(house.kind.clone()),
            bag::Ask::Put { id: 99, kind: "square_house".into(), at: here() },
            bag::Ask::Take { id: house.id },
            // Nor two floors chosen that are not unlocked, nor the third
            // unlocked before the second, nor the Square House with the bed
            // taken back twice.
            choose(Shape::Flat, 2, &[], &[]),
            bag::Ask::Unlock { shape: Shape::Flat, floor: 3 },
            choose(Shape::Square, 1, &[7, 7], &[]),
        ] {
            ask(&mut app, devices[0], refused.clone());
            assert_eq!((bag_of(&app, bodies[0]), coins_of(&app, bodies[0])), before, "{refused:?}");
            assert_eq!(told(&mut app, devices[0]).len(), 1, "{refused:?}");
            assert!(told(&mut app, devices[1]).is_empty(), "{refused:?}");
        }
        // The second floor of the Square House, unlocked for its thousand
        // coins: told the balance and the bag, and nobody else anything.
        ask(&mut app, devices[0], bag::Ask::Unlock { shape: Shape::Square, floor: 2 });
        assert_eq!((coins_of(&app, bodies[0]), bag_of(&app, bodies[0]).floors), (0, Floors { square: 2, flat: 1 }));
        let heard = told(&mut app, devices[0]);
        assert!(matches!(&heard[..], [Tell::Balance(0), Tell::Bag(bag::Tell::Yours { bag, .. })] if bag.floors.square == 2), "{heard:?}");
        assert!(told(&mut app, devices[1]).is_empty());
        // Asked again, it is not the next floor, and nothing is paid twice;
        // nor is the third, for which there are no coins.
        for again in [2, 3] {
            ask(&mut app, devices[0], bag::Ask::Unlock { shape: Shape::Square, floor: again });
            assert_eq!((coins_of(&app, bodies[0]), bag_of(&app, bodies[0]).floors.square), (0, 2));
        }
        told(&mut app, devices[0]);
        // Changed for the Square House of two floors, the bed going back
        // into the bag and the door kept under another wall's number: the
        // same house where it stood, and the other is told the plot.
        ask(&mut app, devices[0], choose(Shape::Square, 2, &[7], &[(8, in_wall(4))]));
        let bag = bag_of(&app, bodies[0]);
        let stands = vec![stand(house.id, "square_house_two_floor", moved_to), stand(8, "classic_door", in_wall(4))];
        assert_eq!((&bag.stands, bag.free("singlebed"), bag.free("classic_door")), (&stands, 1, 0));
        assert_eq!(coins_of(&app, bodies[0]), 0);
        assert_eq!(bag_told(&told(&mut app, devices[0])), Some(bag.clone()));
        assert_eq!(stands_told(&told(&mut app, devices[1]), 100), Some(stands));
        // With no database it is remembered with the bag, and the town
        // knows the land by it.
        assert_eq!(app.world().resource::<Remembered>().0[&100].0, bag);
        assert_eq!(app.world().resource::<Towns>().land_of(100).map(|lot| lot.stands.len()), Some(2));
    }

    /// A bank that keeps, and what it is asked to do: nothing listens at
    /// the other end of it here, and its answers are written by hand.
    fn with_a_database(app: &mut App) -> std::sync::mpsc::Receiver<crate::accounts::Job> {
        let (sent, jobs) = std::sync::mpsc::channel();
        let (answers, done) = std::sync::mpsc::channel();
        // Kept open, as the database's thread keeps its end.
        std::mem::forget(answers);
        app.insert_resource(Bank::Database { jobs: sent, done: std::sync::Mutex::new(done) });
        jobs
    }

    #[test]
    fn with_a_database_a_floor_unlocked_is_a_deal_and_what_is_asked_meanwhile_waits() {
        let (mut app, bodies, devices) = town(2);
        let jobs = with_a_database(&mut app);
        ask(&mut app, devices[0], choose(Shape::Flat, 1, &[], &[]));
        assert!(matches!(jobs.try_recv(), Ok(crate::accounts::Job::Bag { id: 100, .. })));
        told(&mut app, devices[0]);
        told(&mut app, devices[1]);
        // The second floor: sent to the database with the bag as it will
        // be, its floors in it; nothing changes and nothing is said yet.
        ask(&mut app, devices[0], bag::Ask::Unlock { shape: Shape::Flat, floor: 2 });
        let Ok(crate::accounts::Job::Deal { id: 100, amount: -1_000, gems: 0, bag: document, .. }) = jobs.try_recv() else {
            panic!("no deal went to the database");
        };
        assert!(document.contains(r#""floors":{"square":1,"flat":2}"#) && document.contains(r#"["square_house_roofless",1]"#), "{document}");
        assert_eq!((coins_of(&app, bodies[0]), bag_of(&app, bodies[0]).floors.flat), (1_000, 1));
        assert!(told(&mut app, devices[0]).is_empty());
        // Two floors chosen meanwhile wait behind it, and are done once it
        // has gone through, on the bag it left.
        ask(&mut app, devices[0], choose(Shape::Flat, 2, &[], &[]));
        assert_eq!(bag_of(&app, bodies[0]).house().map(|house| house.kind.clone()).as_deref(), Some("square_house_roofless"));
        answer_the_deal(&mut app, Some(0));
        let bag = bag_of(&app, bodies[0]);
        assert_eq!((coins_of(&app, bodies[0]), bag.floors.flat), (0, 2));
        assert_eq!(bag.house().map(|house| house.kind.as_str()), Some("square_house_roofless_two_floor"));
        assert!(matches!(jobs.try_recv(), Ok(crate::accounts::Job::Bag { id: 100, .. })));
        let heard = told(&mut app, devices[0]);
        assert!(matches!(heard[0], Tell::Balance(0)), "{heard:?}");
        assert_eq!(bag_told(&heard), Some(bag.clone()));
        assert_eq!(stands_told(&told(&mut app, devices[1]), 100).map(|stands| stands[0].kind.clone()).as_deref(), Some("square_house_roofless_two_floor"));
        // One the database turns down changes nothing, and is answered.
        app.world_mut().get_mut::<Body>(bodies[0]).unwrap().coins = 3_000;
        ask(&mut app, devices[0], bag::Ask::Unlock { shape: Shape::Flat, floor: 3 });
        assert!(matches!(jobs.try_recv(), Ok(crate::accounts::Job::Deal { amount: -3_000, .. })));
        answer_the_deal(&mut app, None);
        assert_eq!((coins_of(&app, bodies[0]), bag_of(&app, bodies[0])), (3_000, bag));
        assert_eq!(told(&mut app, devices[0]).len(), 1);
        // And one the rules turn down never goes there.
        ask(&mut app, devices[0], bag::Ask::Unlock { shape: Shape::Flat, floor: 5 });
        assert!(jobs.try_recv().is_err());
    }

    /// The first of `bodies` given a Wide Roof House from before, standing,
    /// with a cabinet in it that has two hamburgers in it.
    fn with_a_wide_roof_house(app: &mut App, body: Entity) {
        let stands = [stand(1, bag::WIDE_ROOF, bag::MIDDLE), stand(2, "cabinet", on_the_floor(2.0, 0.1))];
        let document = kept_before(&[(bag::WIDE_ROOF, 1), ("cabinet", 1), (LAMP, 1)], &stands, &Paints(vec![Paint { id: 2, part: "wood".into(), colour: [9, 9, 9] }]));
        let (bag, paints) = read(10, Some(&document));
        assert_eq!(bag.house().map(|house| house.kind.as_str()), Some(bag::WIDE_ROOF));
        let mut holds = app.world_mut().get_mut::<Holds>(body).unwrap();
        (holds.bag, holds.paints) = (bag, paints);
        let mut works = Workings::default();
        let mut hamburgers = Bag::new();
        hamburgers.take_in("hamburger", 2).unwrap();
        bag::stow(&mut hamburgers, &mut works, &stands, 2, 0, "hamburger", 2).unwrap();
        app.world_mut().resource_mut::<Workshop>().works.insert(100, works);
    }

    #[test]
    fn a_wide_roof_house_changed_is_paid_back_its_price_once_with_what_went_back_into_the_bag() {
        // With no database: at once.
        let (mut app, bodies, devices) = town(2);
        with_a_wide_roof_house(&mut app, bodies[0]);
        ask(&mut app, devices[0], choose(Shape::Square, 1, &[2], &[]));
        let bag = bag_of(&app, bodies[0]);
        assert_eq!(bag.stands, [stand(1, "square_house", bag::MIDDLE)]);
        assert_eq!((bag.free("cabinet"), bag.count("hamburger"), bag.count(bag::WIDE_ROOF)), (1, 2, 0));
        assert_eq!(coins_of(&app, bodies[0]), 1_050);
        assert!(app.world().resource::<Workshop>().of(100).is_empty());
        assert!(app.world().get::<Holds>(bodies[0]).unwrap().paints.0.is_empty());
        let heard = told(&mut app, devices[0]);
        assert!(heard.iter().any(|tell| matches!(tell, Tell::Balance(1_050))), "{heard:?}");
        assert_eq!(stands_told(&told(&mut app, devices[1]), 100).map(|stands| stands.len()), Some(1));
        // Changed again, for the other shape: nothing more is paid.
        ask(&mut app, devices[0], choose(Shape::Flat, 1, &[], &[]));
        assert_eq!(coins_of(&app, bodies[0]), 1_050);

        // With a database: a deal, the coins and the bag together, and
        // nothing changed until it answers.
        let (mut app, bodies, devices) = town(2);
        let jobs = with_a_database(&mut app);
        with_a_wide_roof_house(&mut app, bodies[0]);
        ask(&mut app, devices[0], bag::Ask::Workings);
        told(&mut app, devices[0]);
        let before = bag_of(&app, bodies[0]);
        ask(&mut app, devices[0], choose(Shape::Square, 1, &[2], &[]));
        let Ok(crate::accounts::Job::Deal { id: 100, amount: 50, gems: 0, why, bag: document }) = jobs.try_recv() else {
            panic!("no deal went to the database");
        };
        assert_eq!(why, "a house paid back");
        // The bag as it will be: the Square House standing, kept among
        // what is owned, the Wide Roof House nowhere, the cabinet's colour
        // gone with it into the bag.
        assert!(document.contains(r#"["square_house",1]"#) && !document.contains(bag::WIDE_ROOF) && !document.contains("wood"), "{document}");
        assert_eq!((bag_of(&app, bodies[0]), coins_of(&app, bodies[0])), (before.clone(), 1_000));
        assert!(!app.world().resource::<Workshop>().of(100).is_empty());
        assert!(told(&mut app, devices[0]).is_empty() && told(&mut app, devices[1]).is_empty());
        // Turned down, nothing changes.
        answer_the_deal(&mut app, None);
        assert_eq!((bag_of(&app, bodies[0]), coins_of(&app, bodies[0])), (before, 1_000));
        assert!(!app.world().resource::<Workshop>().of(100).is_empty());
        assert!(jobs.try_recv().is_err());
        told(&mut app, devices[0]);
        // Gone through: the house, the cabinet and its hamburgers in the
        // bag, the coins as the database says, what works on the plot kept
        // after the bag, and everyone told.
        ask(&mut app, devices[0], choose(Shape::Square, 1, &[2], &[]));
        assert!(matches!(jobs.try_recv(), Ok(crate::accounts::Job::Deal { amount: 50, .. })));
        answer_the_deal(&mut app, Some(1_050));
        let bag = bag_of(&app, bodies[0]);
        assert_eq!(bag.stands, [stand(1, "square_house", bag::MIDDLE)]);
        assert_eq!((bag.free("cabinet"), bag.count("hamburger"), coins_of(&app, bodies[0])), (1, 2, 1_050));
        assert!(app.world().resource::<Workshop>().of(100).is_empty());
        assert!(app.world().get::<Holds>(bodies[0]).unwrap().paints.0.is_empty());
        assert!(matches!(jobs.try_recv(), Ok(crate::accounts::Job::Workings { owner: 100, bag: None, .. })));
        assert!(jobs.try_recv().is_err());
        let heard = told(&mut app, devices[0]);
        assert!(matches!(heard[0], Tell::Balance(1_050)), "{heard:?}");
        assert_eq!(bag_told(&heard), Some(bag));
        assert_eq!(workings_told(&heard, 100), [Workings::default()]);
        assert_eq!(stands_told(&told(&mut app, devices[1]), 100).map(|stands| stands.len()), Some(1));
        assert_eq!(app.world().resource::<Towns>().land_of(100).map(|lot| lot.stands.len()), Some(1));
    }

    /// The database a test is to be run on, named by `RT_TEST_DB` (as
    /// `RT_DB` is written), which has to be called something ending in
    /// `_scratch`, as `accounts`' own tests have it: these change accounts.
    fn scratch() -> Client {
        let url = std::env::var("RT_TEST_DB").expect("RT_TEST_DB: a scratch database");
        let mut db = crate::accounts::connect(&url).expect("the scratch database");
        let name: String = db.query_one("SELECT current_database()", &[]).expect("its name").get(0);
        assert!(name.ends_with("_scratch"), "{name} is not a scratch database: its name has to end in _scratch");
        db
    }

    /// Everything of every account that settling its houses may touch, and
    /// what it must not: its number, name, look, coins, gems, bag, what
    /// works on its plot and the coins in its piggy banks.
    type Row = (i64, String, String, i64, i64, Option<String>, Option<String>, Option<String>);

    fn rows(db: &mut Client) -> Vec<Row> {
        db.query("SELECT id, name, look, coins, gems, bag, workings, banked FROM players ORDER BY id", &[])
            .expect("players")
            .iter()
            .map(|row| (row.get(0), row.get(1), row.get(2), row.get(3), row.get(4), row.get(5), row.get(6), row.get(7)))
            .collect()
    }

    /// The lines written against coins paid back for houses, by account.
    fn paid_back(db: &mut Client) -> Vec<(i64, i64)> {
        db.query("SELECT player, amount FROM coin_changes WHERE reason = $1 ORDER BY player, id", &[&PAID_BACK])
            .expect("the lines")
            .iter()
            .map(|row| (row.get(0), row.get(1)))
            .collect()
    }

    /// Made-up accounts with bags as they were kept before 2026-12-06,
    /// taken through the server's start, twice, against a real Postgres: an
    /// empty database nobody else is using, its name ending in `_scratch`,
    /// named by `RT_TEST_DB`, which this empties, fills and leaves filled.
    #[test]
    #[ignore = "needs a scratch Postgres: RT_TEST_DB"]
    fn the_database_s_houses_are_settled_as_the_server_starts_once_and_whole() {
        let mut db = scratch();
        db.batch_execute("DROP TABLE IF EXISTS messages, friend_requests, friends, coin_changes, devices, players CASCADE;").expect("emptied");
        db.batch_execute(crate::accounts::SCHEMA).expect("the tables");
        let none = Paints::default();
        let lamp = [stand(4, LAMP, here())];
        let (three_floors, stood, painted) = three_floors_and_spares();
        let four = kept_before(&[(LAMP, 1), ("square_house", 2), ("square_house_ten_floor", 1), ("square_house_roofless_seven_floor", 1), (CAR, 1)], &lamp, &none);
        let wide = [stand(1, bag::WIDE_ROOF, bag::MIDDLE), stand(2, "singlebed", on_the_floor(1.0, 0.1))];
        let wide_roof = kept_before(&[(bag::WIDE_ROOF, 2), ("singlebed", 1)], &wide, &none);
        let plain = kept_before(&[(LAMP, 1), (CAR, 1)], &lamp, &none);
        let cabinet = [stand(1, "square_house", bag::MIDDLE), stand(2, "cabinet", on_the_floor(2.0, 0.1))];
        let with_a_cabinet = kept_before(&[("square_house", 1), ("cabinet", 1)], &cabinet, &none);
        let in_it = kept_workings(&Workings {
            held: vec![bag::Held {
                id: 2,
                slots: vec![Some(bag::Stack { kind: "square_house_four_floor".into(), count: 2 }), Some(bag::Stack { kind: "doll".into(), count: 1 })],
            }],
            lit: Vec::new(),
        });
        let people: [(&str, i64, i64, Option<&str>, Option<&str>); 7] = [
            ("Mochi", 1_000, 10, Some(&three_floors), None),
            ("Dubu", 5, 0, Some(&four), None),
            ("Kong", 77, 3, Some(&wide_roof), None),
            ("Bobby", 12, 10, Some(&plain), None),
            ("Nari", 0, 10, None, None),
            ("Sol", 9, 1, Some(&with_a_cabinet), Some(&in_it)),
            ("Odd", 1, 1, Some("{not json"), None),
        ];
        for (name, coins, gems, kept, workings) in people {
            db.execute(
                "INSERT INTO players (name, look, coins, gems, bag, workings) VALUES ($1, 'boy', $2, $3, $4, $5)",
                &[&name, &coins, &gems, &kept, &workings],
            )
            .expect("an account");
        }
        let before = rows(&mut db);
        // What it would do, with nothing written.
        let would = would_settle(&mut db).expect("read");
        assert_eq!(rows(&mut db), before);
        assert_eq!(would.len(), 6);
        // The server starts.
        let first = crate::accounts::set_up(&mut db).expect("set up");
        let after = rows(&mut db);
        let of = |rows: &[Row], name: &str| rows.iter().find(|row| row.1 == name).cloned().expect("the account");
        // Coins and gems: each as it was and what was paid back.
        let money = |name: &str| (of(&after, name).3, of(&after, name).4);
        assert_eq!(money("Mochi"), (1_200, 60));
        assert_eq!(money("Dubu"), (100_105, 125));
        assert_eq!(money("Kong"), (127, 3));
        assert_eq!(money("Bobby"), (12, 10));
        assert_eq!(money("Nari"), (0, 10));
        assert_eq!(money("Sol"), (2_009, 1));
        assert_eq!(money("Odd"), (1, 1));
        // A line for each account paid coins, and no other.
        let id = |name: &str| of(&after, name).0;
        assert_eq!(paid_back(&mut db), [(id("Mochi"), 200), (id("Dubu"), 100_100), (id("Kong"), 50), (id("Sol"), 2_000)]);
        // The bags: every one that read is kept with its floors; the one
        // that kept none still keeps none; the one that would not read is
        // as it was.
        for name in ["Mochi", "Dubu", "Kong", "Bobby", "Sol"] {
            let kept: Kept = serde_json::from_str(of(&after, name).5.as_deref().expect("a bag")).expect("it reads");
            assert!(kept.floors.is_some(), "{name}");
        }
        assert_eq!((of(&after, "Nari").5, of(&after, "Odd").5.as_deref()), (None, Some("{not json")));
        // The house that stood stands, with everything in it where it was
        // and painted as it was, and its floors are unlocked; no house is
        // owned.
        let (bag, paints) = read(of(&after, "Mochi").4 as u32, of(&after, "Mochi").5.as_deref());
        assert_eq!((&bag.stands, &paints, bag.floors, bag.gems), (&stood, &painted, Floors { square: 3, flat: 1 }, 60));
        assert!(bag.owned.iter().all(|(kind, _)| !bag::is_house(kind)));
        let (bag, _) = read(0, of(&after, "Dubu").5.as_deref());
        assert_eq!((bag.house(), bag.stands.as_slice(), bag.owned.clone()), (None, &lamp[..], Bag::of_an_old_account().owned));
        let (bag, _) = read(0, of(&after, "Kong").5.as_deref());
        assert_eq!((bag.stands.as_slice(), bag.count(bag::WIDE_ROOF), bag.floors), (&wide[..], 0, Floors::default()));
        assert_eq!(read(0, of(&after, "Bobby").5.as_deref()), read(0, Some(&plain)));
        // The cabinet keeps its doll, and nothing of houses.
        let works: Workings = serde_json::from_str(of(&after, "Sol").6.as_deref().expect("what works")).unwrap();
        assert_eq!(works.slots(2)[1], Some(bag::Stack { kind: "doll".into(), count: 1 }));
        assert!(works.slots(2).iter().flatten().all(|stack| !bag::is_house(&stack.kind)));
        // Nothing else of anyone changed.
        for (was, is) in before.iter().zip(&after) {
            assert_eq!((was.0, &was.1, &was.2, &was.7), (is.0, &is.1, &is.2, &is.7));
        }
        // Everyone's land is read as it is now.
        assert_eq!(first.lands.len(), 6);
        let land = first.lands.iter().find(|land| land.name == "Mochi").unwrap();
        assert_eq!(lot_kept(land.id, &land.name, &land.look, &land.bag).stands, stood);
        // Started again, and again: nothing changes, not a coin.
        for _ in 0..2 {
            assert_eq!(crate::accounts::set_up(&mut db).expect("set up again"), first);
            assert_eq!(rows(&mut db), after);
            assert_eq!(settle_houses(&mut db).expect("settled again"), (0, 0, 0));
            assert_eq!(paid_back(&mut db).len(), 4);
        }
        assert!(would_settle(&mut db).expect("read").iter().all(|(_, _, would)| matches!(would, Ok(None) | Err(_))));
        // A server of before 2026-12-06, put back for a day, keeps a bag
        // again by its own rules: everything it read, without the floors.
        // Brought forward, that bag is kept again with its floors, the
        // house standing, and nobody is paid a second time.
        let kept: Kept = serde_json::from_str(of(&after, "Mochi").5.as_deref().unwrap()).unwrap();
        let as_before = serde_json::json!({ "owned": kept.owned, "stands": kept.stands, "paints": kept.paints }).to_string();
        db.execute("UPDATE players SET bag = $2 WHERE id = $1", &[&id("Mochi"), &as_before]).expect("kept as before");
        assert_eq!(settle_houses(&mut db).expect("brought forward"), (1, 0, 0));
        assert_eq!(rows(&mut db), after);
        // And had its owner taken the house back into the bag that day,
        // which that server let them: it is one lying in a bag, paid back
        // as one, the Rare one's 400 coins.
        let in_the_bag = serde_json::json!({ "owned": kept.owned, "stands": kept.stands[1..], "paints": kept.paints }).to_string();
        db.execute("UPDATE players SET bag = $2 WHERE id = $1", &[&id("Mochi"), &in_the_bag]).expect("kept as before");
        assert_eq!(settle_houses(&mut db).expect("brought forward"), (1, 400, 0));
        assert_eq!(of(&rows(&mut db), "Mochi").3, 1_600);
        assert_eq!(settle_houses(&mut db).expect("settled again"), (0, 0, 0));
    }

    /// What settling the houses of the accounts there are would do, **with
    /// nothing written**: for a copy of the server's own database, its name
    /// ending in `_scratch` (`RT_TEST_DB`), to be looked at before anything
    /// is deployed. A line for each account whose bag would be written,
    /// by its number and nothing of whose it is; run with `--nocapture`.
    #[test]
    #[ignore = "needs a copy of the database: RT_TEST_DB"]
    fn what_settling_the_houses_of_the_accounts_there_are_would_do() {
        let mut db = scratch();
        let before = rows(&mut db);
        let would = would_settle(&mut db).expect("read");
        let (mut written, mut coins, mut gems, mut odd) = (0, 0u64, 0u64, 0);
        for (id, _, would) in &would {
            match would {
                Ok(None) => {}
                Ok(Some(settling)) => {
                    println!("account {id}: {}", settling.says());
                    written += 1;
                    coins += u64::from(settling.settled.coins);
                    gems += u64::from(settling.settled.gems);
                    odd += usize::from(!settling.let_go.is_empty());
                }
                Err(error) => println!("account {id}: a bag that will not read ({error}): left as it is"),
            }
        }
        println!(
            "{} accounts, {} of them keeping a bag: {written} bags would be written, {coins} coins and {gems} gems paid back; {odd} with something that was never read",
            before.len(),
            would.len()
        );
        assert_eq!(rows(&mut db), before, "something was written");
    }

    /// The accounts there are, taken through the settling of their houses:
    /// for a copy of the server's own database, its name ending in
    /// `_scratch` (`RT_TEST_DB`), before the server is first started on the
    /// real one with houses as a setting of the plot. **It writes to the
    /// copy** what starting the server would. Every account has what it
    /// had and what was paid back, to the coin; whatever stood stands;
    /// nothing else of it changed; and a second time changes nothing.
    #[test]
    #[ignore = "needs a copy of the database: RT_TEST_DB"]
    fn the_accounts_there_are_have_their_houses_settled_once() {
        let mut db = scratch();
        db.batch_execute(crate::accounts::SCHEMA).expect("the tables");
        let before = rows(&mut db);
        let lines_before = paid_back(&mut db).len();
        let would = would_settle(&mut db).expect("read");
        let (written, coins, gems) = settle_houses(&mut db).expect("settled");
        let after = rows(&mut db);
        assert_eq!(before.len(), after.len(), "an account came or went");
        let mut paid_lines = 0;
        for (was, is) in before.iter().zip(&after) {
            let id = was.0;
            // Its name, its look and the coins in its piggy banks, never.
            assert_eq!((was.0, &was.1, &was.2, &was.7), (is.0, &is.1, &is.2, &is.7), "account {id}");
            let settling = would.iter().find(|(of, ..)| *of == id).and_then(|(_, _, would)| would.as_ref().ok().cloned().flatten());
            let Some(settling) = settling else {
                assert_eq!(was, is, "account {id} was to be left as it is");
                continue;
            };
            assert_eq!(is.3, was.3 + i64::from(settling.settled.coins), "account {id}: its coins");
            assert_eq!(is.4, was.4 + i64::from(settling.settled.gems), "account {id}: its gems");
            assert_eq!(is.5.as_deref(), Some(settling.bag.as_str()), "account {id}: its bag");
            assert_eq!(is.6, settling.workings.clone().or(was.6.clone()), "account {id}: what works on its plot");
            paid_lines += usize::from(settling.settled.coins > 0);
            // What stood stands, where it stood, but what was never read;
            // the house of the plot among it, and no other house anywhere.
            let was_kept: Kept = serde_json::from_str(was.5.as_deref().expect("a bag")).expect("it read");
            let (bag, _) = read(0, is.5.as_deref());
            for stood in &was_kept.stands {
                let never_read = settling.let_go.iter().any(|gone| *gone == format!("the {} standing under {}", stood.kind, stood.id));
                let second_house = bag::is_house(&stood.kind) && bag.house() != Some(stood);
                assert!(bag.stands.contains(stood) || never_read || second_house, "account {id}: the {} under {} no longer stands", stood.kind, stood.id);
            }
            assert!(bag.owned.iter().all(|(kind, _)| !bag::is_house(kind)), "account {id}: a house is still owned");
            assert_eq!(bag.house().map(|house| house.kind.clone()), settling.settled.house, "account {id}: its house");
            // Everything owned that is no house, as many as there were.
            for (kind, count) in &was_kept.owned {
                if !bag::is_house(kind) && roundtown_net::bag::thing(kind).is_some() {
                    assert_eq!(bag.count(kind), (*count).min(bag::MOST_OF_A_KIND), "account {id}: its {kind}");
                }
            }
        }
        assert_eq!(paid_back(&mut db).len(), lines_before + paid_lines, "the lines saying why");
        println!("{} accounts: {written} bags written, {coins} coins and {gems} gems paid back", before.len());
        // A second time, and the whole start after it: nothing.
        assert_eq!(settle_houses(&mut db).expect("settled again"), (0, 0, 0));
        assert_eq!(rows(&mut db), after);
        crate::accounts::set_up(&mut db).expect("set up");
        let started: Vec<Row> = rows(&mut db);
        for (was, is) in after.iter().zip(&started) {
            assert_eq!((was.3, was.4, &was.5, &was.6), (is.3, is.4, &is.5, &is.6), "account {}", was.0);
        }
    }

    #[test]
    fn a_device_that_asks_to_be_told_while_seated_is_told_as_if_it_had_just_sat_down() {
        let (mut app, bodies, devices) = town(2);
        app.world_mut().resource_mut::<Towns>().take_sat();
        app.world_mut().resource_mut::<Watchers>().0.clear();
        ask(&mut app, devices[0], bag::Ask::Watch);
        assert_eq!(app.world().resource::<Watchers>().0.get(&devices[0]), Some(&1));
        assert_eq!(app.world_mut().resource_mut::<Towns>().take_sat(), vec![(0, bodies[0])]);
    }
}
