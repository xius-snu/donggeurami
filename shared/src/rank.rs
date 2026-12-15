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
//! **Everyone begins at Bronze** (since later on 2026-11-30, Hajun's; five
//! placements with nothing shown until then): a new account is at MMR 1000,
//! very unsure, and shown at 600 SR from its first game ([`START_SR`]).
//! **While SR is under MMR it climbs**, by place alone: 160 for first of a
//! table to 30 for last ([`climb`]), so that average play is Gold by the
//! fifth game and three firsts by the third. **After that**, about +15 for
//! first and -15 for last of four equals ([`K`]), x1.5 to x0.5 by how far
//! SR is from MMR ([`PULL`]); the top half of a table never loses SR and
//! the bottom half never gains. **Tiers** are Hajun's bands ([`Tier`]);
//! three games of protection after going up one ([`GUARD`]); from Diamond,
//! a week away loses 12 a day, never under 1500 ([`decay`]). **Seasons**
//! run three days (since 2026-12-06, Hajun's "for now"; two months until
//! then; [`Season`], [`Calendar`]); at the end of one, gems by the best
//! tier reached and **a title for each game played in, the only titles
//! there are** ([`gems_for`], [`Title`]: "S1 Grandmaster Bridge Wars", or
//! "S1 Top 2 Bridge Wars" for the Top 100), and **a soft reset**
//! ([`Rating::roll_into`]): SR pulled 35% of the way back to 600
//! ([`soft_reset`]) and MMR a tenth of the way to the game's middle
//! ([`RESET`]), where SR went back to 600 for everyone, to climb again.
//! **The climb is a newcomer's, once in a rating's life**, never again at
//! a new season. **Top 100**: the hundred highest SR among those Master or
//! above with five games of the season ([`TOP`]).
//!
//! **The computer's levels** ([`pick_tier`]): each of the computer's
//! players at a table is one of the seven tiers, thrown about the average
//! SR of the people there (Hajun: "if the avg SR is like 1050, maybe 60%
//! of the ai can be gold, 40% can be silver"), and is called by it ("Gold
//! Ddong", [`computer_name`]).

use serde::{Deserialize, Serialize};

use crate::{Minigame, Venue};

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

/// Where everyone's MMR begins, the hidden guess at how good they are: the
/// bottom of Gold (Hajun's answer, 2026-11-30: his bands came down to a
/// quarter of a thousand each, and his 2000 had become the Grandmaster
/// line).
pub const START: f32 = 1000.0;
/// **Where everyone's SR begins, shown from their first game** (since later
/// on 2026-11-30; Hajun: "i dont like that at first your rank starts at
/// unranked. it should atleast visually start at bronze ... so there is no
/// more 'placement match' concept just everyone start at bronze"): near
/// the top of Bronze. Until then five placements were played with nothing
/// shown, and the first SR was MMR less half its unsureness.
pub const START_SR: u16 = 600;
/// **How far a game takes SR up while it climbs to where the rating has
/// them**, under their MMR ([`climb`]): first of a table this much, last
/// this much, the places between in a straight line, whatever the game
/// expected of them (Hajun: "lets say a new account, u play bridgewars and
/// u win 1st place in ur first match, then u promote to silver, then play
/// again, and u win but stay in silver ... u would be gold on ur 5th game
/// if u just play normal and maybe even 3rd game if u won 1st alot"). From
/// 600 at four to a table: a first is Silver (760), two are Silver still
/// (920), three are Gold (1080); seconds and thirds by turns are Gold on
/// the fifth game (1097); lasts climb 30 a game, to where the rating has
/// them. Mine, to his marks.
pub const CLIMB_FIRST: f32 = 160.0;
pub const CLIMB_LAST: f32 = 30.0;
/// How far past where the rating has someone (their MMR) their SR climbs,
/// before it moves as games go and settles back to it ([`PULL`]): so that
/// thirds and seconds by turns, which is about where an ordinary player
/// comes, are Gold by the fifth game as well. **A climb is once in a
/// rating's life** (since 2026-12-06; once a season until then, when a new
/// season put everyone back at 600): once over, SR is never climbed again
/// ([`Rating::placing`]), and a new season neither begins one again nor
/// ends one that is not over yet.
pub const CLIMB_PAST: f32 = 40.0;
/// How unsure the rating is of someone new, in SR: as wide as a band and a
/// fifth either way (350 until the same day: five firsts placed a newcomer
/// at MMR 2,186, five lasts at SR 1; Hajun's word for it since is
/// "semi-fast"); and the most a new season adds to how unsure it is of
/// someone ([`Rating::roll_into`]), half a band (what everyone was at the
/// least after a new season, until 2026-12-06).
pub const START_SIGMA: f32 = 300.0;
pub const SEASON_SIGMA: f32 = 125.0;
/// How unsure a rating grows again each game, so that it never stops
/// learning: a game is a little news even about someone it knows well.
pub const TAU: f32 = 4.0;
/// The least a rating's unsureness shrinks to in one game, as a share of
/// what it was.
const KAPPA: f32 = 1e-4;
/// SR against equals at a table: about this for first of four, as much off
/// for last (15 until later on 2026-11-30; Hajun: "i think you can boost
/// the amount of SR u gain/lose overall per match", and twice is mine);
/// and how far apart SR and MMR are for a win to count half again (and a
/// loss half), at the most.
pub const K: f32 = 30.0;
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
/// season (five since 2026-12-06, twenty until then, which is a lot to
/// play in a season of three days; mine, with Hajun's seasons).
pub const TOP: usize = 100;
pub const TOP_FROM: u16 = 1750;
pub const TOP_GAMES: u32 = 5;
/// At a new season: how much of how far MMR was from the game's middle it
/// keeps (Hajun, 2026-12-05: "including even softer mmr reset as well": a
/// tenth of the way back, where SR goes 35% of its way; a fifth until
/// then).
pub const RESET: f32 = 0.9;
/// At a new season: how much of how far SR was from where everyone begins
/// ([`START_SR`]) it keeps, in hundredths ([`soft_reset`]).
pub const SR_KEEPS: i32 = 65;
/// A day, in seconds.
pub const DAY: u64 = 86_400;
/// **When season 1 ends, in seconds since 1970**: 2026-12-09 00:00 in
/// Korea (2026-12-08 15:00 UTC), the third midnight there after the day
/// this was written. Season 1 is the one that was running when seasons
/// became three days long, so it ends when this says and not three days
/// after anything: **set it, on the day the server with this is deployed,
/// to the third midnight in Korea after that day**, and build the app with
/// the same number. A midnight in Korea is a number that is 54,000 more
/// than a whole count of days (a test keeps it one).
pub const SEASON_1_ENDS: u64 = 1_796_742_000;
/// How long the seasons after the first were until season 4: three days
/// (Hajun, 2026-12-05: "i think each season should be 3 days for now"),
/// so each ended at a midnight in Korea too ([`Calendar::THREE_DAYS`]).
pub const THREE_DAYS: u64 = 3 * DAY;
/// **The first season of four weeks**: the one that was running when
/// Hajun had seasons four weeks long (2026-12-15: "also increase the
/// season length to 4 weeks"), counted from its beginning, the end of
/// season 3 (2026-12-15 00:00 in Korea), so that it ends 2027-01-12 00:00
/// in Korea ([`SEASON_4_ENDS`]; mine, the season running made four weeks
/// long rather than ended two days later and the next made four weeks).
pub const LONG_FROM: u16 = 4;
/// When season 4 ends: 2027-01-12 00:00 in Korea, 2027-01-11 15:00 UTC,
/// four weeks after season 3's end (a test keeps it so).
pub const SEASON_4_ENDS: u64 = 1_799_679_600;
/// How long every season is from season 4 on: four weeks (Hajun,
/// 2026-12-15), so each ends at a midnight in Korea too.
pub const SEASON_LENGTH: u64 = 28 * DAY;
/// **Whether your rank in a game as it is now is a title to wear**
/// ([`Worn::Rank`], "Gold Bridge Wars", since 2026-12-03): off since
/// 2026-12-06 (Hajun, 2026-12-05: "remove the current title thing where
/// the title is based on the current rank - it should instead only be
/// given out at the end of season, as the rank that u finished that season
/// with for each minigame that u atleast played 1 game"). Off, nobody has
/// one ([`rank_title`]), nobody may wear one, and whoever chose one is
/// seen in Newcomer until they choose again ([`Worn::allowed`]). People
/// are still called by their rank in a rated game ([`game_at`]): that is
/// no title.
pub const RANK_TITLES: bool = false;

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

    /// The tier over this one, and none over the highest: what a game's
    /// card says the SR still wanted for ("150 more to Silver", `games`,
    /// since 2026-12-03).
    pub fn next(self) -> Option<Tier> {
        Tier::ALL.get(self.index() + 1).copied()
    }
}

