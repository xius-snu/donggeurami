//! Ranks: a skill rating for each player in each game (since 2026-11-30;
//! Hajun: "i want each player to have skill rating for each of the
//! minigames. and i want to have the old overwatch ranking system as my
//! role model", and then "implement the rank mechanics officially using
//! ranksystem.txt, as well as the AIs rank implementation"). The rules are
//! his `assets/ranks/ranksystem.txt`, with my part of it filled in at his
//! word; everything both sides go by is here, the server alone rating.
//!
//! **Two numbers per player per game**, as Overwatch had: MMR, hidden, the
//! honest guess at how good someone is together with how sure it is
//! ([`Rating::mmr`], [`Rating::sigma`]); and SR, shown, which moves by a
//! readable amount after every game and is pulled toward MMR
//! ([`Rating::sr`]). Every rule about how it feels (placements, protection,
//! decay, a season's reset) acts on SR or on how sure MMR is, never on what
//! MMR believes.
//!
//! **A finish is a set of head-to-heads**: every pair of sides at a table
//! counts on its own, whoever placed higher having beaten the other, a tie
//! half each, MMR saying what each pair was expected to do (Weng and Lin's
//! Bradley-Terry rating, OpenSkill's; [`rate`]). So a lopsided table is
//! still fair, and nothing needs matchmaking to mean something. A team is
//! rated as its members together, the change shared by how unsure of each
//! the rating is. **The computer's players count as players do, at the SR
//! of the level each was picked at** ([`Tier::computer_sr`]), which never
//! changes: with nearly every seat the computer's, the scale holds still.
//!
//! **Placements**: a new account is very unsure, at 1000, hidden, for five
//! games ([`PLACEMENTS`]); then shown a little under its MMR, and never
//! above Diamond the first time ([`FIRST_MOST`]). **After them**, about
//! +15 for first and -15 for last of four equals ([`K`]), x1.5 to x0.5 by
//! how far SR is from MMR ([`PULL`]); the top half of a table never loses
//! SR and the bottom half never gains. **Tiers** are Hajun's bands
//! ([`Tier`]); three games of protection after going up one ([`GUARD`]);
//! from Diamond, a week away loses 12 a day, never under 1500 ([`decay`]).
//! **Seasons** run two months ([`Season`]); at the end of one, gems by the
//! best tier reached and a title for each game placed in ([`gems_for`],
//! [`Title`]), and MMR pulled a fifth of the way to the game's middle
//! ([`RESET`]), five placements again. **Top 100**: the hundred highest SR
//! among those Master or above with twenty games of the season ([`TOP`]).
//!
//! **The computer's levels** ([`pick_tier`]): each of the computer's
//! players at a table is one of the seven tiers, thrown about the average
//! MMR of the people there (Hajun: "if the avg SR is like 1050, maybe 60%
//! of the ai can be gold, 40% can be silver"), and is called by it ("Gold
//! Ddong", [`computer_name`]).

use serde::{Deserialize, Serialize};

use crate::Minigame;

/// The games with a rank, in the selector's order: Blend In last, its card
/// put away while too few play (`games::OFF`). Bridge Race would be rated
/// as they are if its card came back; Last Stand never: there is nobody to
/// beat in it.
pub const GAMES: [Minigame; 4] = [Minigame::BridgeWars, Minigame::KnockOff, Minigame::HouseBuilder, Minigame::BlendIn];

/// Whether `game` is rated.
pub fn rated(game: Minigame) -> bool {
    GAMES.contains(&game) || game == Minigame::BridgeRace
}

/// The number a game is kept by in the database: the order the games came
/// in, which never changes.
pub fn number(game: Minigame) -> i16 {
    match game {
        Minigame::BridgeWars => 0,
        Minigame::HouseBuilder => 1,
        Minigame::BlendIn => 2,
        Minigame::KnockOff => 3,
        Minigame::BridgeRace => 4,
        Minigame::LastStand => 5,
    }
}

/// The game kept by `number`.
pub fn game_numbered(number: i16) -> Option<Minigame> {
    [Minigame::BridgeWars, Minigame::HouseBuilder, Minigame::BlendIn, Minigame::KnockOff, Minigame::BridgeRace, Minigame::LastStand]
        .into_iter()
        .find(|&game| self::number(game) == number)
}

// ---------------------------------------------------------------- numbers

