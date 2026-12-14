//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the trap and the sentry: where one of the computer's players lays each
//! (`docs/bridge-wars.md`, the entry of that day). Whatever this part adds
//! to the brain is here: its numbers, its helpers, and what a bot keeps in
//! mind for it ([`State`]).
//!
//! His words, two messages minutes apart that afternoon: "oh also for
//! sentry, bots should gravitate toward putting them in their own island
//! like a bit near their anchor, and for trap bots should gravitate toward
//! placing the trap on the bridge that comes towards their anchor, not
//! directly in front of their anchor cuz enemy can break ur anchor even
//! while trapped if u place the trap right next to the anchor." And: "so
//! its like enemy can get trapped, and the sentry and anchor laser can tick
//! the enemy away while theyre trapped too so it can be a defeensive
//! strategy". So the three are one defence: whoever comes for the anchor is
//! held on the way in, where its team's sentries and its laser reach them
//! and they do not reach the anchor.

#[allow(unused_imports)]
use super::*;

use crate::bridge_wars::{LASER_REACH, SENTRY_HIGH, SENTRY_REACH, SNARE_FOOT, SNARE_REACH, SNARE_SLACK};

/// Whether no trap of the computer's is ever laid where someone it held
/// could hit its own team's anchor ([`CLEAR`]): Hajun's "not directly in
/// front of their anchor cuz enemy can break ur anchor even while trapped
/// if u place the trap right next to the anchor", a never. Every use of a
/// trap goes by it ([`Squad::snare_spot`]). On, always; off, as before.
pub(super) const NO_SNARE_BY_THE_ANCHOR: bool = true;

/// Whether one of the computer's players at home lays its traps on the way
/// in to its anchor, where its team's sentries and its laser reach
/// ([`Squad::ward_snare`]): Hajun's "trap bots should gravitate toward
/// placing the trap on the bridge that comes towards their anchor". Off,
/// it lays one at home only as before, now and then at the mouth of a
/// bridge with nobody about.
pub(super) const SNARES_ON_THE_WAY_IN: bool = true;

/// Whether one of the computer's players at home sets its sentries a bit
/// out from its anchor toward the way people come in ([`Squad::home_sentry`]),
/// and sets fewer elsewhere ([`Leans::abroad`]): Hajun's "bots should
/// gravitate toward putting them in their own island like a bit near their
/// anchor". Off, as before: at home now and then with nothing to do.
pub(super) const SENTRIES_AT_HOME: bool = true;

/// How far from its own team's anchor a trap's middle must lie, at the
/// least, in metres, for nobody it holds to hit that anchor: a blow reaches
/// [`REACH`] from the hitter's middle and the anchor's own width
/// ([`ANCHOR_RADIUS`]) besides (`bridge_wars::anchor_in_reach`); whoever a
/// trap holds is held at its middle, or, where that is over an edge, where
/// they stood, within its reach and a foot's ([`SNARE_REACH`],
/// [`SNARE_FOOT`]); and a person held may stray [`SNARE_SLACK`] from there
/// before they are put back. And a metre more, for what a device and the
/// server may differ by (mine). 5.6 m all told.
pub(super) const CLEAR: f32 = REACH + crate::ANCHOR_RADIUS + SNARE_REACH + SNARE_FOOT + SNARE_SLACK + 1.0;

/// How far inside a sentry's or a laser's reach a trap is laid for it to
/// count as covered by it, in metres: whoever it holds is held at its
/// middle, and a little in from the very edge of the reach (mine).
pub(super) const COVER_MARGIN: f32 = 1.0;

/// How far from its anchor a bot looks for the way in, in metres: the
/// planks of whatever bridge comes within this of it, and its island's
/// land from where each comes ashore to the anchor. A little more than a
/// laser's reach, which is what can cover a trap there (mine).
pub(super) const WAY_IN: f32 = LASER_REACH + 4.0;

/// How keen one at home with a trap is to lay it on the way in, a second,
/// thrown against each frame, before who it is counts (mine): a few
/// seconds after it comes home with one, mostly.
pub(super) const WARD_KEEN: f32 = 0.6;