/// How much more SR someone at `sr` wants for the tier over theirs, and
/// which that is (Hajun, 2026-12-03, of each card of the selector: "where
/// it says SR. right below it i want a smaller greyish text that says ("50
/// more to Diamond") so it shows how much more sr u need for the next
/// rank"); nothing at the highest, where there is no tier over it.
pub fn more_to(sr: u16) -> Option<(u16, Tier)> {
    let next = Tier::of(sr).next()?;
    Some((next.floor().saturating_sub(sr), next))
}

/// The most SR short of the tier over theirs that a card still says so of
/// ([`Under::MoreTo`]): half a band. Hajun's, 2026-12-05.
pub const MORE_WITHIN: u16 = 125;

/// The line under the SR on a game's card ([`under_sr`], [`Standing::under`]):
/// how far there is to go, or how far someone has come, whichever is the
/// nearer and the kinder to read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Under {
    /// "120 more to Silver": so much more SR for that tier.
    MoreTo(u16, Tier),
    /// "110 above Platinum": so much over the line of the tier they are in.
    Above(u16, Tier),
    /// "10 more to Top 1": in the Top 100, so much more SR to be level with
    /// whoever stands at that place, the one over theirs.
    MoreToTop(u16, u16),
    /// "10 above Top 2": first of the Top 100, so much over whoever stands
    /// at that place, the second.
    AboveTop(u16, u16),
}