/// Where everyone begins, MMR and SR alike: the bottom of Gold (Hajun's
/// answer, 2026-11-30: his bands came down to a quarter of a thousand each,
/// and his 2000 had become the Grandmaster line).
pub const START: f32 = 1000.0;
/// How unsure the rating is of someone new, and of someone back for a new
/// season at the least ([`RESET`]), in SR: as wide as a band and a fifth
/// either way, the first (350 until the same day: five firsts placed a
/// newcomer at MMR 2,186, five lasts at SR 1; Hajun's word for it since is
/// "semi-fast"); half a band, the second.
pub const START_SIGMA: f32 = 300.0;
pub const SEASON_SIGMA: f32 = 125.0;
/// How unsure a rating grows again each game, so that it never stops
/// learning: a game is a little news even about someone it knows well.
pub const TAU: f32 = 4.0;
/// The least a rating's unsureness shrinks to in one game, as a share of
/// what it was.
const KAPPA: f32 = 1e-4;
/// How many games are played unranked, the SR hidden: Hajun's five.
pub const PLACEMENTS: u8 = 5;
/// The most a first placement shows, ever: Master and above are climbed
/// into, never placed into.
pub const FIRST_MOST: u16 = 1749;
/// SR against equals at a table: about this for first of four, as much off
/// for last; and how far apart SR and MMR are for a win to count half again
/// (and a loss half), at the most.
pub const K: f32 = 15.0;
pub const PULL: f32 = 400.0;
/// The most SR shown, and the least.
pub const SR_MOST: u16 = 5000;
pub const SR_LEAST: u16 = 1;
/// Games after going up a tier that cannot take you out of it.
pub const GUARD: u8 = 3;
/// From Diamond: a week without playing a game, then this much a day off,
/// never under the line Diamond begins at.
pub const DECAY_FROM: u16 = 1500;
pub const DECAY_AFTER: u64 = 7 * DAY;
pub const DECAY_A_DAY: u16 = 12;
/// The Top 100: how many, from what SR, and with how many games of the
/// season.
pub const TOP: usize = 100;
pub const TOP_FROM: u16 = 1750;
pub const TOP_GAMES: u32 = 20;
/// At a new season: how much of how far MMR was from the game's middle it
/// keeps.
pub const RESET: f32 = 0.8;
/// A day, in seconds.
pub const DAY: u64 = 86_400;

/// How much luck each game has, in SR: the room a single game's play has
/// about someone's skill. Bigger spreads the same people wider over the
/// bands ([`rate`]); a dial for each game, set once a season, every game
/// alike to begin with.
pub fn beta(game: Minigame) -> f32 {
    match game {
        Minigame::BridgeWars | Minigame::KnockOff | Minigame::HouseBuilder | Minigame::BlendIn => 125.0,
        Minigame::BridgeRace | Minigame::LastStand => 125.0,
    }
}

// ------------------------------------------------------------------ tiers

/// Hajun's tiers, by SR: bronze to 749, silver to 999, gold to 1249,
/// platinum to 1499, diamond to 1749, master to 1999, grandmaster from 2000.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Tier {
    Bronze,
    Silver,
    Gold,
    Platinum,
    Diamond,
    Master,
    Grandmaster,
}

impl Tier {
    pub const ALL: [Tier; 7] = [Tier::Bronze, Tier::Silver, Tier::Gold, Tier::Platinum, Tier::Diamond, Tier::Master, Tier::Grandmaster];

    /// The tier `sr` is in.
    pub fn of(sr: u16) -> Tier {
        Tier::ALL.into_iter().rev().find(|tier| sr >= tier.floor()).unwrap_or(Tier::Bronze)
    }

    /// Where it begins.
    pub fn floor(self) -> u16 {
        match self {
            Tier::Bronze => SR_LEAST,
            Tier::Silver => 750,
            Tier::Gold => 1000,
            Tier::Platinum => 1250,
            Tier::Diamond => 1500,
            Tier::Master => 1750,
            Tier::Grandmaster => 2000,
        }
    }

    /// Its place among the seven, from 0.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The SR one of the computer's players of this level counts as, which
    /// never changes: the middle of its band, a band apart each (bronze's
    /// near its top: few people are far under 750). Each level plays to
    /// match, by AI-against-AI games.
    pub fn computer_sr(self) -> f32 {
        625.0 + 250.0 * self.index() as f32
    }

    /// How good the computer's players of this level are, from 0 (bronze)
    /// to 1 (grandmaster): what each game's computer scales its play by.
    pub fn competence(self) -> f32 {
        self.index() as f32 / 6.0
    }

    /// What the computer's players were before levels came, all of them:
    /// "gold (close to silver)", Hajun's feel of them. Offline, every one
    /// is about this.
    pub const BEFORE: f32 = 0.3;
}