/// How long one that has made up its mind to keep its trap for somewhere
/// its team's sentries or laser reach keeps it before it thinks again, in
/// seconds, thrown each time (mine): unless somewhere is covered sooner.
pub(super) const KEEPS: (f32, f32) = (30.0, 70.0);

/// How keen one at home with a sentry is to set it a bit out from its
/// anchor, a second, thrown against each frame, before who it is counts
/// (mine).
pub(super) const HOME_SENTRY_KEEN: f32 = 0.45;

/// How far from its anchor one sets a sentry at home, toward the way people
/// come in, in metres, thrown for each (mine; Hajun's "a bit near their
/// anchor"): out of the way of a blow on the anchor, and with the landing
/// of a bridge in its reach. Never nearer than [`SENTRY_NEAREST`].
pub(super) const SENTRY_OUT: (f32, f32) = (2.6, 6.5);
pub(super) const SENTRY_NEAREST: f32 = 2.2;

/// What a bot leans to this life in this part, each a spread thrown as it
/// first has need of it, and again each time it stands up ([`State`]): how
/// many of its team's traps it would have lying on the way in, and how many
/// of its team's sentries standing about its anchor; how likely it is to
/// keep a trap for where its team's sentries or laser reach, as a good
/// player would; how much of its keenness to set a sentry or lay a trap
/// away from home is left it, Hajun having asked for most at home; and how
/// far off everyone must be for it to lay or set one calmly at home, in
/// metres. All of it mine.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Leans {
    pub(super) snares: f32,
    pub(super) sentries: f32,
    pub(super) waits: f32,
    pub(super) abroad: f32,
    pub(super) calm: f32,
}

impl Leans {
    /// Thrown for a life of one of `temper` who plays as well as
    /// `competence` says. The better it reads a game, the more it waits for
    /// cover and the less it spends its wards abroad.
    fn throw(dice: &mut Dice, temper: Temper, competence: f32) -> Self {
        let wits = temper.wits;
        Self {
            snares: dice.around(1.5, 4.0) + wits,
            sentries: dice.around(1.5, 3.5) + wits,
            waits: (dice.around(0.35, 0.75) + 0.3 * wits + 0.1 * competence).min(0.95),
            abroad: dice.around(0.1, 0.4) * (1.0 - 0.5 * wits),
            calm: dice.around(8.0, 16.0),
        }
    }

    /// What one that has not thrown its own goes by: the middle of each.
    fn middling() -> Self {
        Self {
            snares: 2.75,
            sentries: 2.5,
            waits: 0.55,
            abroad: 0.25,
            calm: 12.0,
        }
    }
}

/// What a bot keeps in mind for this part: this life's leanings
/// ([`Leans`]); and until when, by the game's time, it keeps its trap for
/// somewhere on the way in that its team's sentries or laser reach, having
/// found none ([`KEEPS`]).
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    leans: Option<Leans>,
    keeps_until: f32,
}

impl State {
    /// As the bot dies, `now` seconds into the fight: what of this is
    /// forgotten with that life ([`Squad::died`]).
    pub(super) fn died(&mut self, _now: f32) {
        self.leans = None;
        self.keeps_until = 0.0;
    }

    /// This life's leanings, or the middling ones before they are thrown.
    pub(super) fn leans(&self) -> Leans {
        self.leans.unwrap_or_else(Leans::middling)
    }
}

/// Why one of the computer's players laid a trap ([`Counts::snares`]): on
/// the way in to its anchor ([`Squad::ward_snare`]); for someone at or
/// coming at its anchor; ahead of someone coming over a bridge at it;
/// behind it as it is chased; at the mouth of a bridge at home, as before
/// (with [`SNARES_ON_THE_WAY_IN`] off).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum SnareUse {
    WayIn,
    AtAnchor,
    Crossing,
    Chased,
    Mouth,
}