/// What a game's card says under the SR of someone at `sr` who is not in
/// the Top 100 (Hajun, 2026-12-05: "right now it shows up to 250 more to
/// next rank, but when that number is big its a bit demotivating cuz long
/// way. so instead make is so it shows up to 125 more to next rank, and if
/// its more than that, it will instead show how much you are above previous
/// rank, like "110 above Platinum""): within [`MORE_WITHIN`] of the tier
/// over theirs, how much more that wants, as before; further off, how far
/// they are over the line of the tier they are in. Where his rule leaves a
/// gap (mine): **in Bronze it is always how much more Silver
/// wants**, there being no line under Bronze to be above, so that
/// someone new at 600 reads "150 more to Silver"; and at the highest tier,
/// which has none over it, how far over its line: "140 above Grandmaster".
pub fn under_sr(sr: u16) -> Under {
    let tier = Tier::of(sr);
    match more_to(sr) {
        Some((more, next)) if more <= MORE_WITHIN || tier == Tier::Bronze => Under::MoreTo(more, next),
        _ => Under::Above(sr.saturating_sub(tier.floor()), tier),
    }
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

/// The rated game played on `venue`, **whose people are called there by
/// their rank in it and their name too**, as the computer's players are
/// ([`computer_name`]; since 2026-12-03, Hajun: "make it so that your name,
/// not just the bots name are shown as "Rank + name" in both chat and as ur
/// nametag in the game, ofc not as the main nametag in the lobby cuz its
/// minigame specific"): Bridge Wars' map, Knock Off's ice, House Builder's
/// lobby and its plots. Not the town, nor a home; nor Blend In's, where
/// everyone passes for someone else (mine); nor a game with no rank. The
/// server writes the name so on everything it sends of someone there
/// (`server/src/rank.rs`), and a device on its own plate.
pub fn game_at(venue: Venue) -> Option<Minigame> {
    let game = match venue {
        Venue::Arena(_) => Minigame::BridgeWars,
        Venue::KnockOff => Minigame::KnockOff,
        Venue::Lobby | Venue::Plot(_) => Minigame::HouseBuilder,
        Venue::Town | Venue::Home | Venue::BlendIn | Venue::BridgeRace | Venue::LastStand => return None,
    };
    GAMES.contains(&game).then_some(game)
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
    /// Shown: from the first game since later on 2026-11-30, [`START_SR`]
    /// at first (none until five placements had been played, until then);
    /// whether it is still climbing to where the rating has them, 1, or
    /// has once got there, 0 ([`climb`]: once in its life since
    /// 2026-12-06, once a season until then; the placements played,
    /// before that, which the database's column for it still says); games
    /// played this season; the highest SR of the season.
    pub sr: Option<u16>,
    pub placing: u8,
    pub games: u32,
    pub best: Option<u16>,
    /// Games of protection left after going up a tier ([`GUARD`]).
    pub guard: u8,
    /// When the last game of it was, in seconds since 1970 (what decay
    /// goes by).
    pub played: u64,
    /// Placed in some season before, when there were placements: kept, as
    /// the database keeps it, and gone by no more.
    pub placed_ever: bool,
}

impl Rating {
    /// Someone new, in `season`: at the bottom of Gold to the rating, and
    /// shown near the top of Bronze ([`START_SR`]), to climb from.
    pub fn new(season: u16) -> Self {
        Self {
            season,
            mmr: START,
            sigma: START_SIGMA,
            sr: Some(START_SR),
            placing: 1,
            games: 0,
            best: Some(START_SR),
            guard: 0,
            played: 0,
            placed_ever: false,
        }
    }

    /// The SR shown at `now`: decayed if it has been a while ([`decay`]).
    pub fn shown(&self, now: u64) -> Option<u16> {
        self.sr.map(|sr| decay(sr, self.played, now))
    }

    /// What it counts as for picking the computer's level: its SR (Hajun:
    /// "the difficulty of the avg SR of all the players in that game"), or,
    /// while that is still climbing to where the rating has them, its MMR
    /// (mine, since everyone began at Bronze, later on 2026-11-30): someone
    /// new, shown at Bronze, plays the computer at about their own level,
    /// so that their games say how good they are. Against Bronze's, an
    /// ordinary player's seconds and thirds would count as losses to the
    /// weakest, and their climb end in Silver.
    pub fn standing(&self, now: u64) -> f32 {
        self.shown(now).map_or(self.mmr, |sr| f32::from(sr).max(self.mmr))
    }

    /// Into `season` from an older one, **softly reset** (since 2026-12-06;
    /// Hajun, 2026-12-05: "at new season, sr should be soft reset so lets
    /// say ur grandmaster than maybe ur sr would become diamond, and lets
    /// say ur bronze then u stay bronzeish so its like an overall make the
    /// high sr lower so ppl are closer to the starting amount, including
    /// even softer mmr reset as well"; SR back to 600 for everyone until
    /// then, to climb again):
    ///
    /// - **SR 35% of the way back to 600** ([`soft_reset`]);
    /// - **MMR a tenth of the way to `middle`**, the game's ([`RESET`]),
    ///   and the rating less sure of it by as far as that moved it and no
    ///   further: what it believed was changed by that much on no game's
    ///   word. Never wider for it than a new season made everyone until
    ///   then ([`SEASON_SIGMA`], half a band, or as wide as it was
    ///   already): that much for everyone, every three days, would have
    ///   had the MMR of whoever sits near the middle leaping about for
    ///   ever, where now theirs hardly moves and they are hardly less
    ///   sure;
    /// - the season's own things begin again: its games, its best, and the
    ///   games a tier is kept for ([`GUARD`]).
    ///
    /// **Only a rating played in the season it leaves is pulled** (mine):
    /// one that sat a season out, or
    /// ten, was pulled as the last season it was played in ended, and is
    /// where that left it, however many have passed. So rolled over
    /// several seasons at once it comes to what rolling it through each in
    /// turn does, whoever was not there as they turned. (The other way,
    /// pulled again for every season missed, has a Diamond who was away a
    /// fortnight back in Bronze.) Decay is the rule for whoever is away
    /// ([`decay`]), and goes on by the last game played as it did.
    ///
    /// **Nothing here begins the climb again** ([`climb`]; it did, when SR
    /// went back to 600): [`Rating::placing`] is left as it is, so someone
    /// who has played before has calm first games of a season, their SR
    /// under their MMR and drawn up to it by half as much again a win
    /// ([`PULL`]); and a newcomer whose climb the season's end came in the
    /// middle of goes on with it.
    pub fn roll_into(&mut self, season: u16, middle: f32) {
        if season <= self.season {
            return;
        }
        if self.games > 0 {
            self.sr = self.sr.map(soft_reset);
            let before = self.mmr;
            self.mmr = middle + (self.mmr - middle) * RESET;
            let moved = self.mmr - before;
            self.sigma = (self.sigma * self.sigma + moved * moved).sqrt().min(self.sigma.max(SEASON_SIGMA));
        }
        self.placed_ever = true;
        self.season = season;
        self.games = 0;
        self.best = self.sr;
        self.guard = 0;
    }
}

/// SR `sr` as a new season begins ([`Rating::roll_into`]): **35% of the way
/// back to where everyone begins**, `600 + (sr - 600) * 0.65`, to the
/// nearest whole one, a half going away from 600 ([`SR_KEEPS`]; the share
/// is mine, to Hajun's "ur grandmaster than maybe ur sr would become
/// diamond ... ur bronze then u stay bronzeish"). Grandmaster's
/// line, 2000, becomes 1510, Diamond; 1750 becomes 1348, 1500 1185, 1250
/// 1023, 1000 860, 750 698, and 600 stays 600; under 600 it is pulled up
/// the same way, the least there is, 1, to 211.
pub fn soft_reset(sr: u16) -> u16 {
    let from = i32::from(START_SR);
    let kept = (i32::from(sr) - from) * SR_KEEPS;
    // (Whole numbers: 97.5 is a half exactly, and goes to 98.)
    let kept = (kept.abs() + 50) / 100 * kept.signum();
    (from + kept).clamp(i32::from(SR_LEAST), i32::from(SR_MOST)) as u16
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
/// before and after (both always there since later on 2026-11-30; None
/// while placing until then), the placements played (none now), the
/// change, and whether they went up or down a tier.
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
/// against what was expected of it, MMR now `after` ([`rate`]), at `now`:
/// the SR climbs while it is under where the rating has them, and a little
/// past it, the first time in the rating's life ([`climb`], [`CLIMB_PAST`];
/// the first time each season, until 2026-12-06), and is moved as the game
/// went from then on ([`step`]). Returns what it did.
/// (One from before, still placing, begins from [`START_SR`].) `bonus`
/// is SR on top of that, whatever the place and whichever way the game
/// went: what a game gives for something done in it besides (since
/// 2026-12-05, Knock Off's knock-offs: Hajun, "that should be considered
/// in ur sr gain/sr loss slightly too"), and nothing in most. It moves
/// the SR alone, never the MMR.
#[allow(clippy::too_many_arguments)]
pub fn apply(game: Minigame, rating: &mut Rating, after: Player, place: u8, sides: usize, score: f32, bonus: i16, now: u64) -> Change {
    // Whatever decay there was is so from now on.
    let sr = rating.shown(now).unwrap_or(START_SR);
    rating.mmr = after.mu;
    rating.sigma = after.sigma;
    rating.games = rating.games.saturating_add(1);
    rating.played = now;
    // Climbing, until it has once come to where the rating has them: and
    // then never again, in this season or a later one, SR going as games
    // go about MMR.
    let climbing = rating.placing > 0 && f32::from(sr) < rating.mmr + CLIMB_PAST;
    rating.placing = u8::from(climbing);
    let next = if climbing { climb(sr, place, sides) } else { step(sr, rating.mmr, place, sides, score) };
    // What the game gave besides its place, won or lost.
    let next = (i32::from(next) + i32::from(bonus)).clamp(i32::from(SR_LEAST), i32::from(SR_MOST)) as u16;
    // Up a tier: a few games it cannot take you out of again. Down one
    // while they last: held at its line.
    let was = Tier::of(sr);
    let next = if Tier::of(next) < was && rating.guard > 0 { was.floor() } else { next };
    rating.guard = rating.guard.saturating_sub(1);
    let promoted = Tier::of(next) > was;
    if promoted {
        rating.guard = GUARD;
    }
    rating.sr = Some(next);
    rating.best = Some(rating.best.map_or(next, |best| best.max(next)));
    Change {
        game,
        before: Some(sr),
        after: Some(next),
        placing: rating.placing,
        delta: i16::try_from(i32::from(next) - i32::from(sr)).unwrap_or(0),
        promoted,
        demoted: Tier::of(next) < was,
    }
}

/// SR `sr` after a game, climbing to where the rating has someone
/// ([`apply`]): up by [`CLIMB_FIRST`] for first of `sides`, [`CLIMB_LAST`]
/// for last, and in a straight line between, `place` from 0 (sides tied
/// sharing a place). Never down: what the game says of how good they are
/// is the MMR's to say, which is where the climb ends.
pub fn climb(sr: u16, place: u8, sides: usize) -> u16 {
    let last = sides.saturating_sub(1).max(1) as f32;
    let up = CLIMB_LAST + (CLIMB_FIRST - CLIMB_LAST) * (1.0 - f32::from(place).min(last) / last);
    (f32::from(sr) + up).round().clamp(f32::from(SR_LEAST), f32::from(SR_MOST)) as u16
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
/// since 1970. **Three days each** (since 2026-12-06, Hajun's "for now";
/// two months until then, each ending as the 1st of February, April and so
/// on began in Korea): the first from the day ranks came until
/// [`SEASON_1_ENDS`], every one after it [`SEASON_LENGTH`] long, each
/// ending at a midnight in Korea.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Season {
    pub number: u16,
    pub begins: u64,
    pub ends: u64,
}

/// When seasons end: the season `first` at `first_ends`, and each after it
/// `length` later; those before `first` by the calendar `before`, if there
/// is one. The game's own is [`Calendar::REAL`], which is what
/// [`season_at`] and [`season_ends`] go by on both sides; the server keeps
/// the one it closes seasons by, which is that one but in a run made to
/// try a season's end out (its `RT_SEASON_SECS`), and says the season it
/// is in to every device ([`Standings::season`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Calendar {
    pub first: u16,
    pub first_ends: u64,
    pub length: u64,
    pub before: Option<&'static Calendar>,
}

impl Calendar {
    /// Seasons 1 to 3: season 1 until [`SEASON_1_ENDS`], and three days to
    /// each after it.
    pub const THREE_DAYS: Calendar = Calendar {
        first: 1,
        first_ends: SEASON_1_ENDS,
        length: THREE_DAYS,
        before: None,
    };

    /// The game's own: seasons 1 to 3 as they were ([`Calendar::THREE_DAYS`]),
    /// and from season 4 ([`LONG_FROM`]) four weeks to each.
    pub const REAL: Calendar = Calendar {
        first: LONG_FROM,
        first_ends: SEASON_4_ENDS,
        length: SEASON_LENGTH,
        before: Some(&Calendar::THREE_DAYS),
    };

    /// When season `number` ends (the first's end, for one before it with
    /// no calendar before).
    pub fn ends(&self, number: u16) -> u64 {
        match self.before {
            Some(before) if number < self.first => before.ends(number),
            _ => self.first_ends.saturating_add(u64::from(number.saturating_sub(self.first)).saturating_mul(self.length)),
        }
    }

    /// The season `now` (seconds since 1970) is in: the first until its
    /// end, which is where the second begins, to the second; before the
    /// first begins, the calendar before's, if there is one.
    pub fn at(&self, now: u64) -> Season {
        if let Some(before) = self.before
            && now < self.first_ends.saturating_sub(self.length)
        {
            return before.at(now);
        }
        let passed = if now < self.first_ends { 0 } else { 1 + (now - self.first_ends) / self.length.max(1) };
        let number = u16::try_from(u64::from(self.first).saturating_add(passed)).unwrap_or(u16::MAX);
        let begins = if number > self.first {
            self.ends(number - 1)
        } else if self.first <= 1 {
            0
        } else {
            self.first_ends.saturating_sub(self.length)
        };
        Season {
            number,
            begins,
            ends: self.ends(number),
        }
    }
}

/// When season `number` ends: season 1 at [`SEASON_1_ENDS`], each after it
/// three days later until season 4, and from it four weeks
/// ([`Calendar::REAL`]).
pub fn season_ends(number: u16) -> u64 {
    Calendar::REAL.ends(number)
}

/// The season `now` (seconds since 1970) is in.
pub fn season_at(now: u64) -> Season {
    Calendar::REAL.at(now)
}

/// What a season's end gives for a game played in: gems by the best tier
/// reached in it (and more for the Top 100 at the end). As it was with a
/// season two months long; one is three days since 2026-12-06, and what
/// this gives is Hajun's to weigh again.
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

/// A title a season's end gives, for a game played in that season, to wear
/// under your name: **the only titles there are but Newcomer** (since
/// 2026-12-06; Hajun, 2026-12-05: "at end of season, the top 100
/// leaderboard ppl get "S1 Top 2 Bridge Wars" and other ppl get sth like
/// "S1 Grandmaster Bridge Wars" sth like that ... only be given out at the
/// end of season, as the rank that u finished that season with for each
/// minigame that u atleast played 1 game"). Its words are the device's
/// own. Kept for good.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Title {
    pub season: u16,
    pub game: Minigame,
    /// The tier of the SR the season was ended on (of the best SR reached
    /// in it, until 2026-12-06, no season having ended by then).
    pub tier: Tier,
    /// In the Top 100 at the end: the place in it, 1 to 100 (its bracket,
    /// 1, 10, 25, 50 or 100, until then: [`top_bracket`]).
    pub top: Option<u16>,
}