/// The level of each of the computer's players at a table whose people's
/// average MMR is `average`, by `roll` (0 to 1): one of the two levels
/// either side of it, the nearer the likelier (Hajun: "if the avg SR is
/// like 1050, maybe 60% of the ai can be gold, 40% can be silver. if the
/// avg sr is like 1230, maybe 50% of the ai can be gold, 50% can be
/// platinum level ai. obv its not deterministic but weighted
/// probability"); now and then (a tenth of the time) one further out
/// either way, for a table that is not all of a kind.
pub fn pick_tier(average: f32, roll: f32) -> Tier {
    let at = ((average - Tier::Bronze.computer_sr()) / 250.0).clamp(0.0, 6.0);
    let below = at.floor() as usize;
    let above = (below + 1).min(6);
    let toward_above = at - below as f32;
    let roll = roll.clamp(0.0, 0.999_999);
    // A tenth of the time, a level out from the two: half of that below,
    // half above.
    let index = if roll < 0.05 {
        below.saturating_sub(1)
    } else if roll >= 0.95 {
        (above + 1).min(6)
    } else {
        let within = (roll - 0.05) / 0.9;
        if within < toward_above { above } else { below }
    };
    Tier::ALL[index]
}

/// One of the computer's players' name at a level: the level's word first
/// (Hajun, 2026-11-30, "for now, make the name of the AI bots have their
/// rank first in their name so its like "Gold Ddong" or "Diamond
/// Ddalgi"").
pub fn computer_name(tier: Tier, name: &str) -> String {
    format!("{} {name}", tier_word(tier))
}

/// A tier's name, as the server writes it into the computer's names; the
/// device has its own words for it (`assets/ui.ron`).
pub fn tier_word(tier: Tier) -> &'static str {
    match tier {
        Tier::Bronze => "Bronze",
        Tier::Silver => "Silver",
        Tier::Gold => "Gold",
        Tier::Platinum => "Platinum",
        Tier::Diamond => "Diamond",
        Tier::Master => "Master",
        Tier::Grandmaster => "Grandmaster",
    }
}

// -------------------------------------------------------------- a rating

/// One player's rating in one game.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Rating {
    /// The season these numbers are of.
    pub season: u16,
    /// Hidden: the guess at how good, and how unsure of it.
    pub mmr: f32,
    pub sigma: f32,
    /// Shown, once placed this season; the placements played this season
    /// (to [`PLACEMENTS`]); games played this season; the highest SR of
    /// the season.
    pub sr: Option<u16>,
    pub placing: u8,
    pub games: u32,
    pub best: Option<u16>,
    /// Games of protection left after going up a tier ([`GUARD`]).
    pub guard: u8,
    /// When the last game of it was, in seconds since 1970 (what decay
    /// goes by).
    pub played: u64,
    /// Placed in some season before: a placement then is not a first one.
    pub placed_ever: bool,
}

impl Rating {
    /// Someone new, in `season`.
    pub fn new(season: u16) -> Self {
        Self {
            season,
            mmr: START,
            sigma: START_SIGMA,
            sr: None,
            placing: 0,
            games: 0,
            best: None,
            guard: 0,
            played: 0,
            placed_ever: false,
        }
    }

    /// The SR shown at `now`: decayed if it has been a while ([`decay`]).
    pub fn shown(&self, now: u64) -> Option<u16> {
        self.sr.map(|sr| decay(sr, self.played, now))
    }

    /// What it counts as for picking the computer's level and for a group's
    /// average: its SR, or while placing its MMR.
    pub fn standing(&self, now: u64) -> f32 {
        self.shown(now).map_or(self.mmr, f32::from)
    }

    /// Into `season` from an older one ([`RESET`]): MMR pulled toward
    /// `middle`, the rating less sure of it, and placements again.
    pub fn roll_into(&mut self, season: u16, middle: f32) {
        if season <= self.season {
            return;
        }
        if self.sr.is_some() {
            self.placed_ever = true;
        }
        self.season = season;
        self.mmr = middle + (self.mmr - middle) * RESET;
        self.sigma = self.sigma.max(SEASON_SIGMA);
        self.sr = None;
        self.placing = 0;
        self.games = 0;
        self.best = None;
        self.guard = 0;
    }
}

/// SR `sr`, last played at `played`, as it is at `now`: from Diamond, a
/// week without a game and then [`DECAY_A_DAY`] a day off, never under
/// [`DECAY_FROM`]; anything under Diamond as it was.
pub fn decay(sr: u16, played: u64, now: u64) -> u16 {
    if sr <= DECAY_FROM || played == 0 || now <= played + DECAY_AFTER {
        return sr;
    }
    let days = (now - played - DECAY_AFTER) / DAY;
    let off = (days.min(u64::from(u16::MAX)) as u32 * u32::from(DECAY_A_DAY)).min(u32::from(u16::MAX)) as u16;
    sr.saturating_sub(off).max(DECAY_FROM)
}

// ---------------------------------------------------------------- the math

/// Someone at a table, as the math sees them: their MMR and how unsure of
/// it; the computer's players sure of theirs, which never moves.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Player {
    pub mu: f32,
    pub sigma: f32,
    pub fixed: bool,
}

impl Player {
    /// A person by their rating.
    pub fn person(rating: &Rating) -> Self {
        Self {
            mu: rating.mmr,
            sigma: rating.sigma,
            fixed: false,
        }
    }