/// Why one of the computer's players set a sentry ([`Counts::sentries`]):
/// by its anchor with someone at it; in a fight; by the anchor of the
/// island it raids; a bit out from its anchor at home
/// ([`Squad::home_sentry`]), or as before with [`SENTRIES_AT_HOME`] off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum SentryUse {
    ByAnchor,
    Fight,
    Raid,
    Home,
}

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// ([`Squad::wards_tally`]): counts the brain alone can make (why it did a
/// thing), the game's own tally having the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// Traps laid, by why ([`SnareUse`], in its order).
    pub snares: [u32; 5],
    /// Sentries set, by why ([`SentryUse`], in its order).
    pub sentries: [u32; 4],
    /// Times one at home with a trap would have laid it on the way in but
    /// kept it, with nowhere there that its team's sentries or laser reach,
    /// as a good player would (and of those, holding a sentry to set
    /// first).
    pub kept: u32,
    pub kept_for_a_sentry: u32,
    /// Spots that would have done for a trap but for being where someone
    /// it held could hit its own anchor ([`CLEAR`]), passed over.
    pub too_near: u32,
}

impl Squad {
    /// What they have done in this part so far ([`Counts`]).
    pub fn wards_tally(&self) -> Counts {
        self.wards_told
    }

    /// Throws this life's leanings ([`Leans`]) the first time they are
    /// wanted.
    pub(super) fn ward_leans(&mut self, bot: &mut Bot) -> Leans {
        let (temper, competence) = (bot.temper, bot.competence);
        *bot.wards.leans.get_or_insert_with(|| Leans::throw(&mut self.dice, temper, competence))
    }

    /// Counts a trap laid, and why.
    pub(super) fn laid_for(&mut self, why: SnareUse) {
        self.wards_told.snares[why as usize] += 1;
    }

    /// Counts a sentry set, and why.
    pub(super) fn set_for(&mut self, why: SentryUse) {
        self.wards_told.sentries[why as usize] += 1;
    }