/// The title someone wears under their name (since 2026-12-03; Hajun: "in
/// the main lobby, make it so your in-map nametag, right below it has the
/// same box color as the title box in your profile page, with the selected
/// title that is visible to other players. and also make it so u
/// automatically have player titles of the minigame's ranks after you
/// atleast play 1 game of that like "Bronze Bridge Wars" or "Grandmaster
/// Bridge Wars""): Newcomer, everyone's; a season's ([`Title`]); or, **turned
/// off since 2026-12-06** ([`RANK_TITLES`]), their rank in a game as it is
/// now, theirs once they have played a game of it this season
/// ([`rank_title`]), which moves as their rank does. Its words and its
/// colour are each device's own.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Worn {
    #[default]
    Newcomer,
    Season(Title),
    /// (The tier is the server's to say: what a device sends as it is not
    /// read, [`Ask::Wear`].)
    Rank { game: Minigame, tier: Tier },
}

impl Worn {
    /// This, as it may be worn and seen now: itself, but a rank in a game
    /// while those are no titles ([`RANK_TITLES`]), which is Newcomer.
    /// Whatever was chosen, kept or sent before they were turned off goes
    /// through this on both sides, so that it breaks nothing and shows as
    /// Newcomer until its wearer chooses again.
    pub fn allowed(self) -> Worn {
        match self {
            Worn::Rank { .. } if !RANK_TITLES => Worn::Newcomer,
            other => other,
        }
    }
}

/// The title of their rank in `game` that someone shown at `sr` there has,
/// with `games` of it played this season: none before the first (Hajun:
/// "after you atleast play 1 game of that"), nor in a game with no rank;
/// **and none at all while those are no titles** ([`RANK_TITLES`]).
pub fn rank_title(game: Minigame, sr: Option<u16>, games: u32) -> Option<Worn> {
    rank_title_if(RANK_TITLES, game, sr, games)
}

/// [`rank_title`], were the switch as `on` says: what the rule is when it
/// is on, kept working behind it and tested.
pub fn rank_title_if(on: bool, game: Minigame, sr: Option<u16>, games: u32) -> Option<Worn> {
    (on && games >= 1 && GAMES.contains(&game)).then(|| Worn::Rank {
        game,
        tier: Tier::of(sr.unwrap_or(START_SR)),
    })
}

/// Who wears what, of the people in your channel of the town
/// ([`Tell::Wears`]): by their [`Member::id`](crate::Member::id).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wearing {
    pub who: u64,
    pub title: Worn,
}

/// The bracket of the Top 100 place `place` (1 to 100): what a season's
/// title said of a place until 2026-12-06, when it came to say the place
/// itself ([`Title::top`]). Nothing reads it now.
pub fn top_bracket(place: u16) -> u16 {
    [1, 10, 25, 50, 100].into_iter().find(|&bracket| place <= bracket).unwrap_or(100)
}

// ------------------------------------------------------------- the boards

/// Whether someone with `sr` and `games` this season may stand in the Top
/// 100: their place in it is **their place on the board** ([`Board`],
/// everyone who has played a game of the season counted), if it is one of
/// its first hundred (since 2026-12-06: counted among the worthy alone
/// until then, a place higher than the board's under anyone over Master
/// with too few games).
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
    /// In the Top 100: worthy of it ([`top_worthy`]) and one of the
    /// board's first hundred.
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
    /// Shown: from the first game, since later on 2026-11-30 ([`START_SR`]
    /// before it); once placed this season, until then.
    pub sr: Option<u16>,
    /// Placements played this season: none since then.
    pub placing: u8,
    /// Games this season.
    pub games: u32,
    /// Their place in the Top 100, if they are in it: their place on the
    /// board ([`top_worthy`]).
    pub top: Option<u16>,
    /// Their group's average, if they are in one ("Group: 1020 SR").
    pub group: Option<u16>,
    /// In the Top 100 (since 2026-12-06, for the line under the SR on the
    /// game's card, [`Standing::under`]): the SR of whoever stands one
    /// place over them on the board, none for the first; and of whoever
    /// stands one place under them, none for the last of it; in the Top
    /// 100 or not. Neither for anyone not in it.
    pub above: Option<u16>,
    pub below: Option<u16>,
}

impl Standing {
    /// What the game's card says under this SR ([`Under`]). **In the Top
    /// 100** (Hajun, 2026-12-05: "when u are in top 100, instead of saying
    /// Top 100, put ur actual rank like "Top 2", and also the text below ur
    /// sr should say "10 more to Top 1" or if ur top 1, then it should say
    /// "10 above Top 2""): how much more SR puts them level with whoever is
    /// one place over them, and for the first, how far ahead of the second
    /// they are. Level, not one past (mine): it is the two SRs' difference
    /// as the board shows them, so that the first reads "10 above Top 2"
    /// where the second reads "10 more to Top 1"; but where the two are
    /// level already, the one over being ahead only by how the board breaks
    /// a tie, 1, which is what passes them. Alone in the Top 100, and for
    /// everyone not in it, the tier's line ([`under_sr`]).
    pub fn under(&self) -> Under {
        let sr = self.sr.unwrap_or(START_SR);
        match (self.top, self.above, self.below) {
            (Some(1), _, Some(second)) => Under::AboveTop(sr.saturating_sub(second), 2),
            (Some(place), Some(over), _) if place > 1 => Under::MoreToTop(over.saturating_sub(sr).max(1), place - 1),
            _ => under_sr(sr),
        }
    }
}