    /// One of the computer's players at `tier`.
    pub fn computer(tier: Tier) -> Self {
        Self {
            mu: tier.computer_sr(),
            sigma: 0.0,
            fixed: true,
        }
    }
}

/// A side at a table: a team, or one player alone; and where it came, from
/// 0, sides that tied sharing a place.
#[derive(Clone, PartialEq, Debug)]
pub struct Side {
    pub players: Vec<Player>,
    pub place: u8,
}

/// What a game came to for every player at it ([`rate`]): each one's new
/// MMR and unsureness (the computer's as they were), and for each side how
/// it did against what was expected of it, from -1 to 1 (a side that beat
/// everyone it was even with, a half).
#[derive(Clone, PartialEq, Debug)]
pub struct Rated {
    pub players: Vec<Vec<Player>>,
    pub score: Vec<f32>,
}

/// Weng and Lin's Bradley-Terry rating, every pair of sides played against
/// each other: each side's skill the average of its players', its
/// unsureness theirs on average; every person's change their side's, by how
/// unsure of them it is against the rest of their side (one of the
/// computer's, sure of itself, takes none of it, so that a person with the
/// computer for a teammate moves as they would alone). A side's pairs are
/// averaged, not summed (since 2026-11-30, "semi-fast"): a game is worth one
/// head-to-head however many sides it has, first of four moving as far as
/// beating one, and first of eight no further.
pub fn rate(sides: &[Side], beta: f32) -> Rated {
    let teams: Vec<(f32, f32)> = sides
        .iter()
        .map(|side| {
            let n = side.players.len().max(1) as f32;
            let mu = side.players.iter().map(|player| player.mu).sum::<f32>() / n;
            let sigma2 = side.players.iter().map(|player| player.sigma * player.sigma + if player.fixed { 0.0 } else { TAU * TAU }).sum::<f32>() / n;
            (mu, sigma2)
        })
        .collect();
    let mut players = Vec::with_capacity(sides.len());
    let mut score = Vec::with_capacity(sides.len());
    for (i, side) in sides.iter().enumerate() {
        let (mu_i, s2_i) = teams[i];
        let (mut omega, mut delta, mut against) = (0.0f32, 0.0f32, 0.0f32);
        let others = sides.len().saturating_sub(1).max(1) as f32;
        for (q, other) in sides.iter().enumerate() {
            if q == i {
                continue;
            }
            let (mu_q, s2_q) = teams[q];
            let c = (s2_i + s2_q + 2.0 * beta * beta).sqrt();
            let p = 1.0 / (1.0 + ((mu_q - mu_i) / c).exp());
            let s = if side.place < other.place {
                1.0
            } else if side.place == other.place {
                0.5
            } else {
                0.0
            };
            omega += s2_i / c * (s - p);
            let gamma = s2_i.sqrt() / c;
            delta += gamma * s2_i / (c * c) * p * (1.0 - p);
            against += s - p;
        }
        score.push(against / others);
        omega /= others;
        delta /= others;
        let n = side.players.len() as f32;
        let unsure: f32 = side.players.iter().filter(|player| !player.fixed).map(|player| player.sigma * player.sigma + TAU * TAU).sum();
        players.push(
            side.players
                .iter()
                .map(|player| {
                    if player.fixed || unsure <= 0.0 {
                        return *player;
                    }
                    let s2 = player.sigma * player.sigma + TAU * TAU;
                    let weight = n * s2 / unsure;
                    let mu = player.mu + weight * omega;
                    let sigma2 = s2 * (1.0 - weight * delta).max(KAPPA);
                    Player {
                        mu,
                        sigma: sigma2.sqrt(),
                        fixed: false,
                    }
                })
                .collect(),
        );
    }
    Rated { players, score }
}

/// What a game did to someone's rating, for their device to show: the SR
/// before and after (None while placing), the placements played this
/// season, the change, and whether they went up or down a tier.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Change {
    pub game: Minigame,
    pub before: Option<u16>,
    pub after: Option<u16>,
    pub placing: u8,
    pub delta: i16,
    pub promoted: bool,
    pub demoted: bool,
}