    /// Where one of the computer's players at home would lay a trap on the
    /// way in to its anchor just now, if anywhere (since 2026-12-14; Hajun:
    /// "trap bots should gravitate toward placing the trap on the bridge
    /// that comes towards their anchor, not directly in front of their
    /// anchor ... so its like enemy can get trapped, and the sentry and
    /// anchor laser can tick the enemy away while theyre trapped too"). On
    /// its own island, or on a bridge by it, with nobody of another team
    /// nearer than it counts calm this life, and fewer of its team's traps
    /// lying on the way in than it would have ([`Leans`]); then by a throw
    /// of the dice, keener the better it reads a game ([`WARD_KEEN`]).
    ///
    /// Where: on the planks of a bridge that comes within [`WAY_IN`] of its
    /// anchor, or on its island's land on the walk from where one comes
    /// ashore to the anchor ([`ways_in`]); never nearer the anchor than
    /// [`CLEAR`] and a little more, thrown; each spot weighed by what of
    /// its team's reaches it (the laser, a sentry or two), the planks over
    /// the land, and nearer the shore over further out, and a throw for
    /// each, wider the worse it plays, the best taken. A good player wants
    /// one of its team's sentries or its laser over it, and with none
    /// keeps the trap for later, setting a sentry first if it has one
    /// ([`Leans::waits`]); a poor one keeps it less often (0.35 to 0.75 of
    /// the times, against up to 0.95), and so lays it more. With no bridge onto
    /// its island yet, where one would come ashore from the middle of the
    /// map or the islands either side, as far as any of that is clear of
    /// the anchor.
    pub(super) fn ward_snare(&mut self, bot: &mut Bot, ways: &SnareWays, view: &View, dt: f32, foes: &[Vec2]) -> Option<Vec2> {
        let nav = view.nav;
        let team = arena_team(bot.seat);
        let mine = usize::from(team) % ARENA_TEAMS;
        let anchor = nav.layout().anchors[mine];
        let here = bot.body.at.xz();
        let grid = nav.grid();
        let home = Region::Team(team);
        let near_home = (grid.region(here) == Some(home) && grid.height(here).is_some()) || (nav.on_plank(here) && here.distance(anchor) < WAY_IN);
        if !near_home || matches!(bot.goal, Goal::Retreat) || view.anchors[mine] <= 0.0 {
            return None;
        }
        let leans = bot.wards.leans();
        if foes.iter().any(|at| at.distance(here) < leans.calm) {
            return None;
        }
        let wits = bot.temper.wits;
        if self.dice.roll() >= dt * WARD_KEEN * (0.6 + 0.6 * wits + 0.2 * bot.temper.zeal) {
            return None;
        }
        let lying = view.snares.iter().filter(|snare| snare.team() == team && (CLEAR - 0.5..WAY_IN).contains(&snare.at().xz().distance(anchor))).count();
        if lying as f32 >= leans.snares {
            return None;
        }
        let level = bot.body.at.y;
        let clear = CLEAR + self.dice.between(0.0, 1.5);
        let mut spots = ways_in(nav, team, anchor);
        if spots.is_empty() {
            spots = shores(nav, team, anchor);
        }
        let mut too_near = false;
        let mut weighed: Vec<(Vec2, f32, f32)> = Vec::new();
        for at in spots {
            let far = at.distance(anchor);
            let reach = at.distance(here);
            if !(DYNAMITE_NEAREST + 0.3..=DYNAMITE_FURTHEST - 0.3).contains(&reach) {
                continue;
            }
            let Some(ground) = nav.ground(at) else {
                continue;
            };
            if (ground - level).abs() >= 1.5 || view.snares.iter().any(|snare| snare.team() == team && snare.at().xz().distance(at) < ways.apart) {
                continue;
            }
            if far < clear {
                too_near = true;
                continue;
            }
            let cover = cover_at(view, team, at, ground);
            let plank = if nav.on_plank(at) && grid.height(at).is_none() { 0.4 } else { 0.0 };
            let out = (far - (LASER_REACH - COVER_MARGIN)).max(0.0) * 0.25;
            weighed.push((at, cover, cover + plank - out));
        }
        if too_near && weighed.is_empty() {
            self.wards_told.too_near += 1;
        }
        if weighed.is_empty() {
            return None;
        }
        // A good player wants it where its team's sentries or laser reach.
        // Having made up its mind to keep it, it keeps it a while, unless
        // somewhere is covered meanwhile.
        let covered = weighed.iter().any(|&(_, cover, _)| cover > 0.0);
        if !covered && view.elapsed < bot.wards.keeps_until {
            return None;
        }
        if !covered && self.dice.roll() < leans.waits {
            bot.wards.keeps_until = view.elapsed + self.dice.around(KEEPS.0, KEEPS.1);
            self.wards_told.kept += 1;
            if view.outfits.kit(bot.seat).held(Utility::Sentry) > 0 {
                self.wards_told.kept_for_a_sentry += 1;
            }
            return None;
        }
        let loose = 0.5 + 1.5 * (1.0 - wits) * (1.0 - 0.5 * bot.competence);
        let mut best: Option<(Vec2, f32)> = None;
        for (at, _, worth) in weighed {
            let worth = worth + self.dice.between(0.0, loose);
            if best.is_none_or(|(_, most)| worth > most) {
                best = Some((at, worth));
            }
        }
        // And not on the very spot it was weighed at: a hand or so off it,
        // where that is still ground at its level and clear of the anchor.
        let (at, _) = best?;
        let off = at + Vec2::new(self.dice.between(-0.5, 0.5), self.dice.between(-0.5, 0.5));
        let still = nav.ground(off).is_some_and(|ground| (ground - level).abs() < 1.5)
            && off.distance(anchor) >= clear
            && (DYNAMITE_NEAREST + 0.3..=DYNAMITE_FURTHEST - 0.3).contains(&off.distance(here));
        Some(if still { off } else { at })
    }