/// Where someone stands in every game, this season, and the titles they
/// have; and the season it is, as the server has it ([`Calendar`]).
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
    /// Tell me too where my side came in each game rated
    /// ([`Tell::Placed`]). Said once, on coming online, after [`Watch`](Self::Watch).
    /// At the end (since 2026-12-03), with no protocol number of its own:
    /// an app from before never says it, and is never told.
    Places,
    /// The title I wear ([`Worn`]), said on coming online and whenever I
    /// choose another: for everyone in my channel of the town to see under
    /// my name, if it is one I have (a season's of mine; and, while those
    /// are titles, [`RANK_TITLES`], my rank in a game, with a game of it
    /// played this season, at the tier the server has me at, whatever is
    /// sent). **And tell me what everyone in my
    /// channel wears** ([`Tell::Wears`]), now and as it changes. At the
    /// end (later on 2026-12-03), as [`Places`](Self::Places) is: an app
    /// from before never says it, wears Newcomer for all anyone is told,
    /// and is never told.
    Wear(Worn),
}

/// What the server tells a device that asked of ranks ([`crate::Tell::Rank`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Tell {
    Mine(Standings),
    Changed(Change),
    Board(Board),
    /// Where your side came in a game now rated, just before what it did
    /// to your rank ([`Tell::Changed`]): the game's own word for it (since
    /// 2026-12-03; Hajun, of Bridge Wars: "at the end of the game, it
    /// should also popup like which place you did ... like "Your team
    /// placed 3rd!""), which a device that left the game before its end
    /// has no other way to know. Only to a device that said
    /// [`Ask::Places`]. At the end.
    Placed(Placed),
    /// What everyone in your channel of the town wears under their name,
    /// but Newcomer, which is whoever is not named here (later on
    /// 2026-12-03): the whole channel each time, as anything of it
    /// changes. Only to a device that said [`Ask::Wear`]. At the end.
    Wears(Vec<Wearing>),
}