/// `rating`, a person's, after a game in which they came `place` of
/// `sides` (sides tied sharing a place), their side having done `score`
/// against what was expected of it, MMR now `after` ([`rate`]), at `now`.
/// Placing: counted, and after the last of them the SR shown; placed: the
/// SR moved ([`step`]). Returns what it did.
pub fn apply(game: Minigame, rating: &mut Rating, after: Player, place: u8, sides: usize, score: f32, now: u64) -> Change {
    let before = rating.shown(now);
    // Whatever decay there was is so from now on.
    rating.sr = before;
    rating.mmr = after.mu;
    rating.sigma = after.sigma;
    rating.games = rating.games.saturating_add(1);
    rating.played = now;
    let mut change = Change {
        game,
        before,
        after: None,
        placing: rating.placing,
        delta: 0,
        promoted: false,
        demoted: false,
    };
    match rating.sr {
        None => {
            rating.placing = (rating.placing + 1).min(PLACEMENTS);
            change.placing = rating.placing;
            if rating.placing >= PLACEMENTS {
                let most = if rating.placed_ever { SR_MOST } else { FIRST_MOST };
                let shown = (rating.mmr - rating.sigma * 0.5).round().clamp(f32::from(SR_LEAST), f32::from(most)) as u16;
                rating.sr = Some(shown);
                rating.best = Some(shown);
                rating.guard = 0;
                rating.placed_ever = true;
                change.after = Some(shown);
            }
        }
        Some(sr) => {
            let next = step(sr, rating.mmr, place, sides, score);
            // Up a tier: a few games it cannot take you out of again. Down
            // one while they last: held at its line.
            let (was, now_tier) = (Tier::of(sr), Tier::of(next));
            let next = if now_tier < was && rating.guard > 0 { was.floor() } else { next };
            rating.guard = rating.guard.saturating_sub(1);
            if Tier::of(next) > was {
                rating.guard = GUARD;
                change.promoted = true;
            }
            change.demoted = Tier::of(next) < was;
            rating.sr = Some(next);
            rating.best = Some(rating.best.map_or(next, |best| best.max(next)));
            change.after = Some(next);
            change.delta = i16::try_from(i32::from(next) - i32::from(sr)).unwrap_or(0);
        }
    }
    change
}

/// SR `sr` after a game that came `place` of `sides`, its side having done
/// `score` against what was expected ([`rate`]), MMR being `mmr`: about
/// [`K`] for first of four equals, as much off for last; half again more
/// for a win and half less for a loss as SR is under MMR by [`PULL`], and
/// the other way round; the top half of a table never losing anything,
/// and the bottom half never gaining, a point at the least either way
/// (Overwatch's "a win never costs SR"); the exact middle as it comes.
pub fn step(sr: u16, mmr: f32, place: u8, sides: usize, score: f32) -> u16 {
    let base = 2.0 * K * score;
    let gap = ((mmr - f32::from(sr)) / PULL).clamp(-0.5, 0.5);
    let mut delta = if base >= 0.0 { base * (1.0 + gap) } else { base * (1.0 - gap) };
    let middle = (sides.max(1) as f32 - 1.0) * 0.5;
    let place = f32::from(place);
    if place < middle {
        delta = delta.max(1.0);
    } else if place > middle {
        delta = delta.min(-1.0);
    }
    (f32::from(sr) + delta).round().clamp(f32::from(SR_LEAST), f32::from(SR_MOST)) as u16
}

// ----------------------------------------------------------------- seasons

/// A season of ranks: its number, and when it begins and ends, in seconds
/// since 1970. Every two months, each ending as the 1st of February, April,
/// June, August, October or December begins in Korea; the first from the
/// day ranks came to the end of January 2027.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Season {
    pub number: u16,
    pub begins: u64,
    pub ends: u64,
}

/// Seconds since 1970 of midnight in Korea (nine hours ahead) as the first
/// of `month` (1 to 12) of `year` begins.
fn korean_month_begins(year: i64, month: u32) -> u64 {
    // Days from 1970-01-01 to the date (Howard Hinnant's civil arithmetic).
    let (y, m) = if month <= 2 { (year - 1, i64::from(month) + 9) } else { (year, i64::from(month) - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    (days * 86_400 - 9 * 3_600).max(0) as u64
}

/// When season `number` ends: season 1 as February 2027 begins in Korea,
/// and each after two months later.
pub fn season_ends(number: u16) -> u64 {
    // Months counted from January of year 0: February 2027, then on by two.
    let months = 2027 * 12 + 1 + 2 * i64::from(number.max(1) - 1);
    korean_month_begins(months / 12, (months % 12) as u32 + 1)
}

/// The season `now` (seconds since 1970) is in.
pub fn season_at(now: u64) -> Season {
    let mut number = 1u16;
    while now >= season_ends(number) && number < u16::MAX {
        number += 1;
    }
    let begins = if number == 1 { 0 } else { season_ends(number - 1) };
    Season {
        number,
        begins,
        ends: season_ends(number),
    }
}

/// What a season's end gives for a game placed in: gems by the best tier
/// reached in it (and more for the Top 100 at the end).
pub fn gems_for(best: Tier, top: Option<u16>) -> u32 {
    if top.is_some() {
        return 150;
    }
    match best {
        Tier::Bronze => 5,
        Tier::Silver => 10,
        Tier::Gold => 15,
        Tier::Platinum => 25,
        Tier::Diamond => 40,
        Tier::Master => 60,
        Tier::Grandmaster => 100,
    }
}

/// A title a season's end gives, for a game placed in, to wear under your
/// name: "S1 Knock Off Diamond", or in the Top 100 at the end "S1 Bridge
/// Wars Top 25" (Hajun's own, on his profile's picture), its words the
/// device's own.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Title {
    pub season: u16,
    pub game: Minigame,
    pub tier: Tier,
    /// In the Top 100 at the end: the bracket, 1, 10, 25, 50 or 100.
    pub top: Option<u16>,
}

/// The bracket of the Top 100 place `place` (1 to 100).
pub fn top_bracket(place: u16) -> u16 {
    [1, 10, 25, 50, 100].into_iter().find(|&bracket| place <= bracket).unwrap_or(100)
}

// ------------------------------------------------------------- the boards

/// Whether someone with `sr` and `games` this season stands in the Top 100
/// by those (their place among them is the board's to say).
pub fn top_worthy(sr: u16, games: u32) -> bool {
    sr >= TOP_FROM && games >= TOP_GAMES
}

/// One row of a game's board ([`Board`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Row {
    /// From 1.
    pub place: u16,
    pub who: u64,
    pub name: String,
    pub tag: u16,
    pub sr: u16,
    pub games: u32,
    /// In the Top 100 ([`top_worthy`]).
    pub top: bool,
}

