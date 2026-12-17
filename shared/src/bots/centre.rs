//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the middle of the map and its amethyst: how much they go for it, where they stand about there, and the way a raid takes
//! (`docs/black-market/1214-centre.md`). Whatever this part adds
//! to the brain is here: its numbers, its helpers, and what a bot keeps in
//! mind for it ([`State`]).
//!
//! His words: "update the bots in bridgewars so they kinda try to get
//! amethyst a bit more than now (especially in pvptownmap the bots are soo
//! rarely seen around the center - should be around center in the ring and
//! the middle island rather than on the street too, and even when they go
//! on raid they should like first head near the center then go to another
//! island rather than going by the edge. for pvptownmap2, it is ok, but
//! still should get more amethyst slightly more than now ...)".
//!
//! What comes of it, each by a switch of its own:
//!
//! * **More amethyst** ([`MORE_AMETHYST`]): what lies on an amethyst pad is
//!   worth more to a bot, and from further off, by how keen on it this one
//!   is ([`State::keen`], thrown once a game); the other teams' pads of the
//!   ring are fair to it from a time thrown for it, not only late
//!   ([`State::others_from`]); and the one that keeps the base goes now and
//!   then for its own pad's and the middle's, while nobody is near its
//!   island ([`KEEPERS_GO_FOR_AMETHYST`]).
//! * **About the ring, not the street** ([`WAITS_IN_THE_RING`],
//!   [`LOOKS_ABOUT_THE_RING`]): one in the mood to be out, with nothing
//!   pressing, goes and waits by an amethyst pad of the ring, or the one on
//!   the island in the void, for its next piece, as it waits at its own pad
//!   at home; whoever looks about looks about the ring and the island more
//!   than anywhere, and never where a bus sweeps.
//! * **A raid by the centre** ([`RAIDS_BY_THE_CENTRE`]): one setting out on
//!   a raid on the town's map goes first into the ring on its own side and
//!   round it to theirs, or by one of the two sides alone, so near the
//!   middle, all thrown for the raid, and on from there; a share of raids,
//!   thrown, go straight.
//! * **Into the ring the short way** ([`INTO_THE_RING`]): one outside the
//!   road going to a pad or a place to look about from in the ring round
//!   from where it is goes in on its own side first, across the road the
//!   shortest way, and round inside it.
//! * **The island in the void sooner** ([`SOONER_TO_THE_CORE`]): on the
//!   town's map a team bridges in to it from a time thrown between 60 and
//!   180 s, not 100 and 260.
//!
//! What is thrown here is thrown with dice of its own (`Squad::
//! centre_dice`), so that with every switch off the games are those of
//! before to the number.
//!
//! How much of each on which map is [`Tactics`]: the town's map much, Mars
//! a little ("it is ok"). Every threshold here is a spread, thrown, leaning
//! by who the bot is (Hajun's rule: "if some thing becomes a definite
//! if-then, then its not a real human, but a program"); the one never is
//! that nobody is sent to wait, or to stand looking about, where a bus
//! sweeps.

use super::*;
use crate::bridge_wars::{ANCHORS_BREAK, Bus, next_at};

/// Whether an amethyst pad's offer is the keener one of 2026-12-14
/// ([`Squad::amethyst_score`], [`Squad::amethyst_fair`]): on. Off, it is
/// scored as it was, `0.56 + 0.08 * min(lying, 2) - metres / 300`, and
/// another team's pad of the ring is fair only late.
pub(super) const MORE_AMETHYST: bool = true;
/// Whether the one that keeps the base goes now and then for the amethyst
/// on its own pad of the ring and the middle's, while nobody is near its
/// island ([`Squad::keeper_errand`]): on.
pub(super) const KEEPERS_GO_FOR_AMETHYST: bool = true;
/// Whether one in the mood to be out, with nothing pressing, goes and waits
/// by an amethyst pad of the ring or of the island in the void for its
/// next piece ([`Squad::ring_offers`]): on.
pub(super) const WAITS_IN_THE_RING: bool = true;
/// Whether whoever looks about on the town's map looks about the ring and
/// the island in the void more than anywhere, and never where a bus sweeps
/// ([`Squad::lookout`]): on. Off, it looks about as it did, by where its
/// team's way comes ashore, which is on the road.
pub(super) const LOOKS_ABOUT_THE_RING: bool = true;
/// Whether a raid on the town's map goes by the centre first
/// ([`Squad::raid_way`]): on.
pub(super) const RAIDS_BY_THE_CENTRE: bool = true;
/// Whether a team on the town's map bridges in to the island in the void
/// from a time thrown between its map's own ([`Tactics::core_from`], 60 to
/// 180 s there) rather than between [`CORE_FROM`]'s, as every map did: on.
pub(super) const SOONER_TO_THE_CORE: bool = true;