    /// Where one of the computer's players at home would set a sentry just
    /// now, if anywhere (since 2026-12-14; Hajun: "bots should gravitate
    /// toward putting them in their own island like a bit near their
    /// anchor"): on its own island's land, with nobody of another team
    /// nearer than it counts calm this life, fewer of its team's sentries
    /// standing about its anchor than it would have ([`Leans`]), by a throw
    /// of the dice ([`HOME_SENTRY_KEEN`]). Where: a bit out from its anchor
    /// ([`SENTRY_OUT`], never nearer than [`SENTRY_NEAREST`]) toward where a
    /// bridge comes ashore on its island, the one its team's sentries reach
    /// least first, or with none yet toward the middle of the map, the
    /// side another team comes from; a little this way or that, thrown. A
    /// good player keeps to that line; a poor one sets it anywhere about
    /// the anchor. Apart from its team's others, as before
    /// ([`SENTRY_APART`]), and on the island, never on a plank.
    pub(super) fn home_sentry(&mut self, bot: &Bot, view: &View, dt: f32, foes: &[Vec3]) -> Option<Vec2> {
        let nav = view.nav;
        let team = arena_team(bot.seat);
        let mine = usize::from(team) % ARENA_TEAMS;
        let anchor = nav.layout().anchors[mine];
        let here = bot.body.at.xz();
        let level = bot.body.at.y;
        let grid = nav.grid();
        let home = Region::Team(team);
        let on_land = |at: Vec2| grid.height(at).is_some() && grid.region(at) == Some(home) && !nav.on_plank(at);
        if !on_land(here) || matches!(bot.goal, Goal::Retreat) {
            return None;
        }
        let leans = bot.wards.leans();
        if foes.iter().any(|foe| foe.xz().distance(here) < leans.calm) {
            return None;
        }
        let wits = bot.temper.wits;
        if self.dice.roll() >= dt * HOME_SENTRY_KEEN * (0.6 + 0.6 * wits) {
            return None;
        }
        let ours: Vec<Vec3> = view.sentries.iter().filter(|sentry| sentry.team() == team).map(|sentry| sentry.at()).collect();
        let about = ours.iter().filter(|at| at.xz().distance(anchor) < WAY_IN).count();
        if about as f32 >= leans.sentries {
            return None;
        }
        // What to watch over: where a bridge comes ashore, the one least
        // watched first; with none, the middle of the map.
        let landings = landings(nav, team);
        let watched = |at: Vec2| ours.iter().filter(|sentry| sentry.xz().distance(at) <= SENTRY_REACH - COVER_MARGIN).count();
        let toward = landings
            .iter()
            .map(|&at| (at, watched(at) as f32 + self.dice.between(0.0, 0.8)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(Vec2::ZERO, |(at, _)| at);
        let good = self.dice.roll() < 0.35 + 0.65 * wits;
        let way = if good {
            Vec2::from_angle(self.dice.between(-0.45, 0.45)).rotate((toward - anchor).normalize_or(-anchor.normalize_or(Vec2::X)))
        } else {
            Vec2::from_angle(self.dice.roll() * std::f32::consts::TAU)
        };
        let far = if good { self.dice.around(SENTRY_OUT.0, SENTRY_OUT.1) } else { self.dice.between(SENTRY_NEAREST, 9.0) };
        let apart = self.dice.around(SENTRY_APART.0, SENTRY_APART.1);
        let fits = |at: Vec2| {
            (DYNAMITE_NEAREST + 0.3..=DYNAMITE_FURTHEST - 0.3).contains(&at.distance(here))
                && at.distance(anchor) >= SENTRY_NEAREST
                && on_land(at)
                && nav.walkable_at(at)
                && nav.ground(at).is_some_and(|ground| (ground - level).abs() < 1.5)
                && !ours.iter().any(|sentry| sentry.xz().distance(at) < apart)
        };
        // Out along that way, or nearer in where the island ends sooner.
        [1.0f32, 0.8, 0.6, 1.25]
            .into_iter()
            .map(|share| anchor + way * (far * share).max(SENTRY_NEAREST))
            .find(|&at| fits(at))
    }
}

/// How much of `team`'s reaches a trap at `at`, its ground at `ground`, as
/// a weight: 1 for its anchor's laser, while the anchor stands and its team
/// has one, and 0.8 for each of its sentries, two at the most; each with
/// [`COVER_MARGIN`] in hand.
pub(super) fn cover_at(view: &View, team: u8, at: Vec2, ground: f32) -> f32 {
    let mine = usize::from(team) % ARENA_TEAMS;
    let anchor = view.nav.layout().anchors[mine];
    let laser = view.outfits.teams[mine].laser > 0 && view.anchors[mine] > 0.0 && anchor.distance(at) <= LASER_REACH - COVER_MARGIN;
    let sentries = view
        .sentries
        .iter()
        .filter(|sentry| sentry.team() == team && sentry.at().xz().distance(at) <= SENTRY_REACH - COVER_MARGIN && (sentry.at().y - ground).abs() <= SENTRY_HIGH)
        .count()
        .min(2);
    f32::from(u8::from(laser)) + 0.8 * sentries as f32
}

/// Where the planks of a bridge come ashore on `team`'s island: the shore
/// end of each plank with one end on its land and the other off it.
pub(super) fn landings(nav: &Nav, team: u8) -> Vec<Vec2> {
    let grid = nav.grid();
    let home = Region::Team(team);
    let ashore = |at: Vec2| grid.height(at).is_some() && grid.region(at) == Some(home);
    nav.planks()
        .filter_map(|(a, b)| match (ashore(a), ashore(b)) {
            (true, false) => Some(a),
            (false, true) => Some(b),
            _ => None,
        })
        .collect()
}

/// The way in to `team`'s anchor at `anchor`, as spots a trap could lie
/// on: along the planks of every bridge that comes within [`WAY_IN`] of it,
/// off the land, every 0.7 m or so; and on its island's land, every 0.8 m
/// from where one comes ashore to the anchor.
pub(super) fn ways_in(nav: &Nav, team: u8, anchor: Vec2) -> Vec<Vec2> {
    let grid = nav.grid();
    let home = Region::Team(team);
    let ashore = |at: Vec2| grid.height(at).is_some() && grid.region(at) == Some(home);
    let mut spots = Vec::new();
    for (a, b) in nav.planks() {
        if a.distance(anchor).min(b.distance(anchor)) > WAY_IN {
            continue;
        }
        let pieces = (a.distance(b) / 0.7).ceil().max(1.0) as usize;
        for piece in 0..=pieces {
            let at = a.lerp(b, piece as f32 / pieces as f32);
            if at.distance(anchor) <= WAY_IN && grid.height(at).is_none() {
                spots.push(at);
            }
        }
        if ashore(a) != ashore(b) {
            let shore = if ashore(a) { a } else { b };
            let to = anchor - shore;
            let far = to.length();
            let mut along = 0.0;
            while along < far {
                let at = shore + to / far.max(1e-3) * along;
                if ashore(at) {
                    spots.push(at);
                }
                along += 0.8;
            }
        }
    }
    spots
}

/// Where a bridge would come ashore on `team`'s island with none there
/// yet: a pace in from its edge, toward the middle of the map and the
/// islands either side of it, every fifteen degrees within 75 degrees of
/// the middle.
pub(super) fn shores(nav: &Nav, team: u8, anchor: Vec2) -> Vec<Vec2> {
    let grid = nav.grid();
    let home = Region::Team(team);
    let middle = nav.layout().islands[usize::from(team) % ARENA_TEAMS];
    let toward = (-middle).normalize_or(Vec2::X);
    let mut spots = Vec::new();
    for step in -5..=5 {
        let way = Vec2::from_angle(step as f32 * 15f32.to_radians()).rotate(toward);
        let mut along = 0.0;
        let mut last = None;
        while along < 30.0 {
            let at = middle + way * along;
            if grid.height(at).is_some() && grid.region(at) == Some(home) {
                last = Some(at);
            } else if last.is_some() {
                break;
            }
            along += 0.5;
        }
        if let Some(edge) = last {
            let at = edge - way * 0.8;
            if at.distance(anchor) <= WAY_IN {
                spots.push(at);
            }
        }
    }
    spots
}