/// A game's board this season: everyone placed, the highest SR first, a
/// hundred of them at the most; and the asker's own row under it if they are
/// placed and not among them.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Board {
    pub game: Minigame,
    pub season: u16,
    pub rows: Vec<Row>,
    pub mine: Option<Row>,
}

// --------------------------------------------------------------- messages

/// Where someone stands in one game, as their device is told.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Standing {
    pub game: Minigame,
    /// Shown, once placed this season.
    pub sr: Option<u16>,
    /// Placements played this season.
    pub placing: u8,
    /// Games this season.
    pub games: u32,
    /// Their place in the Top 100, if they are in it.
    pub top: Option<u16>,
    /// Their group's average, if they are in one ("Group: 1020 SR").
    pub group: Option<u16>,
}

/// Where someone stands in every game, this season, and the titles they
/// have.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Standings {
    pub season: Season,
    pub games: Vec<Standing>,
    pub titles: Vec<Title>,
}

/// What a device asks of ranks ([`crate::Ask::Rank`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Ask {
    /// Tell me where I stand ([`Tell::Mine`]), now and as it changes; and
    /// what each game does to it ([`Tell::Changed`]). Said once, on coming
    /// online.
    Watch,
    /// This game's board this season ([`Tell::Board`]).
    Board(Minigame),
}