/// How keen on amethyst a bot is this game, as a part of what the map has
/// it ([`Tactics::amethyst_each`]), before who it is leans it. Mine.
const KEEN: (f32, f32) = (0.7, 1.3);
/// How long one waits by a pad of the ring, in seconds, at the most this
/// time, before how keen it is leans it: as at home ([`PAD_WAIT`]) but
/// longer, amethyst coming once every 30 to 60 s where silver comes every
/// two. Mine.
/// (12 to 40 s as its part left it; half as long again with the seven
/// parts together, the integrator's: Hajun's "defend ur position near the
/// center of the map to horde ur amethyst gens".)
const RING_WAIT: (f32, f32) = (18.0, 60.0);

/// Whether sapphire lying on a pad is worth going further for too, as the
/// amethyst is since that day ([`sapphire_score`]): on. (The integrator's,
/// 2026-12-14: with the amethyst alone worth more, the computer's players
/// took a third less sapphire off the pads of the town's map in a game,
/// 38.4 for 59.9, and their teams bought a third fewer upgrades, the
/// anchor's laser among them; with it, as much as before.)
pub(super) const SAPPHIRE_KEEPS_UP: bool = true;
/// How far off sapphire lying on a pad is worth nothing more to a bot, in
/// metres, on the town's map, on Mars (300 on both until that day), on
/// the volcano (since later that day; Mars's, mine), on the atoll
/// (since 2026-12-17; Mars's, mine) and on the city (since 2026-12-18;
/// Mars's, mine).
const SAPPHIRE_FAR: (f32, f32, f32, f32, f32) = (350.0, 340.0, 340.0, 340.0, 340.0);

/// What going for what lies on a sapphire pad `far` metres off is worth to
/// a bot, `stock` of it lying there: as it was before 2026-12-14 with
/// [`MORE_AMETHYST`] or [`SAPPHIRE_KEEPS_UP`] off; with both, less lost to
/// how far off it is, as the map has it ([`SAPPHIRE_FAR`]).
pub(super) fn sapphire_score(map: ArenaMap, stock: usize, far: f32) -> f32 {
    let lost = if MORE_AMETHYST && SAPPHIRE_KEEPS_UP {
        match map {
            ArenaMap::Town => SAPPHIRE_FAR.0,
            ArenaMap::Mars => SAPPHIRE_FAR.1,
            ArenaMap::Volcano => SAPPHIRE_FAR.2,
            ArenaMap::Atoll => SAPPHIRE_FAR.3,
            ArenaMap::City => SAPPHIRE_FAR.4,
        }
    } else {
        300.0
    };
    0.5 + 0.07 * stock.min(4) as f32 - far / lost
}
/// And how long before it thinks of waiting there again, done or not, in
/// seconds, before how much it roams leans it ([`PAD_AGAIN`] at home).
/// Mine.
const RING_AGAIN: (f32, f32) = (6.0, 24.0);
/// While it is about the ring already: how soon it thinks of waiting by a
/// pad again, in seconds, the least and the most; and how much likelier it
/// is to, than from outside it (Hajun: "should be around center in the
/// ring and the middle island rather than on the street": every way out
/// of the ring and back crosses the road twice). Mine.
const RING_ON: (f32, f32, f32) = (0.5, 4.0, 1.6);
/// What waiting by a pad of the ring is worth, against everything else
/// there is to do, thrown for each wait: over looking about
/// (`0.3 + 0.12 * roams`) and under going for what lies on a pad, a raid
/// and shopping (mine).
const RING_SCORE: (f32, f32) = (0.37, 0.47);
/// How whole one has to be to think of waiting by a pad of the ring, as a
/// part of its health, thrown each time it thinks of it; and how hurt it
/// has to be to give a wait up, thrown as the wait begins: each before how
/// bold it is leans it, the bolder the more hurt it will be out there.
/// Mine (2026-12-14, the lane's checker: 0.6 and 0.45 fixed until then,
/// which a person would not hold to; Hajun: "if some thing becomes a
/// definite if-then, then its not a real human, but a program").
const WAIT_WHOLE: (f32, f32) = (0.5, 0.72);
const WAIT_HURT: (f32, f32) = (0.35, 0.55);
/// How often the one that keeps the base thinks of going for its
/// amethyst, in seconds; and how long it is out for it once it does. Mine.
const ERRAND_AGAIN: (f32, f32) = (18.0, 50.0);
const ERRAND_LASTS: (f32, f32) = (18.0, 40.0);
/// How far from its island's middle nobody of another team may be for the
/// one that keeps the base to go out for amethyst, in metres, thrown each
/// time it thinks of it (mine: about where one coming at it is seen from
/// its shore).
const ERRAND_CLEAR: (f32, f32) = (32.0, 55.0);
/// How far from the middle of the town's map the place a raid goes by is,
/// in metres: on the path round the void (27.5 m out) and out to the
/// pads of the ring (35.8) and a little past them, short of the road (44).
/// Mine.
const VIA_OUT: (f32, f32) = (30.0, 41.0);
/// How far round from the line out to the island on the side it goes by,
/// at the most, either way, in radians (15 degrees: the arcs of path reach
/// 39.5 degrees round from it, the void between them). Mine.
const VIA_ROUND: f32 = 0.26;
/// How near the place a raid goes by it has to come to have been by it, in
/// metres, thrown for each raid, once it is inside the road. Mine.
const VIA_NEAR: (f32, f32) = (4.0, 12.0);
/// How long it keeps to the way by the centre before it gives it up and
/// goes straight, in seconds, thrown for each raid. Mine.
const VIA_GIVE_UP: (f32, f32) = (30.0, 55.0);
/// How far a spot one stands at is kept from where a bus sweeps, in metres
/// over a body's own half-width.
const LANE_CLEAR: f32 = 1.0;
/// Where the town's road begins, from the middle of its map, in metres
/// (`bridge_wars::LANES`: the inner half runs from 44 to 56 m out).
pub(super) const ROAD_IN: f32 = 44.0;