/// Where a side came in a game now rated ([`Tell::Placed`]): from 0, sides
/// that tied sharing a place, as the game placed them for its prizes and
/// its ratings.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placed {
    pub game: Minigame,
    pub place: u8,
    /// Whoever is told had left the game for good before its end: the game
    /// meant is one they are no longer in, whatever they are in now, and
    /// otherwise the one on their screen.
    pub left: bool,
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
    fn a_card_says_how_much_more_sr_the_tier_over_yours_wants() {
        // Hajun's own: 50 short of Diamond.
        assert_eq!(more_to(1450), Some((50, Tier::Diamond)));
        // Where everyone begins, and either end of a band.
        assert_eq!(more_to(START_SR), Some((150, Tier::Silver)));
        assert_eq!(more_to(749), Some((1, Tier::Silver)));
        assert_eq!(more_to(750), Some((250, Tier::Gold)));
        assert_eq!(more_to(1999), Some((1, Tier::Grandmaster)));
        // Nothing over the highest.
        assert_eq!((more_to(2000), more_to(SR_MOST)), (None, None));
        // Every tier's next is the one whose band begins where its own ends.
        for pair in Tier::ALL.windows(2) {
            assert_eq!(pair[0].next(), Some(pair[1]));
            assert_eq!(more_to(pair[1].floor() - 1), Some((1, pair[1])));
        }
        assert_eq!(Tier::Grandmaster.next(), None);
    }

    #[test]
    fn under_the_sr_a_card_says_how_much_more_within_half_a_band_and_how_far_above_beyond() {
        use Under::{Above, MoreTo};
        // Hajun's own: "110 above Platinum".
        assert_eq!(under_sr(1360), Above(110, Tier::Platinum));
        // Either side of the line, in every band over Bronze: 126 to go is
        // how far above, 125 and 124 are how much more.
        for pair in Tier::ALL[1..].windows(2) {
            let (tier, next) = (pair[0], pair[1]);
            let line = next.floor();
            assert_eq!(under_sr(line - 126), Above(124, tier), "{tier:?}");
            assert_eq!(under_sr(line - 125), MoreTo(125, next), "{tier:?}");
            assert_eq!(under_sr(line - 124), MoreTo(124, next), "{tier:?}");
            assert_eq!(under_sr(line - 1), MoreTo(1, next), "{tier:?}");
            // Just into a tier: nothing above its line yet.
            assert_eq!(under_sr(tier.floor()), Above(0, tier), "{tier:?}");
            assert_eq!(under_sr(tier.floor() + 1), Above(1, tier), "{tier:?}");
        }
        // Bronze has no line under it to be above: always what Silver
        // wants, from where everyone begins and from the very bottom.
        assert_eq!(under_sr(START_SR), MoreTo(150, Tier::Silver));
        assert_eq!(under_sr(624), MoreTo(126, Tier::Silver));
        assert_eq!(under_sr(625), MoreTo(125, Tier::Silver));
        assert_eq!(under_sr(749), MoreTo(1, Tier::Silver));
        assert_eq!(under_sr(SR_LEAST), MoreTo(749, Tier::Silver));
        // The highest has none over it: how far over its own line.
        assert_eq!(under_sr(2000), Above(0, Tier::Grandmaster));
        assert_eq!(under_sr(2140), Above(140, Tier::Grandmaster));
        assert_eq!(under_sr(SR_MOST), Above(3000, Tier::Grandmaster));
        // Never a number that reads as a long way: at the most 125 to go,
        // 124 above, but in Bronze and at the highest.
        for sr in 750..2000 {
            match under_sr(sr) {
                MoreTo(more, _) => assert!((1..=MORE_WITHIN).contains(&more), "{sr}"),
                Above(over, _) => assert!(over < MORE_WITHIN, "{sr}"),
                other => panic!("{sr}: {other:?}"),
            }
        }
    }

    #[test]
    fn in_the_top_100_a_card_says_how_much_more_to_the_place_over_yours_and_the_first_how_far_ahead() {
        let standing = |sr: u16, top: Option<u16>, above: Option<u16>, below: Option<u16>| Standing {
            game: Minigame::BridgeWars,
            sr: Some(sr),
            placing: 0,
            games: 30,
            top,
            group: None,
            above,
            below,
        };
        // Hajun's own: "10 more to Top 1", and for the first "10 above Top
        // 2": the same ten, read from either side.
        assert_eq!(standing(2100, Some(2), Some(2110), Some(2050)).under(), Under::MoreToTop(10, 1));
        assert_eq!(standing(2110, Some(1), None, Some(2100)).under(), Under::AboveTop(10, 2));
        // Further down: the place over yours.
        assert_eq!(standing(1800, Some(57), Some(1823), Some(1790)).under(), Under::MoreToTop(23, 56));
        assert_eq!(standing(1760, Some(100), Some(1761), None).under(), Under::MoreToTop(1, 99));
        // Level with the one over you, who is ahead by how the board breaks
        // a tie: one more passes them. Level with the second, as the first:
        // nothing above them.
        assert_eq!(standing(1900, Some(3), Some(1900), Some(1900)).under(), Under::MoreToTop(1, 2));
        assert_eq!(standing(1900, Some(1), None, Some(1900)).under(), Under::AboveTop(0, 2));
        // Alone in the Top 100, nobody second: the tier's line.
        assert_eq!(standing(1800, Some(1), None, None).under(), Under::Above(50, Tier::Master));
        assert_eq!(standing(2140, Some(1), None, None).under(), Under::Above(140, Tier::Grandmaster));
        // Not in it: the tier's line, whatever else is said.
        assert_eq!(standing(1360, None, None, None).under(), Under::Above(110, Tier::Platinum));
        assert_eq!(standing(1900, None, Some(1950), Some(1850)).under(), Under::MoreTo(100, Tier::Grandmaster));
        // A server from before says nothing of the neighbours: the tier's.
        assert_eq!(standing(1900, Some(4), None, None).under(), Under::MoreTo(100, Tier::Grandmaster));
        // Before any game, nothing shown yet: where everyone begins.
        let new = Standing { sr: None, ..standing(0, None, None, None) };
        assert_eq!(new.under(), Under::MoreTo(150, Tier::Silver));
    }

    #[test]
    fn people_are_called_by_their_rank_only_where_a_rated_game_is_played() {
        // Hajun: "ofc not as the main nametag in the lobby cuz its minigame
        // specific".
        assert_eq!(game_at(Venue::Town), None);
        assert_eq!(game_at(Venue::Home), None);
        assert_eq!(game_at(Venue::Arena(crate::ArenaMap::Town)), Some(Minigame::BridgeWars));
        assert_eq!(game_at(Venue::KnockOff), Some(Minigame::KnockOff));
        assert_eq!(game_at(Venue::Lobby), Some(Minigame::HouseBuilder));
        assert_eq!(game_at(Venue::Plot(3)), Some(Minigame::HouseBuilder));
        // Blend In's people pass for others, and these two have no rank.
        assert_eq!(game_at(Venue::BlendIn), None);
        assert_eq!((game_at(Venue::BridgeRace), game_at(Venue::LastStand)), (None, None));
        // Every one of them a game with a rank, on the venue it is played on
        // (House Builder's lobby; its plots are the game's too).
        for game in GAMES {
            let there = game_at(game.venue());
            assert_eq!(there, (game != Minigame::BlendIn).then_some(game), "{game:?}");
        }
    }

    #[test]
    fn your_rank_as_it_is_now_is_no_title_since_titles_are_a_season_s_end_s_alone() {
        // Hajun, 2026-12-05: "remove the current title thing where the title
        // is based on the current rank - it should instead only be given out
        // at the end of season".
        assert!(!RANK_TITLES);
        assert_eq!(rank_title(Minigame::BridgeWars, Some(2140), 37), None);
        assert_eq!(rank_title(Minigame::KnockOff, Some(630), 1), None);
        // Whatever was chosen, kept or sent while they were titles is
        // Newcomer now, and breaks nothing; a season's title and Newcomer
        // are as they were.
        let gold = Worn::Rank {
            game: Minigame::BridgeWars,
            tier: Tier::Gold,
        };
        assert_eq!(gold.allowed(), Worn::Newcomer);
        let season = Worn::Season(Title {
            season: 1,
            game: Minigame::BridgeWars,
            tier: Tier::Gold,
            top: Some(2),
        });
        assert_eq!((season.allowed(), Worn::Newcomer.allowed()), (season, Worn::Newcomer));
        // Everyone wears Newcomer until they choose another.
        assert_eq!(Worn::default(), Worn::Newcomer);
        // The rule behind the switch, as it was (Hajun, 2026-12-03: "after
        // you atleast play 1 game of that like "Bronze Bridge Wars" or
        // "Grandmaster Bridge Wars""): kept working, for the day it is
        // turned on again.
        assert_eq!(rank_title_if(true, Minigame::BridgeWars, Some(630), 0), None);
        let bronze = Worn::Rank {
            game: Minigame::BridgeWars,
            tier: Tier::Bronze,
        };
        assert_eq!(rank_title_if(true, Minigame::BridgeWars, Some(630), 1), Some(bronze));
        let grandmaster = Worn::Rank {
            game: Minigame::BridgeWars,
            tier: Tier::Grandmaster,
        };
        assert_eq!(rank_title_if(true, Minigame::BridgeWars, Some(2140), 37), Some(grandmaster));
        let fresh = Worn::Rank {
            game: Minigame::KnockOff,
            tier: Tier::Bronze,
        };
        assert_eq!(rank_title_if(true, Minigame::KnockOff, None, 1), Some(fresh));
        assert_eq!(rank_title_if(true, Minigame::LastStand, Some(900), 5), None);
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
    fn first_of_four_equals_is_about_thirty_and_last_as_much_off() {
        let rated = rate(&equals(4, 1200.0), 125.0);
        let deltas: Vec<i32> = (0..4).map(|place| i32::from(step(1200, 1200.0, place as u8, 4, rated.score[place])) - 1200).collect();
        // (Fifteen, five, until later on 2026-11-30.)
        assert_eq!(deltas, [30, 10, -10, -30]);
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

    /// A newcomer's first games of Knock Off against the computer at their
    /// level (as the server seats it, `pick_tier` about their SR), coming
    /// `places` (of four), one game after another: their SR after each, and
    /// their MMR at the end.
    fn climbed(places: &[u8]) -> (Vec<u16>, f32) {
        let mut rating = Rating::new(1);
        let mut shown = Vec::new();
        for (game, &place) in places.iter().enumerate() {
            // (The computer's level thrown as the server throws it, here
            // low and high by turns: about their standing, either way.)
            let tier = pick_tier(rating.standing(0), if game % 2 == 0 { 0.3 } else { 0.7 });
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
            let change = apply(Minigame::KnockOff, &mut rating, rated.players[0][0], place, 4, rated.score[0], 0, 1_000 + game as u64);
            assert_eq!((change.before.is_some(), change.after), (true, rating.sr));
            if std::env::var_os("RT_SAY_MMR").is_some() {
                println!("  game {game}: {tier:?} computer, came {place}: SR {:?} MMR {:.0}", rating.sr, rating.mmr);
            }
            shown.push(rating.sr.expect("shown"));
        }
        (shown, rating.mmr)
    }

    #[test]
    fn everyone_begins_at_bronze_and_climbs_a_first_is_silver_three_are_gold_and_average_play_is_gold_by_the_fifth() {
        // Shown from the start, near the top of Bronze: no placements.
        let new = Rating::new(1);
        assert_eq!((new.sr, new.shown(0), new.placing), (Some(START_SR), Some(START_SR), 1));
        assert_eq!(Tier::of(START_SR), Tier::Bronze);
        // Hajun's: a first is Silver; a second first, Silver still; a third
        // game not won, Silver still; a win after it, Gold.
        let (wins, _) = climbed(&[0, 0, 2, 0]);
        assert_eq!(wins.iter().map(|sr| Tier::of(*sr)).collect::<Vec<_>>(), [Tier::Silver, Tier::Silver, Tier::Silver, Tier::Gold], "{wins:?}");
        // Three firsts: Gold on the third game.
        let (wins, _) = climbed(&[0, 0, 0]);
        assert_eq!(Tier::of(wins[1]), Tier::Silver, "{wins:?}");
        assert_eq!(Tier::of(wins[2]), Tier::Gold, "{wins:?}");
        // Average play, seconds and thirds: Gold on the fifth game, not
        // before.
        for places in [[1, 2, 1, 2, 1], [2, 1, 2, 1, 2]] {
            let (average, _) = climbed(&places);
            assert_eq!(Tier::of(average[3]), Tier::Silver, "{places:?}: {average:?}");
            assert_eq!(Tier::of(average[4]), Tier::Gold, "{places:?}: {average:?}");
        }
        // Never down while climbing, and the worst still climb a little,
        // to where the rating has them, and no further: steadily last, the
        // climb is over under Gold.
        let (lasts, mmr) = climbed(&[3; 12]);
        assert!(lasts.windows(2).all(|two| f32::from(two[1]) + 1.5 * K >= f32::from(two[0])), "{lasts:?}");
        assert!(lasts[0] > START_SR && *lasts.last().unwrap() < 1000, "{lasts:?} at MMR {mmr}");
        // A climb is by place alone: first to last of four.
        assert_eq!((climb(600, 0, 4), climb(600, 3, 4)), (760, 630));
        assert_eq!(climb(600, 1, 2), 630);
        // A climb is over once SR is a little past where the rating has
        // them, and is once a season: from then on SR goes as games go, a
        // first no more than any other, even after a fall under MMR.
        let mut rating = Rating { sr: Some(1150), mmr: 1100.0, ..Rating::new(1) };
        let even = Player { mu: 1100.0, sigma: 80.0, fixed: false };
        let change = apply(Minigame::BridgeWars, &mut rating, even, 3, 4, -0.5, 0, 5);
        assert!(change.delta < 0 && rating.placing == 0, "{change:?}");
        rating.sr = Some(1050);
        let change = apply(Minigame::BridgeWars, &mut rating, even, 0, 4, 0.5, 0, 6);
        assert!(change.delta > 0 && f32::from(change.delta) < 1.5 * K && rating.placing == 0, "{change:?}");
    }

    #[test]
    fn a_new_season_pulls_sr_35_percent_of_the_way_back_to_600() {
        // Hajun, 2026-12-05: "lets say ur grandmaster than maybe ur sr would
        // become diamond, and lets say ur bronze then u stay bronzeish so
        // its like an overall make the high sr lower so ppl are closer to
        // the starting amount". Every tier's line, before and after.
        let table: Vec<(u16, u16, Tier)> = Tier::ALL.iter().map(|tier| (tier.floor(), soft_reset(tier.floor()), Tier::of(soft_reset(tier.floor())))).collect();
        assert_eq!(table, [
            (1, 211, Tier::Bronze),
            (750, 698, Tier::Bronze),
            (1000, 860, Tier::Silver),
            (1250, 1023, Tier::Gold),
            (1500, 1185, Tier::Gold),
            (1750, 1348, Tier::Platinum),
            (2000, 1510, Tier::Diamond),
        ]);
        // Where everyone begins stays; the most there is; one either side
        // of the beginning; a half goes away from 600 on both sides.
        assert_eq!(soft_reset(START_SR), START_SR);
        assert_eq!(soft_reset(SR_MOST), 3460);
        assert_eq!((soft_reset(601), soft_reset(599)), (601, 599));
        assert_eq!((soft_reset(610), soft_reset(590)), (607, 593));
        // Always toward 600 and never past it, never further from it, and
        // whoever was higher is not lower after.
        let mut last = 0;
        for sr in SR_LEAST..=SR_MOST {
            let after = soft_reset(sr);
            assert!(after >= last, "{sr}");
            last = after;
            match sr.cmp(&START_SR) {
                std::cmp::Ordering::Greater => assert!(after <= sr && after >= START_SR, "{sr} -> {after}"),
                std::cmp::Ordering::Less => assert!(after >= sr && after <= START_SR, "{sr} -> {after}"),
                std::cmp::Ordering::Equal => assert_eq!(after, sr),
            }
        }
    }

    #[test]
    fn a_new_season_resets_softly_whoever_played_the_last_and_begins_no_climb_again() {
        // Someone long past their climb, a Diamond with forty games of the
        // season played: SR to where the table has it, MMR a tenth of the
        // way to the game's middle, a little less sure, and the season's
        // own things begun again. The climb is not.
        let played = Rating { sr: Some(1640), best: Some(1700), mmr: 1650.0, sigma: 60.0, games: 40, placing: 0, guard: 2, played: 77, ..Rating::new(1) };
        let mut rating = played;
        rating.roll_into(2, 1100.0);
        assert_eq!((rating.season, rating.sr, rating.best, rating.games, rating.guard), (2, Some(1276), Some(1276), 0, 0));
        assert_eq!((rating.placing, rating.played, rating.placed_ever), (0, 77, true));
        assert!((rating.mmr - 1595.0).abs() < 0.01, "{}", rating.mmr);
        // (Moved 55: sure by 60 before, by the root of 60 and 55 squared after.)
        assert!((rating.sigma - (60.0f32 * 60.0 + 55.0 * 55.0).sqrt()).abs() < 0.01 && rating.sigma < SEASON_SIGMA, "{}", rating.sigma);
        // At the game's middle nothing of the MMR moves, and the rating is
        // as sure as it was: no wider than it must be.
        let mut even = Rating { mmr: 1100.0, ..played };
        even.roll_into(2, 1100.0);
        assert_eq!((even.mmr, even.sigma), (1100.0, 60.0));
        // Far from the middle it is no less sure than a new season made
        // everyone before, half a band; and whoever was less sure than
        // that already is left as they were. Nobody is made surer.
        let mut high = Rating { sigma: 70.0, mmr: 2350.0, ..played };
        high.roll_into(2, 1100.0);
        assert_eq!((high.mmr, high.sigma), (2225.0, SEASON_SIGMA));
        let mut unsure = Rating { sigma: 295.0, mmr: 2600.0, ..played };
        unsure.roll_into(2, 1100.0);
        assert_eq!(unsure.sigma, 295.0);
        // The first games of the new season are calm: under their MMR, a
        // first of four equals is half again what it is level and no
        // climb's 160; a last costs half.
        let even_table = Player { mu: rating.mmr, sigma: rating.sigma, fixed: false };
        let mut first = rating;
        let change = apply(Minigame::BridgeWars, &mut first, even_table, 0, 4, 0.5, 0, 100);
        assert_eq!((change.delta, first.placing), ((1.5 * K) as i16, 0), "{change:?}");
        let mut last = rating;
        let change = apply(Minigame::BridgeWars, &mut last, even_table, 3, 4, -0.5, 0, 100);
        assert_eq!(change.delta, -(0.5 * K) as i16, "{change:?}");

        // A season sat out pulls nothing: the rating was pulled as the last
        // season it was played in ended, and is where that left it.
        let mut sat = rating;
        sat.roll_into(3, 1100.0);
        assert_eq!(sat, Rating { season: 3, ..rating });
        // Three seasons missed in a row: one pull, the same as each in turn.
        let mut at_once = played;
        at_once.roll_into(5, 1100.0);
        let mut in_turn = played;
        for season in 2..=5 {
            in_turn.roll_into(season, 1100.0);
        }
        assert_eq!(at_once, in_turn);
        assert_eq!(at_once, Rating { season: 5, ..rating });
        // Played again in the season they came back in, it is pulled again
        // as that one ends.
        let mut back = at_once;
        apply(Minigame::BridgeWars, &mut back, even_table, 1, 4, 0.2, 0, 200);
        let sr = back.sr.unwrap();
        back.roll_into(6, 1100.0);
        assert_eq!(back.sr, Some(soft_reset(sr)));
        // Never back into a season, nor twice into one.
        let mut again = rating;
        again.roll_into(2, 1100.0);
        again.roll_into(1, 1100.0);
        assert_eq!(again, rating);

        // A newcomer the season's end comes in the middle of the climb of:
        // two games in, still under where the rating has them. Pulled a
        // little, and the climb goes on in the new season.
        let (shown, _) = climbed(&[0, 1]);
        let mut newcomer = Rating { sr: Some(shown[1]), best: Some(shown[1]), mmr: 1150.0, games: 2, placing: 1, ..Rating::new(1) };
        newcomer.roll_into(2, START);
        assert_eq!((newcomer.sr, newcomer.placing, newcomer.games), (Some(soft_reset(shown[1])), 1, 0));
        let before = newcomer.sr.unwrap();
        let level = Player { mu: newcomer.mmr, sigma: newcomer.sigma, fixed: false };
        let change = apply(Minigame::KnockOff, &mut newcomer, level, 0, 4, 0.5, 0, 300);
        assert_eq!(change.after, Some(climb(before, 0, 4)));
        // Someone who never played a game of it has nothing to pull: as new
        // in whatever season.
        let mut new = Rating::new(1);
        new.roll_into(4, 1300.0);
        assert_eq!(new, Rating { season: 4, placed_ever: true, ..Rating::new(1) });
    }

    /// How a newcomer climbs, by what they come, for looking at:
    /// `cargo test -p roundtown_net climbs_as_they_go -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn climbs_as_they_go() {
        for places in [vec![0; 8], vec![0, 0, 2, 0, 1], vec![0, 1, 0, 1, 0], vec![1; 8], vec![1, 2, 1, 2, 1, 2, 1, 2], vec![2; 8], vec![3; 12], vec![0, 3, 0, 3, 0]] {
            println!("{places:?}: {:?}", climbed(&places));
        }
    }

    /// What seasons of three days with a soft reset at each do to people of
    /// known skill, by how many games of a season they play, for looking
    /// at: each plays a first season of sixty games and then eight more,
    /// against the computer at levels about their own, and where each
    /// ended every season is printed, with its tier.
    /// `cargo test -p roundtown_net seasons_as_they_go -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn seasons_as_they_go() {
        for a_season in [3usize, 10, 20, 40] {
            println!("{a_season} games a season:");
            for skill in [800.0f32, 1100.0, 1400.0, 1700.0, 2000.0, 2300.0] {
                let mut dice = crate::bots::Dice::new(31);
                let mut rating = Rating::new(1);
                let mut now = 1;
                let mut ended = Vec::new();
                for season in 1..=9u16 {
                    let games = if season == 1 { 60 } else { a_season };
                    for _ in 0..games {
                        let tier = pick_tier(rating.standing(0), dice.roll());
                        let mut sides = vec![Side { players: vec![Player::person(&rating)], place: 0 }];
                        let mut perf = vec![skill + 177.0 * dice.bell()];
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
                        now += 1;
                        apply(Minigame::KnockOff, &mut rating, rated.players[0][0], place, 4, rated.score[0], 0, now);
                    }
                    let sr = rating.sr.unwrap_or(START_SR);
                    ended.push(format!("{sr} {}", tier_word(Tier::of(sr))));
                    rating.roll_into(season + 1, START);
                }
                println!("  skill {skill}: {} (MMR {:.0}, sigma {:.0} at the end)", ended.join(", "), rating.mmr, rating.sigma);
            }
        }
    }

    /// What a game gives besides its place is SR on top of what the place
    /// did, won or lost, and nothing else of the rating is moved by it.
    #[test]
    fn a_bonus_is_sr_on_top_of_the_place() {
        let even = Player { mu: 1100.0, sigma: 80.0, fixed: false };
        let fresh = || Rating { sr: Some(1100), mmr: 1100.0, placing: 0, ..Rating::new(1) };
        for (place, score) in [(0, 0.5), (3, -0.5)] {
            let (mut plain, mut more) = (fresh(), fresh());
            let without = apply(Minigame::KnockOff, &mut plain, even, place, 4, score, 0, 5);
            let with = apply(Minigame::KnockOff, &mut more, even, place, 4, score, 9, 5);
            assert_eq!(with.delta, without.delta + 9, "{with:?} for {without:?}");
            assert_eq!(more.sr, plain.sr.map(|sr| sr + 9));
            assert_eq!((more.mmr, more.sigma, more.games), (plain.mmr, plain.sigma, plain.games));
        }
        // Never past either end of the scale.
        let mut top = Rating { sr: Some(SR_MOST), mmr: f32::from(SR_MOST), placing: 0, ..Rating::new(1) };
        apply(Minigame::KnockOff, &mut top, even, 0, 4, 0.5, 9, 5);
        assert_eq!(top.sr, Some(SR_MOST));
    }

    #[test]
    fn up_a_tier_three_games_cannot_take_you_out_of_it() {
        let mut rating = Rating { sr: Some(1245), placing: 0, ..Rating::new(1) };
        let change = apply(Minigame::BridgeWars, &mut rating, Player { mu: 1245.0, sigma: 50.0, fixed: false }, 0, 4, 0.5, 0, 10);
        assert!(change.promoted && rating.sr.unwrap() >= 1250 && rating.guard == GUARD);
        for _ in 0..GUARD {
            apply(Minigame::BridgeWars, &mut rating, Player { mu: 1245.0, sigma: 50.0, fixed: false }, 3, 4, -0.5, 0, 20);
            assert!(rating.sr.unwrap() >= 1250, "{rating:?}");
        }
        apply(Minigame::BridgeWars, &mut rating, Player { mu: 1245.0, sigma: 50.0, fixed: false }, 3, 4, -0.5, 0, 30);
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
    fn seasons_end_at_a_midnight_in_korea_three_days_apart_until_season_4_and_four_weeks_from_it() {
        // Season 1 ends 2026-12-09 00:00 KST, 2026-12-08 15:00 UTC: the
        // third midnight in Korea after the day it was written, 2026-12-06.
        assert_eq!(SEASON_1_ENDS, 1_796_742_000);
        // (Days from 1970 to 2026-12-09, by the calendar: 56 years with 14
        // leap days among them, and 342 days of 2026.)
        let midnight_utc = (56 * 365 + 14 + 342) * DAY;
        assert_eq!(SEASON_1_ENDS, midnight_utc - 9 * 3600);
        // A midnight in Korea, nine hours ahead: whatever it is set to on
        // the day of a deploy has to be one too.
        assert_eq!((SEASON_1_ENDS + 9 * 3600) % DAY, 0, "not a midnight in Korea");
        assert_eq!(season_ends(1), SEASON_1_ENDS);
        // Season 1 until that second, season 2 from it.
        assert_eq!(season_at(SEASON_1_ENDS - 1).number, 1);
        assert_eq!(season_at(SEASON_1_ENDS).number, 2);
        // The day ranks came, 2026-11-30 12:00 UTC, and long before: 1.
        assert_eq!((season_at(1_796_040_000).number, season_at(0).number), (1, 1));
        assert_eq!(season_at(1_796_040_000), Season { number: 1, begins: 0, ends: SEASON_1_ENDS });
        // Every season after it until season 4 was three days, and from
        // it, the one running when Hajun had them four weeks (2026-12-15),
        // four weeks: each ending at a midnight in Korea, each beginning the
        // second the one before ends.
        assert_eq!((THREE_DAYS, SEASON_LENGTH, LONG_FROM), (3 * DAY, 28 * DAY, 4));
        for number in 2..200u16 {
            let (begins, ends) = (season_ends(number - 1), season_ends(number));
            let length = if number < LONG_FROM { 3 * DAY } else { 28 * DAY };
            assert_eq!(ends - begins, length, "season {number}");
            assert_eq!((ends + 9 * 3600) % DAY, 0, "season {number}");
            assert_eq!(season_at(begins), Season { number, begins, ends });
            assert_eq!(season_at(ends - 1).number, number);
            assert_eq!(season_at(begins + DAY + 5).number, number);
        }
        // Season 2 ended 2026-12-12 00:00 KST and season 3 2026-12-15
        // 00:00 KST, as they did; season 4 ends 2027-01-12 00:00 KST.
        assert_eq!((season_ends(2), season_ends(3), season_ends(4)), (1_797_001_200, 1_797_260_400, SEASON_4_ENDS));
        assert_eq!(SEASON_4_ENDS, 1_799_679_600);
        assert_eq!(SEASON_4_ENDS, Calendar::THREE_DAYS.ends(3) + 28 * DAY);
        // The evening this was written, 2026-12-15 in Korea: season 4,
        // since season 3's end.
        assert_eq!(season_at(1_797_340_000), Season { number: 4, begins: 1_797_260_400, ends: SEASON_4_ENDS });
        assert_eq!(season_at(1_797_260_399).number, 3);
        // A calendar of a run's own (the server's `RT_SEASON_SECS`): the
        // season the tables are in until a minute and a half from its
        // start, and one every minute and a half after.
        let run = Calendar { first: 7, first_ends: 1_000_090, length: 90, before: None };
        assert_eq!(run.at(1_000_000), Season { number: 7, begins: 1_000_000, ends: 1_000_090 });
        assert_eq!(run.at(1_000_089).number, 7);
        assert_eq!(run.at(1_000_090), Season { number: 8, begins: 1_000_090, ends: 1_000_180 });
        assert_eq!(run.at(1_000_270).number, 10);
        assert_eq!((run.ends(7), run.ends(9), run.ends(3)), (1_000_090, 1_000_270, 1_000_090));
        // The end of time is no season past the last there is a number for.
        assert_eq!(season_at(u64::MAX).number, u16::MAX);
        // The brackets a Top 100 title was to have said its place by,
        // before it came to say the place itself.
        assert_eq!((top_bracket(1), top_bracket(25), top_bracket(26)), (1, 25, 50));
        // Five games of a season for the Top 100, where it was twenty.
        assert!(top_worthy(TOP_FROM, 5) && !top_worthy(TOP_FROM, 4) && !top_worthy(TOP_FROM - 1, 50));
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
            apply(Minigame::KnockOff, &mut ratings[me], rated.players[0][0], place, 4, rated.score[0], 0, 1 + game as u64);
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