/// What the server tells a device that asked of ranks ([`crate::Tell::Rank`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Tell {
    Mine(Standings),
    Changed(Change),
    Board(Board),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equals(n: usize, at: f32) -> Vec<Side> {
        (0..n)
            .map(|place| Side {
                players: vec![Player { mu: at, sigma: 50.0, fixed: false }],
                place: place as u8,
            })
            .collect()
    }

    #[test]
    fn hajuns_bands_and_the_computer_s_levels_in_the_middle_of_them() {
        assert_eq!([749, 750, 999, 1000, 1249, 1250, 1499, 1500, 1749, 1750, 1999, 2000, 4000].map(Tier::of), [
            Tier::Bronze,
            Tier::Silver,
            Tier::Silver,
            Tier::Gold,
            Tier::Gold,
            Tier::Platinum,
            Tier::Platinum,
            Tier::Diamond,
            Tier::Diamond,
            Tier::Master,
            Tier::Master,
            Tier::Grandmaster,
            Tier::Grandmaster
        ]);
        for tier in Tier::ALL {
            let sr = tier.computer_sr();
            assert_eq!(Tier::of(sr as u16), tier, "{tier:?} plays at {sr}");
        }
        assert_eq!(computer_name(Tier::Gold, "Ddong"), "Gold Ddong");
    }

    #[test]
    fn the_computer_s_level_is_thrown_about_the_people_s_average() {
        // Hajun's two: 1050 mostly gold and silver, 1230 gold and platinum.
        let count = |average: f32| {
            let mut counts = [0usize; 7];
            for n in 0..1000 {
                counts[pick_tier(average, (n as f32 + 0.5) / 1000.0).index()] += 1;
            }
            counts
        };
        let at_1050 = count(1050.0);
        assert!(at_1050[Tier::Gold.index()] > 500 && at_1050[Tier::Silver.index()] > 200, "{at_1050:?}");
        assert!(at_1050[Tier::Gold.index()] + at_1050[Tier::Silver.index()] >= 900);
        let at_1230 = count(1230.0);
        assert!(at_1230[Tier::Gold.index()] > 350 && at_1230[Tier::Platinum.index()] > 350, "{at_1230:?}");
        // Far down or far up: the end levels.
        assert_eq!(pick_tier(100.0, 0.5), Tier::Bronze);
        assert_eq!(pick_tier(4000.0, 0.5), Tier::Grandmaster);
    }

    #[test]
    fn first_of_four_equals_is_about_fifteen_and_last_as_much_off() {
        let rated = rate(&equals(4, 1200.0), 125.0);
        let deltas: Vec<i32> = (0..4).map(|place| i32::from(step(1200, 1200.0, place as u8, 4, rated.score[place])) - 1200).collect();
        assert_eq!(deltas, [15, 5, -5, -15]);
        // Everyone's MMR moved the same way.
        assert!(rated.players[0][0].mu > 1200.0 && rated.players[3][0].mu < 1200.0);
    }

    #[test]
    fn the_top_half_never_loses_and_the_bottom_half_never_gains() {
        // A favourite second of four, and an underdog third.
        assert!(step(1800, 1800.0, 1, 4, -0.4) > 1800);
        assert!(step(800, 800.0, 2, 4, 0.4) < 800);
        // Second of eight never loses, fifth never gains; the middle of
        // three as it comes.
        assert!(step(1000, 1000.0, 1, 8, -0.9) > 1000);
        assert!(step(1000, 1000.0, 4, 8, 0.9) < 1000);
        assert_eq!(step(1000, 1000.0, 1, 3, 0.0), 1000);
        // Pulled toward MMR: a win from under it is worth more.
        assert!(step(1000, 1300.0, 0, 4, 0.5) > step(1000, 1000.0, 0, 4, 0.5));
        assert!(step(1000, 1300.0, 3, 4, -0.5) > step(1000, 1000.0, 3, 4, -0.5));
    }

    #[test]
    fn the_computer_s_players_never_move_and_a_person_with_one_for_a_teammate_moves_as_alone() {
        let person = Player { mu: 1000.0, sigma: 200.0, fixed: false };
        let alone = rate(&[Side { players: vec![person], place: 0 }, Side { players: vec![Player::computer(Tier::Gold)], place: 1 }], 125.0);
        let teamed = rate(
            &[
                Side { players: vec![person, Player::computer(Tier::Gold)], place: 0 },
                Side { players: vec![Player::computer(Tier::Gold), Player::computer(Tier::Gold)], place: 1 },
            ],
            125.0,
        );
        assert_eq!(teamed.players[1][0], Player::computer(Tier::Gold));
        assert_eq!(teamed.players[0][1], Player::computer(Tier::Gold));
        let (moved_alone, moved_teamed) = (alone.players[0][0].mu - 1000.0, teamed.players[0][0].mu - 1000.0);
        assert!(moved_alone > 10.0 && (moved_alone - moved_teamed).abs() < moved_alone * 0.35, "{moved_alone} {moved_teamed}");
    }

    #[test]
    fn five_placements_then_a_little_under_mmr_never_past_diamond_the_first_time() {
        let mut rating = Rating::new(1);
        for game in 0..PLACEMENTS {
            let won = Player { mu: rating.mmr + 400.0, sigma: rating.sigma * 0.8, fixed: false };
            let change = apply(Minigame::KnockOff, &mut rating, won, 0, 4, 0.5, 1_000 + u64::from(game));
            assert_eq!(change.placing, game + 1);
            assert_eq!(change.after.is_some(), game + 1 == PLACEMENTS);
        }
        let shown = rating.sr.expect("placed");
        assert_eq!(shown, FIRST_MOST, "MMR {} capped", rating.mmr);
        assert!(rating.placed_ever);
        // Another season: no cap.
        rating.roll_into(2, 1100.0);
        assert_eq!((rating.sr, rating.placing, rating.games), (None, 0, 0));
        rating.mmr = 2600.0;
        for game in 0..PLACEMENTS {
            let after = Player { mu: rating.mmr, sigma: 60.0, fixed: false };
            apply(Minigame::KnockOff, &mut rating, after, 0, 4, 0.5, 2_000 + u64::from(game));
        }
        assert!(rating.sr.expect("placed") > FIRST_MOST);
    }

    /// A newcomer's five placements of Knock Off against the computer at
    /// their level (as the server seats it, `pick_tier` about their MMR),
    /// coming `places` (of four) each game: where they are placed, and
    /// their MMR after.
    fn placed_after(places: [u8; 5]) -> (u16, f32) {
        let mut rating = Rating::new(1);
        for (game, &place) in places.iter().enumerate() {
            let tier = pick_tier(rating.standing(0), 0.5);
            let mut others = (0..4u8).filter(|&other| other != place);
            let sides: Vec<Side> = (0..4)
                .map(|seat| {
                    if seat == 0 {
                        Side { players: vec![Player::person(&rating)], place }
                    } else {
                        Side { players: vec![Player::computer(tier)], place: others.next().unwrap() }
                    }
                })
                .collect();
            let rated = rate(&sides, beta(Minigame::KnockOff));
            apply(Minigame::KnockOff, &mut rating, rated.players[0][0], place, 4, rated.score[0], 1_000 + game as u64);
        }
        (rating.sr.expect("placed"), rating.mmr)
    }

    #[test]
    #[ignore]
    fn placements_as_they_go() {
        for places in [[0; 5], [0, 0, 0, 1, 0], [0, 1, 0, 1, 0], [1; 5], [1, 2, 1, 2, 1], [2; 5], [3; 5], [0, 3, 0, 3, 0]] {
            println!("{places:?}: placed {:?}", placed_after(places));
        }
    }

    #[test]
    fn up_a_tier_three_games_cannot_take_you_out_of_it() {
        let mut rating = Rating { sr: Some(1245), placing: PLACEMENTS, ..Rating::new(1) };
        let change = apply(Minigame::BridgeWars, &mut rating, Player { mu: 1245.0, sigma: 50.0, fixed: false }, 0, 4, 0.5, 10);
        assert!(change.promoted && rating.sr.unwrap() >= 1250 && rating.guard == GUARD);
        for _ in 0..GUARD {
            apply(Minigame::BridgeWars, &mut rating, Player { mu: 1245.0, sigma: 50.0, fixed: false }, 3, 4, -0.5, 20);
            assert!(rating.sr.unwrap() >= 1250, "{rating:?}");
        }
        apply(Minigame::BridgeWars, &mut rating, Player { mu: 1245.0, sigma: 50.0, fixed: false }, 3, 4, -0.5, 30);
        assert!(rating.sr.unwrap() < 1250);
    }

    #[test]
    fn a_week_away_from_diamond_up_costs_twelve_a_day_never_under_its_line() {
        let played = 1_000_000;
        assert_eq!(decay(1800, played, played + 6 * DAY), 1800);
        assert_eq!(decay(1800, played, played + DECAY_AFTER + 3 * DAY), 1800 - 36);
        assert_eq!(decay(1800, played, played + 400 * DAY), DECAY_FROM);
        assert_eq!(decay(1400, played, played + 400 * DAY), 1400);
    }

    #[test]
    fn seasons_are_two_months_each_ending_as_a_month_begins_in_korea() {
        // Season 1 ends 2027-02-01 00:00 KST, 2027-01-31 15:00 UTC.
        assert_eq!(season_ends(1), 1_801_407_600);
        // 2026-11-30 12:00 UTC: season 1.
        let now = 1_796_040_000;
        assert_eq!(season_at(now).number, 1);
        assert_eq!(season_at(season_ends(1)).number, 2);
        assert_eq!(season_at(season_ends(1) - 1).number, 1);
        // Season 2 ends as April begins: 2027-03-31 15:00 UTC.
        assert_eq!(season_ends(2), 1_806_505_200);
        assert_eq!(season_at(season_ends(2)).begins, season_ends(2));
        assert_eq!(top_bracket(1), 1);
        assert_eq!(top_bracket(25), 25);
        assert_eq!(top_bracket(26), 50);
    }

    /// People of known skill playing tables of four with the computer at
    /// levels about their own: does each land in their band, and keep
    /// their order? A town of twelve, the computer in most seats.
    #[test]
    fn twelve_people_mostly_against_the_computer_are_ranked_in_order() {
        let mut dice = crate::bots::Dice::new(17);
        let skills: Vec<f32> = (0..12).map(|n| 600.0 + 130.0 * n as f32).collect();
        let mut ratings: Vec<Rating> = (0..12).map(|_| Rating::new(1)).collect();
        for game in 0..2400 {
            let me = game % 12;
            let tier = pick_tier(ratings[me].standing(0), dice.roll());
            let mut sides = vec![Side { players: vec![Player::person(&ratings[me])], place: 0 }];
            let mut perf = vec![skills[me] + 177.0 * dice.bell()];
            for _ in 0..3 {
                sides.push(Side { players: vec![Player::computer(tier)], place: 0 });
                perf.push(tier.computer_sr() + 177.0 * dice.bell());
            }
            let mut order: Vec<usize> = (0..4).collect();
            order.sort_by(|a, b| perf[*b].total_cmp(&perf[*a]));
            for (place, &side) in order.iter().enumerate() {
                sides[side].place = place as u8;
            }
            let rated = rate(&sides, 125.0);
            let place = sides[0].place;
            apply(Minigame::KnockOff, &mut ratings[me], rated.players[0][0], place, 4, rated.score[0], 1 + game as u64);
        }
        let shown: Vec<f32> = ratings.iter().map(|rating| f32::from(rating.sr.expect("placed"))).collect();
        let mut out_of_order = 0;
        for pair in shown.windows(2) {
            if pair[1] < pair[0] {
                out_of_order += 1;
            }
        }
        assert!(out_of_order <= 3, "{shown:?}");
        for (skill, sr) in skills.iter().zip(&shown) {
            assert!((skill - sr).abs() < 260.0, "skill {skill}, SR {sr}: {shown:?}");
        }
    }
}