/// A raid's way by the centre, thrown as it sets out ([`Squad::raid_way`]):
/// whose island, and since when the raid has been on; the places in the
/// ring it has still to go by, on its own side and on theirs, in that
/// order; how near it has to come to each; and until when it keeps to
/// them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Via {
    pub(super) victim: u8,
    since: f32,
    pub(super) legs: [Option<Vec2>; 2],
    near: f32,
    until: f32,
}

/// How likely a raid by the centre is to go by the ring on both sides, its
/// own and then theirs, by its own side alone, or by theirs alone, before
/// amethyst lying on one leans it. Mine: both oftenest, as the way round
/// the ring from one side to the other keeps off the road but where the
/// arcs of path meet it.
const SIDES: [f32; 3] = [1.0, 0.5, 0.5];

/// A wait by a pad ([`Squad::ring_offers`]): which pad, until when at the
/// most, what it is worth, and how hurt it has to be to give it up
/// ([`WAIT_HURT`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Wait {
    pub(super) pad: usize,
    until: f32,
    score: f32,
    hurt: f32,
}

/// How much more hurt than most a bot will be before it gives up being out
/// by a pad, by how bold it is (about 1): a part to lean [`WAIT_WHOLE`] and
/// [`WAIT_HURT`] by, the bolder the less.
fn nerve(bot: &Bot) -> f32 {
    (2.0 - bot.temper.bold).clamp(0.7, 1.3)
}

/// What a bot keeps in mind for this part.
#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct State {
    /// How keen on amethyst it is, thrown the first time it is asked, for
    /// the game ([`KEEN`]); and from when the other teams' pads of the ring
    /// are fair to it.
    keen: Option<f32>,
    others_from: f32,
    /// The wait by a pad it is on, and when it next thinks of one.
    pub(super) wait: Option<Wait>,
    wait_again: f32,
    /// The one that keeps the base: until when it is out for amethyst, and
    /// when it next thinks of it.
    errand: Option<f32>,
    errand_again: f32,
    /// The way of the raid it is on.
    pub(super) via: Option<Via>,
    /// Since when it has been about what it has been in the ring on its
    /// way to ([`ring_way`]): its goal's own time.
    been_in: Option<f32>,
}

impl State {
    /// As the bot dies, `now` seconds into the fight: what of this is
    /// forgotten with that life ([`Squad::died`]): the wait, the errand and
    /// the raid it was on. How keen it is stays: that is who it is.
    pub(super) fn died(&mut self, _now: f32) {
        self.wait = None;
        self.errand = None;
        self.via = None;
    }
}

/// What the computer's players of a game have done in this part so far,
/// all of them together, for measuring them by whole games
/// ([`Squad::centre_tally`]): counts the brain alone can make (why it did a
/// thing), the game's own tally having the rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// Waits by a pad begun: by its own team's pad of the ring, another
    /// team's, and the middle's.
    pub waits: [u32; 3],
    /// Times the one that keeps the base went out for amethyst.
    pub errands: u32,
    /// Raids set out on that went by the centre, and that went straight.
    pub by_the_centre: u32,
    pub straight: u32,
    /// Places it came to and looked about from ([`Goal::Scout`]) in the
    /// ring or on the island in the void ([`about_the_ring`]), and anywhere
    /// else.
    pub looks: [u32; 2],
}

impl Squad {
    /// What they have done in this part so far ([`Counts`]).
    pub fn centre_tally(&self) -> Counts {
        self.centre_told
    }

    /// How keen on amethyst the bot is ([`State::keen`]), thrown the first
    /// time it is asked: the more it roams and the better it plays, the
    /// keener (mine: a good player knows what the middle's amethyst buys).
    /// And from when another team's pad of the ring is fair to it, the
    /// bolder the sooner.
    fn keen(&mut self, bot: &mut Bot, tactics: &Tactics) -> f32 {
        if let Some(keen) = bot.centre.keen {
            return keen;
        }
        let keen = self.centre_dice.around(KEEN.0, KEEN.1) * (0.85 + 0.3 * bot.temper.roams) * (0.9 + 0.2 * bot.competence.clamp(0.0, 1.0));
        bot.centre.keen = Some(keen);
        bot.centre.others_from = self.centre_dice.around(tactics.others_from.0, tactics.others_from.1) * (1.4 - 0.4 * bot.temper.bold).clamp(0.6, 1.4);
        keen
    }

    /// What going for what lies on the amethyst pad numbered `pad` is worth
    /// to the bot, `lying` there, `pull` being how much keener the stall
    /// beside the middle's has it ([`Squad::black_pull`]): as it was before
    /// 2026-12-14 with [`MORE_AMETHYST`] off; with it, more for each piece
    /// lying and less lost to how far off it is, as the map has it
    /// ([`Tactics::amethyst_each`], [`Tactics::amethyst_far`]), by how keen
    /// the bot is, and a little less for another team's pad of the ring.
    pub(super) fn amethyst_score(&mut self, bot: &mut Bot, view: &View, pad: usize, lying: usize, pull: f32) -> f32 {
        let layout = view.nav.layout();
        let far = bot.body.at.xz().distance(layout.amethyst_pads[pad % layout.amethyst_pads.len()]);
        if !MORE_AMETHYST {
            return 0.56 + 0.08 * lying.min(2) as f32 - far / 300.0 + pull;
        }
        let tactics = Tactics::of(layout.map);
        let keen = self.keen(bot, &tactics);
        let team = usize::from(arena_team(bot.seat));
        let theirs = if pad == team || pad == MIDDLE_PAD { 0.0 } else { 0.03 };
        0.56 + tactics.amethyst_each * keen * lying.min(2) as f32 - far / tactics.amethyst_far + pull - theirs
    }

    /// Whether another team's amethyst pad of the ring is fair to the bot
    /// to go for, before late ([`State::others_from`]): with
    /// [`MORE_AMETHYST`] off, never.
    pub(super) fn amethyst_fair(&mut self, bot: &mut Bot, view: &View) -> bool {
        if !MORE_AMETHYST {
            return false;
        }
        let tactics = Tactics::of(view.nav.layout().map);
        self.keen(bot, &tactics);
        view.elapsed >= bot.centre.others_from
    }

    /// Whether the one that keeps the base, not otherwise out for the pads,
    /// is out for its amethyst just now ([`KEEPERS_GO_FOR_AMETHYST`]): every
    /// so often it thinks of it, and goes, as likely as the map has it
    /// ([`Tactics::keeper_errands`]) and the more it roams and the keener it
    /// is, while nobody of another team is near its island and its anchor
    /// stands; for a while, or until someone comes. Its own pad of the ring
    /// and the middle's alone, and only for what lies there.
    pub(super) fn keeper_errand(&mut self, bot: &mut Bot, view: &View, keeper: bool) -> bool {
        let now = view.elapsed;
        let layout = view.nav.layout();
        let tactics = Tactics::of(layout.map);
        // (Not once every anchor has broken: the last of a game is the last
        // standing, not amethyst.)
        if !KEEPERS_GO_FOR_AMETHYST || !keeper || tactics.keeper_errands <= 0.0 || now >= ANCHORS_BREAK {
            bot.centre.errand = None;
            return false;
        }
        let team = usize::from(arena_team(bot.seat));
        let heart = layout.islands[team % ARENA_TEAMS];
        let clear = |squad: &mut Self| {
            let within = squad.centre_dice.around(ERRAND_CLEAR.0, ERRAND_CLEAR.1);
            view.anchors[team] > 0.0
                && !view.seats.iter().enumerate().any(|(other, seen)| {
                    other < ARENA_SEATS && usize::from(arena_team(other)) != team && seen.alive && seen.at.xz().distance(heart) < within
                })
        };
        if let Some(until) = bot.centre.errand {
            if now < until && clear(self) {
                return true;
            }
            bot.centre.errand = None;
            bot.centre.errand_again = now + self.centre_dice.around(ERRAND_AGAIN.0, ERRAND_AGAIN.1) * (1.4 - 0.6 * bot.temper.roams);
            return false;
        }
        if now < bot.centre.errand_again {
            return false;
        }
        bot.centre.errand_again = now + self.centre_dice.around(ERRAND_AGAIN.0, ERRAND_AGAIN.1) * (1.4 - 0.6 * bot.temper.roams);
        let keen = self.keen(bot, &tactics);
        let odds = (tactics.keeper_errands * (0.3 + 0.7 * bot.temper.roams) * keen).clamp(0.0, 0.9);
        if self.centre_dice.roll() < odds && clear(self) {
            bot.centre.errand = Some(now + self.centre_dice.around(ERRAND_LASTS.0, ERRAND_LASTS.1));
            self.centre_told.errands += 1;
            return true;
        }
        false
    }

    /// Waiting by an amethyst pad for its next piece ([`WAITS_IN_THE_RING`]),
    /// among everything else it might do ([`Squad::think`]): one in the
    /// mood to be out (`out`), whole and with a way home, now and then
    /// thinks of going to wait by its own team's pad of the ring, the one
    /// on the island in the void once it can get there (the stall is beside
    /// it), or, once they are fair to it, another team's, the nearer the
    /// likelier and never one its teammate waits at; and goes, as likely as
    /// the map has it ([`Tactics::ring_waits`]) and the more it roams and
    /// the keener it is, if the next piece will be made within what it has
    /// the patience for this time. It stays while it would be
    /// ([`RING_WAIT`]), as at its own pad at home ([`PAD_WAIT`]); and is
    /// not back for a while ([`RING_AGAIN`]). It goes as for what lies on a
    /// pad ([`Goal::Fetch`]), and stands on it.
    pub(super) fn ring_offers(&mut self, bot: &mut Bot, view: &View, out: bool, reach: &dyn Fn(Vec2, Vec2) -> bool, offers: &mut Vec<(f32, Goal)>) {
        let (nav, now) = (view.nav, view.elapsed);
        let layout = nav.layout();
        let tactics = Tactics::of(layout.map);
        // (Nor waits once every anchor has broken: two left waiting by two
        // pads met nobody until the end, a draw, in one game of a hundred.)
        if !WAITS_IN_THE_RING || tactics.ring_waits <= 0.0 || now >= ANCHORS_BREAK {
            bot.centre.wait = None;
            return;
        }
        let here = bot.body.at.xz();
        let health = view.seats.get(bot.seat).map_or(1.0, |me| me.health);
        if let Some(wait) = bot.centre.wait {
            let at = layout.amethyst_pads[wait.pad];
            let lying = view.mint.held(FIRST_AMETHYST + wait.pad);
            let next = next_at(Item::Amethyst, now);
            let stays = now < wait.until && (lying > 0 || next <= wait.until) && health >= wait.hurt && reach(here, at);
            if stays {
                offers.push((wait.score, Goal::Fetch(at, Item::Amethyst)));
                return;
            }
            // (Done there, and still about the ring: soon at another,
            // rather than home over the road and back; [`RING_ON`].)
            bot.centre.wait = None;
            bot.centre.wait_again = now + self.ring_again(bot, nav);
            return;
        }
        if !out || now < bot.centre.wait_again {
            return;
        }
        // (Whole enough for it, by a mark thrown each time: hurt, it thinks
        // of it again at its next thought.)
        if health < self.centre_dice.around(WAIT_WHOLE.0, WAIT_WHOLE.1) * nerve(bot) {
            return;
        }
        bot.centre.wait_again = now + self.ring_again(bot, nav);
        let about = about_the_ring(nav, here);
        let team = usize::from(arena_team(bot.seat));
        let fair = self.amethyst_fair(bot, view);
        let keen = self.keen(bot, &tactics);
        // Its teammate's wait, if it is one of the computer's: not the same
        // pad.
        let mate = self.bots.get(mate_of(bot.seat)).and_then(Option::as_ref).and_then(|mate| mate.centre.wait).map(|wait| wait.pad);
        let core = layout.amethyst_pads[MIDDLE_PAD];
        let odds: Vec<f32> = (0..layout.amethyst_pads.len())
            .map(|pad| {
                let at = layout.amethyst_pads[pad];
                let lean = if pad == team {
                    1.0
                } else if pad == MIDDLE_PAD {
                    // (Its pad where the map has it on an island of its
                    // own, and it can get there.)
                    if nav.grid().region(core) == Some(core_land(layout)) { 1.3 } else { 0.0 }
                } else if fair {
                    0.45 * bot.temper.bold
                } else {
                    0.0
                };
                if lean <= 0.0 || mate == Some(pad) || !reach(here, at) || in_a_lane(layout, at) {
                    0.0
                } else {
                    lean / (1.0 + here.distance(at) / 90.0)
                }
            })
            .collect();
        if odds.iter().all(|odd| *odd <= 0.0) {
            return;
        }
        let goes = (tactics.ring_waits * (0.35 + 0.45 * bot.temper.roams) * keen * if about { RING_ON.2 } else { 1.0 }).clamp(0.02, 0.9);
        if self.centre_dice.roll() >= goes {
            return;
        }
        let pad = pick(&mut self.centre_dice, &odds);
        let at = layout.amethyst_pads[pad];
        // There, and for so long: if what lies there or the next piece is
        // to be had within it.
        let there = now + here.distance(at) / RUN_SPEED;
        let patience = self.centre_dice.around(RING_WAIT.0, RING_WAIT.1) * (0.6 + 0.4 * keen);
        let until = there + patience;
        if view.mint.held(FIRST_AMETHYST + pad) == 0 && next_at(Item::Amethyst, there) > until {
            return;
        }
        let score = self.centre_dice.around(RING_SCORE.0, RING_SCORE.1);
        let hurt = self.centre_dice.around(WAIT_HURT.0, WAIT_HURT.1) * nerve(bot);
        bot.centre.wait = Some(Wait { pad, until, score, hurt });
        self.centre_told.waits[if pad == team {
            0
        } else if pad == MIDDLE_PAD {
            2
        } else {
            1
        }] += 1;
        offers.push((score, Goal::Fetch(at, Item::Amethyst)));
    }

    /// How long before the bot thinks of waiting by a pad again, in
    /// seconds: soon while it is about the ring ([`RING_ON`]), and
    /// otherwise a while ([`RING_AGAIN`]), the less the more it roams.
    fn ring_again(&mut self, bot: &Bot, nav: &Nav) -> f32 {
        if about_the_ring(nav, bot.body.at.xz()) {
            self.centre_dice.around(RING_ON.0, RING_ON.1)
        } else {
            self.centre_dice.around(RING_AGAIN.0, RING_AGAIN.1) * (1.4 - 0.6 * bot.temper.roams)
        }
    }

    /// The places to look about from on the town's map ([`Squad::lookout`],
    /// [`LOOKS_ABOUT_THE_RING`]), each with its odds: the ring on its own
    /// side, the island in the void once it can get there, the ring on the
    /// side of each other team in play (the likelier the bolder), and the
    /// two smaller islands beside its own; where its team's way comes
    /// ashore, which on the town's map is on the road, a little. None where
    /// the map has no road (Mars), which keeps the places it had.
    pub(super) fn ring_lookouts(&mut self, bot: &Bot, view: &View, in_play: &dyn Fn(usize) -> bool) -> Option<Vec<(f32, Vec2)>> {
        let nav = view.nav;
        let layout = nav.layout();
        if !LOOKS_ABOUT_THE_RING || !layout.buses {
            return None;
        }
        let team = usize::from(arena_team(bot.seat)) % ARENA_TEAMS;
        let here = bot.body.at.xz();
        let core = nav.heart(Region::Core);
        let mut places: Vec<(f32, Vec2)> = vec![(2.2, self.ring_spot(nav, team))];
        if nav.grid().region(core) == Some(Region::Core) && Self::reachable(nav, here, core) {
            places.push((1.8, core));
        }
        for other in (0..ARENA_TEAMS).filter(|&other| other != team && in_play(other)) {
            places.push((0.9 * bot.temper.bold, self.ring_spot(nav, other)));
        }
        for island in beside(layout, team as u8) {
            places.push((1.0, layout.sapphire_pads[usize::from(island) % 4]));
        }
        Some(places)
    }

    /// A spot in the ring on the side of `team`'s island: out along the
    /// line to it from the middle of the map, or a little round from it,
    /// as far from the middle as [`VIA_OUT`] has it, thrown.
    fn ring_spot(&mut self, nav: &Nav, team: usize) -> Vec2 {
        let layout = nav.layout();
        let toward = layout.islands[team % ARENA_TEAMS].normalize_or_zero();
        let round = self.centre_dice.between(-VIA_ROUND, VIA_ROUND);
        let out = self.centre_dice.between(VIA_OUT.0, VIA_OUT.1);
        let at = Vec2::from_angle(round).rotate(toward) * out;
        nav.nearest_walkable(at).unwrap_or(layout.amethyst_pads[team % ARENA_TEAMS])
    }

    /// Where a raid on `victim` goes just now, if not straight to their
    /// island ([`RAIDS_BY_THE_CENTRE`]): thrown as it sets out, as likely as
    /// the map has it ([`Tactics::by_the_centre`]), less for one that comes
    /// at people unseen, more for one keen on amethyst, and only where their
    /// way in and its own way are from the middle: in to the ring on the
    /// side of its own island and round it to the side of theirs before it
    /// goes out to them, or by one of the two alone ([`SIDES`]), the likelier
    /// the side where amethyst lies, and on that pad if it does (to take it
    /// as it goes); otherwise a little round from the line out to the
    /// island and so far out ([`VIA_OUT`]), thrown. Each place gone by once
    /// it has come within so near of it, thrown, or once it has been at it a
    /// while; and given up if it cannot get there. None for a raid that goes
    /// straight, or once it has been by.
    pub(super) fn raid_way(&mut self, bot: &mut Bot, view: &View, victim: usize) -> Option<Vec2> {
        if !RAIDS_BY_THE_CENTRE {
            return None;
        }
        let (nav, now) = (view.nav, view.elapsed);
        let layout = nav.layout();
        let tactics = Tactics::of(layout.map);
        let here = bot.body.at.xz();
        let team = usize::from(arena_team(bot.seat)) % ARENA_TEAMS;
        let victim = victim % ARENA_TEAMS;
        let since = bot.goal_since;
        if bot.centre.via.is_none_or(|via| usize::from(via.victim) != victim || via.since != since) {
            let keen = self.keen(bot, &tactics);
            let odds = (tactics.by_the_centre * (1.0 - 0.35 * bot.persona.sneaks) * (0.8 + 0.25 * keen)).clamp(0.0, 0.95);
            let from_the_middle = nav.joined(Region::Team(victim as u8), Region::Middle)
                && (nav.joined(Region::Team(team as u8), Region::Middle) || nav.grid().region(here) == Some(Region::Middle));
            let mut legs = [None; 2];
            if from_the_middle && self.centre_dice.roll() < odds {
                let lying = |pad: usize| view.mint.held(FIRST_AMETHYST + pad) > 0;
                // Both sides, its own alone, or theirs alone: by the odds,
                // the likelier one where amethyst lies.
                let lean = [SIDES[0], SIDES[1] * if lying(team) { 2.0 } else { 1.0 }, SIDES[2] * if lying(victim) { 2.0 } else { 1.0 }];
                let which = pick(&mut self.centre_dice, &lean);
                for (leg, side) in [team, victim].into_iter().enumerate() {
                    if which == 0 || which == leg + 1 {
                        let at = if lying(side) { layout.amethyst_pads[side] } else { self.ring_spot(nav, side) };
                        legs[leg] = Some(at).filter(|at| Self::reachable(nav, here, *at) && !in_a_lane(layout, *at));
                    }
                }
            }
            if legs.iter().any(Option::is_some) {
                self.centre_told.by_the_centre += 1;
            } else {
                self.centre_told.straight += 1;
            }
            bot.centre.via = Some(Via {
                victim: victim as u8,
                since,
                legs,
                near: self.centre_dice.around(VIA_NEAR.0, VIA_NEAR.1),
                until: now + self.centre_dice.around(VIA_GIVE_UP.0, VIA_GIVE_UP.1),
            });
        }
        let mut via = bot.centre.via?;
        let inside = here.length() < ROAD_IN && nav.grid().region(here) == Some(Region::Middle);
        let leg = via.legs.iter().position(Option::is_some)?;
        let at = via.legs[leg]?;
        let near = here.distance(at) < 2.0 || (inside && here.distance(at) < via.near);
        if near || now >= via.until || !Self::reachable(nav, here, at) {
            via.legs[leg] = None;
            bot.centre.via = Some(via);
            return via.legs.iter().flatten().next().copied();
        }
        Some(at)
    }
}

/// Where one outside the town's ring, on the middle of the map, going to
/// `to` in the ring or on the island in the void round from where it is,
/// goes first ([`INTO_THE_RING`]): straight in to the ring on the side it
/// is on (the nearest of the four lines out to the teams' islands, where
/// the arcs of path are), and round inside it from there, which crosses
/// the road once and the shortest way, where its own way would cut across
/// it at a slant. Once it has been in the ring on its way there, no more:
/// the way round from one arc of path to the next goes by the road's
/// inner edge, where the void between them reaches it. None where it is
/// going is on that side, or on a map with no road.
pub(super) fn ring_way(bot: &mut Bot, nav: &Nav, to: Vec2) -> Option<Vec2> {
    let layout = nav.layout();
    let here = bot.body.at.xz();
    if !INTO_THE_RING || !layout.buses || to.length() >= ROAD_IN {
        return None;
    }
    if here.length() < ROAD_IN - 1.0 {
        bot.centre.been_in = Some(bot.goal_since);
    }
    if bot.centre.been_in == Some(bot.goal_since) || !matches!(nav.grid().region(here), Some(Region::Middle | Region::Pocket)) {
        return None;
    }
    let way = here.normalize_or_zero();
    let side = layout.islands.iter().map(|island| island.normalize_or_zero()).max_by(|a, b| a.dot(way).total_cmp(&b.dot(way)))?;
    // (On that side already: within the arc's reach of its line.)
    if side.dot(to.normalize_or_zero()) > 0.8 {
        return None;
    }
    nav.nearest_walkable(side * 39.0).filter(|at| !in_a_lane(layout, *at) && Squad::reachable(nav, here, *at))
}

/// Whether one going from outside the town's ring to somewhere in it round
/// from where it is goes in on its own side first ([`ring_way`]): on.
pub(super) const INTO_THE_RING: bool = true;

/// Whether a body standing at `at` would be where a bus sweeps, on a map
/// with buses, with [`LANE_CLEAR`] to spare: nowhere anyone is sent to
/// wait or to look about (a never).
pub(super) fn in_a_lane(layout: &Layout, at: Vec2) -> bool {
    layout.buses && Bus::sweeps(at, BODY + LANE_CLEAR).is_some()
}

/// Whether `at` is in the ring inside the town's road or on the island in
/// the void, or on Mars on the island under the dome or a landing beside
/// it: "around center in the ring and the middle island". On the volcano
/// (since later on 2026-12-14), on the ring round its crater, the island
/// in its lava or a pillar; not on an island half way out, 50 m off. On
/// the atoll (since 2026-12-17), on the island in its middle, a stepping
/// stone off it or an island with an amethyst pad; on the city (since
/// 2026-12-18), on the roof in its middle, a roof with an amethyst pad or
/// a bare red roof between them.
pub(super) fn about_the_ring(nav: &Nav, at: Vec2) -> bool {
    let layout = nav.layout();
    match nav.grid().region(at) {
        Some(Region::Core | Region::Step(_) | Region::Stone(_)) => true,
        Some(Region::Landing(_)) => layout.landings.is_some() || !layout.bars.is_empty(),
        Some(Region::Middle) => layout.landings.is_some() || at.length() < ROAD_IN,
        _ => false,
    }
}
