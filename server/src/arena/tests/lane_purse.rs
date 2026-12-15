//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is what they buy with the sapphire and the amethyst they come by, at their own stands and at the Black Market's stall:
//! what came of it in a whole game of the computer's players ([`Told`], for
//! `many_games_of_bots`), and its own whole-flow tests, a computer's seat
//! in a real [`Game`].
//!
//! Watched from outside, frame by frame, off what the game keeps (purses,
//! kits, the team's upgrades, what lies on the pads and the ground), so
//! that nothing of the rules is touched to count it: where each sapphire
//! and amethyst came from, what it went on, how long it was held, what was
//! held as each died, and the stays at each kind of stand.

#[allow(unused_imports)]
use super::*;
use roundtown_net::Item;
use roundtown_net::bots::Role;
use std::collections::BTreeMap;

/// What a purchase is counted as, in [`Told::bought`]'s order: the
/// upgrade shop's eight (sapphire), then what amethyst buys at the red
/// stand, then the Black Market's nine in [`Utility::BLACK`]'s order.
pub(super) const WARES: [&str; 26] = [
    "generator",
    "stronger swords",
    "better shields",
    "heal pool",
    "blind trap",
    "build speed",
    "laser",
    "fortify",
    "aura sword",
    "aura shield",
    "compass",
    "builder",
    "speed",
    "invisibility",
    "dynamite",
    "leap",
    "trap",
    "slam",
    "rc bomb",
    "dart",
    "emp",
    "graveyard",
    "knight",
    "giant",
    "lucky box",
    "grip",
];

/// Where the first of the Black Market's nine is in [`WARES`].
const FIRST_BLACK: usize = 17;

/// The red stand's things bought with amethyst, in [`WARES`]'s order
/// from "builder".
const AMETHYST_KINDS: [Utility; 6] = [Utility::Builder, Utility::Speed, Utility::Invisibility, Utility::Dynamite, Utility::Leap, Utility::Snare];

/// How near a stand anyone counts as at it, for its visits, in metres: the
/// outline in front of it and the step a bot stops short.
const AT_A_STAND: f32 = 4.0;

/// What came of it in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    /// Sapphire (0) and amethyst (1) that came into the eight's purses, by
    /// how: off a pad, off the ground (what the dead dropped), by a kill
    /// (a fall's spoils), and any other way (the harness's gifts).
    pub(super) got: [[u32; 4]; 2],
    /// And how much of each was spent.
    pub(super) spent: [u32; 2],
    /// Things bought, by [`WARES`].
    pub(super) bought: [u32; 26],
    /// Which of the nine the stall sold, and which of the eight bought
    /// there.
    pub(super) stock: [bool; 9],
    pub(super) stall_buyers: [bool; ARENA_SEATS],
    /// Which of the eight ever held two amethyst or more, and whether each
    /// was its team's runner (rather than its keeper) the first time it
    /// bought at the stall and the first time it held two.
    pub(super) held_two: [Option<bool>; ARENA_SEATS],
    pub(super) buyer_ran: [Option<bool>; ARENA_SEATS],
    /// Deaths of the eight before the end, and the sapphire and amethyst
    /// they held as they died, all together; and held by them at the end.
    pub(super) deaths: u32,
    pub(super) held_at_death: [u32; 2],
    pub(super) held_at_end: [u32; 2],
    /// Stays at the red, the blue and the black stand, by how many things
    /// were bought at each: none, one, two, three or more.
    pub(super) visits: [[u32; 4]; 3],
    /// Spells of holding the price of something to buy, sapphire (the
    /// next step of any team upgrade it lacks) and amethyst (the Aura
    /// Sword without one, or one of the stall's four with room for it):
    /// how long each lasted, and how it ended, spent, died, or neither.
    pub(super) spells: [Vec<f32>; 2],
    pub(super) spell_ends: [[u32; 3]; 2],
    /// By seat: sapphire got, amethyst got, sapphire spent, amethyst spent.
    pub(super) by_seat: [[u32; 4]; ARENA_SEATS],
    /// Who each seat was, and at what level it played.
    pub(super) who: [&'static str; ARENA_SEATS],
    pub(super) competence: [f32; ARENA_SEATS],
    /// The brain's own counts ([`roundtown_net::bots::Squad::purse_tally`]).
    pub(super) brain: Option<BrainCounts>,
    /// The brain's counts of the stall: cut off, near, out, further,
    /// reserved, thought again ([`roundtown_net::bots::Squad::stall_tally`]).
    pub(super) stall: [u32; 6],
    pub(super) over: f32,
}

/// The brain's counts, copied out.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct BrainCounts {
    visits: [u32; 3],
    visits_bought: u32,
    things: u32,
    rich_visits: u32,
    rich_bought_two: u32,
    spells: u32,
    spell_tenths: u32,
    spells_bought: u32,
    spells_died: u32,
}

/// What is kept from frame to frame of one game to tell it.
pub(super) struct Watch {
    purse: [Purse; ARENA_SEATS],
    kit: [Kit; ARENA_SEATS],
    teams: [Upgrades; ARENA_TEAMS],
    alive: [bool; ARENA_SEATS],
    /// What lies on the pads and the ground, by its id: in the order of its
    /// ids, so that the same games are told alike to the digit (a
    /// `HashMap`'s order put 0.1 amethyst a game down to the ground in one
    /// run and to "given" in the next; the checker's, 2026-12-14).
    pieces: BTreeMap<u32, (Item, u16, Vec2, bool)>,
    /// The stay each is on: which kind of stand, which stand, and how many
    /// bought there so far.
    visit: [Option<(usize, usize, u32)>; ARENA_SEATS],
    /// Since when each has held the price of something to buy, sapphire
    /// and amethyst.
    holding: [[Option<f32>; 2]; ARENA_SEATS],
}

/// The place of a resource in [`Told::got`]: sapphire 0, amethyst 1.
const DEAR: [Item; 2] = [Item::Sapphire, Item::Amethyst];

impl Watch {
    /// As the game begins.
    pub(super) fn new(game: &Game, told: &mut Told) -> Self {
        if let Some(stock) = game.outfits.stock {
            for (place, kind) in Utility::BLACK.into_iter().enumerate() {
                told.stock[place] = stock.contains(&kind);
            }
        }
        for seat in 0..ARENA_SEATS {
            if let Some(bot) = game.squad.bot(seat) {
                told.who[seat] = bot.persona().name;
            }
            told.competence[seat] = game.squad.competence(seat).unwrap_or(0.5);
        }
        Self {
            purse: std::array::from_fn(|seat| game.purses.get(seat).copied().unwrap_or_default()),
            kit: std::array::from_fn(|seat| game.outfits.kit(seat)),
            teams: game.outfits.teams,
            alive: std::array::from_fn(|seat| game.alive(seat)),
            pieces: BTreeMap::new(),
            visit: [None; ARENA_SEATS],
            holding: [[None; 2]; ARENA_SEATS],
        }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, _dt: f32) {
        let now = game.elapsed;
        let layout = game.layout();
        let purses: [Purse; ARENA_SEATS] = std::array::from_fn(|seat| game.purses.get(seat).copied().unwrap_or_default());
        let alive: [bool; ARENA_SEATS] = std::array::from_fn(|seat| game.alive(seat));
        for seat in 0..ARENA_SEATS {
            if told.held_two[seat].is_none() && purses[seat][Item::Amethyst.index()] >= 2 {
                told.held_two[seat] = game.squad.bot(seat).map(|bot| bot.role() == Role::Runner);
            }
        }
        // What came into purses: off a pad or the ground, by what is gone
        // from them this frame, to whoever nearest gained as much; the rest
        // by a kill, where one of the eight died this frame, or given.
        let mut gain = [[0u32; 2]; ARENA_SEATS];
        for seat in 0..ARENA_SEATS {
            for (place, item) in DEAR.into_iter().enumerate() {
                let (was, is) = (self.purse[seat][item.index()], purses[seat][item.index()]);
                if is > was && alive[seat] {
                    gain[seat][place] = u32::from(is - was);
                }
            }
        }
        let pieces: BTreeMap<u32, (Item, u16, Vec2, bool)> =
            game.mint.pieces().iter().map(|piece| (piece.id, (piece.item, piece.worth, piece.at, piece.dropped()))).collect();
        for (id, (item, worth, at, dropped)) in &self.pieces {
            if pieces.contains_key(id) {
                continue;
            }
            let Some(place) = DEAR.iter().position(|dear| dear == item) else {
                continue;
            };
            let taker = (0..ARENA_SEATS)
                .filter(|&seat| gain[seat][place] > 0 && game.at[seat].xz().distance(*at) < 6.0)
                .min_by(|&a, &b| game.at[a].xz().distance(*at).total_cmp(&game.at[b].xz().distance(*at)));
            if let Some(seat) = taker {
                let took = u32::from(*worth).min(gain[seat][place]);
                gain[seat][place] -= took;
                // (Whether it lay where the dead dropped it.)
                told.got[place][usize::from(*dropped)] += took;
                told.by_seat[seat][place] += took;
            }
        }
        let someone_died = (0..ARENA_SEATS).any(|seat| self.alive[seat] && !alive[seat]);
        for seat in 0..ARENA_SEATS {
            for place in 0..2 {
                if gain[seat][place] > 0 {
                    told.got[place][if someone_died { 2 } else { 3 }] += gain[seat][place];
                    told.by_seat[seat][place] += gain[seat][place];
                }
            }
        }
        self.pieces = pieces;

        // What was spent, and on what.
        for seat in 0..ARENA_SEATS {
            let (was, is) = (self.purse[seat], purses[seat]);
            if !(alive[seat] && self.alive[seat]) {
                continue;
            }
            let spent: [u32; 5] = std::array::from_fn(|item| u32::from(was[item].saturating_sub(is[item])));
            if spent.iter().all(|spent| *spent == 0) {
                continue;
            }
            for (place, item) in DEAR.into_iter().enumerate() {
                told.spent[place] += spent[item.index()];
                told.by_seat[seat][2 + place] += spent[item.index()];
            }
            let team = usize::from(arena_team(seat)) % ARENA_TEAMS;
            let (old, new) = (self.teams[team], game.outfits.teams[team]);
            if spent[Item::Sapphire.index()] > 0 {
                let steps = [
                    new.forge.saturating_sub(old.forge),
                    u8::from(new.swords && !old.swords),
                    new.shields.saturating_sub(old.shields),
                    u8::from(new.heal_pool && !old.heal_pool),
                    new.traps.saturating_sub(old.traps),
                    new.build_speed.saturating_sub(old.build_speed),
                    new.laser.saturating_sub(old.laser),
                    new.fortify.saturating_sub(old.fortify),
                ];
                for (place, step) in steps.into_iter().enumerate() {
                    told.bought[place] += u32::from(step);
                }
            }
            let (old, new) = (self.kit[seat], game.outfits.kit(seat));
            if spent[Item::Amethyst.index()] > 0 {
                told.bought[8] += u32::from(new.sword == 3 && old.sword < 3);
                told.bought[9] += u32::from(new.shield == 3 && old.shield < 3);
                told.bought[10] += u32::from(new.compass && !old.compass);
                for (place, kind) in AMETHYST_KINDS.into_iter().enumerate() {
                    told.bought[11 + place] += u32::from(new.held(kind).saturating_sub(old.held(kind)));
                }
            }
            // The stall's things, by what it takes (skulls since later on
            // 2026-12-15, `black::skulls::SKULLS`; amethyst until then).
            let stall_takes = if roundtown_net::bridge_wars::black::skulls::SKULLS { Item::Skull } else { Item::Amethyst };
            if spent[stall_takes.index()] > 0 {
                for (place, kind) in Utility::BLACK.into_iter().enumerate() {
                    let more = u32::from(new.held(kind).saturating_sub(old.held(kind)));
                    told.bought[FIRST_BLACK + place] += more;
                    if more > 0 {
                        told.stall_buyers[seat] = true;
                        if told.buyer_ran[seat].is_none() {
                            told.buyer_ran[seat] = game.squad.bot(seat).map(|bot| bot.role() == Role::Runner);
                        }
                    }
                }
            }
            // One thing a frame at the most, at whichever stand it is at.
            if let Some((_, _, count)) = &mut self.visit[seat] {
                *count += 1;
            }
        }

        // Stays at the stands.
        for seat in 0..ARENA_SEATS {
            let here = game.at[seat].xz();
            let at = if alive[seat] {
                [&layout.shops[..], &layout.upgrade_shops[..], std::slice::from_ref(&layout.black_market)]
                    .into_iter()
                    .enumerate()
                    .find_map(|(kind, stands)| stands.iter().position(|stand| stand.distance(here) < AT_A_STAND).map(|which| (kind, which)))
            } else {
                None
            };
            let on = self.visit[seat].map(|(kind, which, _)| (kind, which));
            if on != at {
                if let Some((kind, _, count)) = self.visit[seat].take() {
                    told.visits[kind][(count as usize).min(3)] += 1;
                }
                self.visit[seat] = at.map(|(kind, which)| (kind, which, 0));
            }
        }

        // Holding the price of something: sapphire, the next step of an
        // upgrade the team lacks; amethyst, the Aura Sword without one, or
        // one of the stall's four with room for it.
        for seat in 0..ARENA_SEATS {
            let purse = purses[seat];
            let kit = game.outfits.kit(seat);
            let team = game.outfits.team(seat);
            let anchor = game.anchors[usize::from(arena_team(seat)) % ARENA_TEAMS] > 0.0;
            let upgrades = [Ware::Forge, Ware::StrongerSwords, Ware::BetterShields, Ware::HealPool, Ware::Trap, Ware::BuildSpeed, Ware::AnchorLaser, Ware::FortifyAnchor];
            let can = |ware: Ware| price(ware, &kit, &team).is_some_and(|(item, cost)| purse[item.index()] >= cost);
            let holds = [
                alive[seat] && upgrades.into_iter().filter(|ware| anchor || !for_the_anchor(*ware)).any(can),
                alive[seat]
                    && (can(Ware::Sword(3))
                        || game.outfits.stock.is_some_and(|stock| stock.iter().any(|kind| can(Ware::Utility(*kind))))),
            ];
            for (place, holds) in holds.into_iter().enumerate() {
                let spent = alive[seat] && self.alive[seat] && purse[DEAR[place].index()] < self.purse[seat][DEAR[place].index()];
                let died = self.alive[seat] && !alive[seat];
                match self.holding[seat][place] {
                    Some(since) if spent || died || !holds => {
                        told.spells[place].push(now - since);
                        told.spell_ends[place][if spent { 0 } else if died { 1 } else { 2 }] += 1;
                        self.holding[seat][place] = (holds && !died).then_some(now);
                    }
                    None if holds => self.holding[seat][place] = Some(now),
                    _ => {}
                }
            }
        }

        // Deaths, and what was held as each came.
        for seat in 0..ARENA_SEATS {
            if self.alive[seat] && !alive[seat] {
                told.deaths += 1;
                for (place, item) in DEAR.into_iter().enumerate() {
                    told.held_at_death[place] += u32::from(self.purse[seat][item.index()]);
                }
            }
        }

        self.purse = purses;
        self.alive = alive;
        self.kit = std::array::from_fn(|seat| game.outfits.kit(seat));
        self.teams = game.outfits.teams;
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        told.over = game.elapsed;
        for seat in 0..ARENA_SEATS {
            for (place, item) in DEAR.into_iter().enumerate() {
                told.held_at_end[place] += u32::from(game.purses.get(seat).map_or(0, |purse| purse[item.index()]));
            }
            if let Some((kind, _, count)) = self.visit[seat].take() {
                told.visits[kind][(count as usize).min(3)] += 1;
            }
        }
        let stall = game.squad.stall_tally();
        told.stall = [stall.cut_off, stall.near, stall.out, stall.further, stall.reserved, stall.again];
        let brain = game.squad.purse_tally();
        told.brain = Some(BrainCounts {
            visits: brain.visits,
            visits_bought: brain.visits_bought,
            things: brain.things,
            rich_visits: brain.rich_visits,
            rich_bought_two: brain.rich_bought_two,
            spells: brain.spells,
            spell_tenths: brain.spell_tenths,
            spells_bought: brain.spells_bought,
            spells_died: brain.spells_died,
        });
    }
}

/// Says what came of it over `games`.
pub(super) fn tell(games: &[&Told]) {
    if games.is_empty() {
        return;
    }
    let count = games.len() as f32;
    let per = |sum: u32| sum as f32 / count;
    for (place, name) in ["sapphire", "amethyst"].into_iter().enumerate() {
        let got: [u32; 4] = std::array::from_fn(|source| games.iter().map(|told| told.got[place][source]).sum());
        let all: u32 = got.iter().sum();
        let spent: u32 = games.iter().map(|told| told.spent[place]).sum();
        let death: u32 = games.iter().map(|told| told.held_at_death[place]).sum();
        let end: u32 = games.iter().map(|told| told.held_at_end[place]).sum();
        let deaths: u32 = games.iter().map(|told| told.deaths).sum();
        println!(
            "purse: {name} a game: got {:.1} (pad {:.1}, ground {:.1}, kill {:.1}, given {:.1}); spent {:.1}, {:.0}% of what came; held at death {:.1} ({:.2} a death of {:.1}), at the end {:.1}",
            per(all),
            per(got[0]),
            per(got[1]),
            per(got[2]),
            per(got[3]),
            per(spent),
            100.0 * spent as f32 / all.max(1) as f32,
            per(death),
            death as f32 / deaths.max(1) as f32,
            per(deaths),
            per(end),
        );
    }
    let bought: [u32; 26] = std::array::from_fn(|place| games.iter().map(|told| told.bought[place]).sum());
    let line = |range: std::ops::Range<usize>| {
        range.filter(|place| bought[*place] > 0).map(|place| format!("{} {:.2}", WARES[place], per(bought[place]))).collect::<Vec<_>>().join(", ")
    };
    println!("purse: upgrades a game: {} (steps {:.2})", line(0..8), per(bought[..8].iter().sum()));
    println!("purse: amethyst at the red stand a game: {}", line(8..FIRST_BLACK));
    let stall: u32 = bought[FIRST_BLACK..].iter().sum();
    let buyers: u32 = games.iter().map(|told| told.stall_buyers.iter().filter(|bought| **bought).count() as u32).sum();
    let games_bought = games.iter().filter(|told| told.bought[FIRST_BLACK..].iter().any(|n| *n > 0)).count();
    let of = |each: fn(&Told) -> [Option<bool>; ARENA_SEATS], ran: bool| {
        per(games.iter().map(|told| each(told).iter().filter(|seat| **seat == Some(ran)).count() as u32).sum())
    };
    println!(
        "purse: of the eight a game, bought at the stall: {:.2} runners, {:.2} keepers; ever held two amethyst: {:.2} runners, {:.2} keepers",
        of(|told| told.buyer_ran, true),
        of(|told| told.buyer_ran, false),
        of(|told| told.held_two, true),
        of(|told| told.held_two, false),
    );
    println!(
        "purse: stall a game: {:.2} things by {:.2} of the eight; something bought there in {games_bought} games of {}; {}",
        per(stall),
        per(buyers),
        games.len(),
        line(FIRST_BLACK..26)
    );
    let mut each = Vec::new();
    for place in 0..9 {
        let sold = games.iter().filter(|told| told.stock[place]).count();
        let had = games.iter().filter(|told| told.stock[place] && told.bought[FIRST_BLACK + place] > 0).count();
        if sold > 0 {
            each.push(format!("{} {had}/{sold} ({:.0}%)", WARES[FIRST_BLACK + place], 100.0 * had as f32 / sold as f32));
        }
    }
    println!("purse: stall, games its four had each in that it was bought in: {}", each.join(", "));
    for (kind, name) in ["red", "blue", "black"].into_iter().enumerate() {
        let visits: [u32; 4] = std::array::from_fn(|many| games.iter().map(|told| told.visits[kind][many]).sum());
        let buying: u32 = visits[1..].iter().sum();
        println!(
            "purse: stays at a {name} stand a game: {:.1}; bought nothing {:.1}, one {:.1}, two {:.1}, three or more {:.1}; of those that bought, {:.0}% two or more",
            per(visits.iter().sum()),
            per(visits[0]),
            per(visits[1]),
            per(visits[2]),
            per(visits[3]),
            100.0 * (visits[2] + visits[3]) as f32 / buying.max(1) as f32,
        );
    }
    for (place, name) in ["sapphire", "amethyst"].into_iter().enumerate() {
        let mut spells: Vec<f32> = games.iter().flat_map(|told| told.spells[place].iter().copied()).collect();
        spells.sort_by(f32::total_cmp);
        let ends: [u32; 3] = std::array::from_fn(|end| games.iter().map(|told| told.spell_ends[place][end]).sum());
        let mean = spells.iter().sum::<f32>() / spells.len().max(1) as f32;
        let at = |share: f32| spells.get(((spells.len() as f32 * share) as usize).min(spells.len().saturating_sub(1))).copied().unwrap_or(0.0);
        println!(
            "purse: holding the price of something in {name}: {:.1} spells a game, {mean:.1} s on average, half under {:.1} s, a tenth over {:.1} s; ended spent {}, died {}, neither {}",
            per(spells.len() as u32),
            at(0.5),
            at(0.9),
            ends[0],
            ends[1],
            ends[2],
        );
    }
    let brain: Vec<BrainCounts> = games.iter().filter_map(|told| told.brain).collect();
    let sum = |each: fn(&BrainCounts) -> u32| brain.iter().map(each).sum::<u32>();
    let (rich, two) = (sum(|b| b.rich_visits), sum(|b| b.rich_bought_two));
    let spells = sum(|b| b.spells);
    println!(
        "purse: brain: stays {:.1} a game (red {:.1}, blue {:.1}, black {:.1}), {:.1} buying, {:.1} things; with a purse for two or more {:.1} a game, of which {:.0}% bought two or more",
        per(sum(|b| b.visits.iter().sum())),
        per(sum(|b| b.visits[0])),
        per(sum(|b| b.visits[1])),
        per(sum(|b| b.visits[2])),
        per(sum(|b| b.visits_bought)),
        per(sum(|b| b.things)),
        per(rich),
        100.0 * two as f32 / rich.max(1) as f32,
    );
    println!(
        "purse: brain: holding the price of something on its list in sapphire or amethyst: {:.1} spells a game, {:.1} s on average; {:.0}% ended in buying, {:.0}% in death",
        per(spells),
        sum(|b| b.spell_tenths) as f32 / 10.0 / spells.max(1) as f32,
        100.0 * sum(|b| b.spells_bought) as f32 / spells.max(1) as f32,
        100.0 * sum(|b| b.spells_died) as f32 / spells.max(1) as f32,
    );
    let stall = |at: usize| per(games.iter().map(|told| told.stall[at]).sum());
    println!(
        "purse: brain: thinks able to pay at the stall a game: cut off {:.0}, near {:.0}, out for amethyst {:.0}, from further {:.0}; keeping amethyst for it {:.0}; thought again {:.2}",
        stall(0),
        stall(1),
        stall(2),
        stall(3),
        stall(4),
        stall(5),
    );
    // By how well each played: what came and what went, sapphire and
    // amethyst together, a seat a game.
    let mut bands = [[0u32; 5]; 3];
    for told in games {
        for seat in 0..ARENA_SEATS {
            let band = if told.competence[seat] < 0.34 { 0 } else if told.competence[seat] < 0.67 { 1 } else { 2 };
            bands[band][0] += 1;
            for (into, from) in bands[band][1..].iter_mut().zip(told.by_seat[seat]) {
                *into += from;
            }
        }
    }
    let banded: Vec<String> = ["low", "middling", "high"]
        .into_iter()
        .zip(bands)
        .filter(|(_, band)| band[0] > 0)
        .map(|(name, band)| {
            let seats = band[0] as f32;
            format!("{name} ({}): got {:.1}/{:.1}, spent {:.1}/{:.1}", band[0], band[1] as f32 / seats, band[2] as f32 / seats, band[3] as f32 / seats, band[4] as f32 / seats)
        })
        .collect();
    println!("purse: by level, a seat a game, sapphire/amethyst: {}", banded.join("; "));
}

/// The whole-flow tests: a game with the computer in [`BOT`] alone and a
/// person in every other seat, standing where they arrive, so that what
/// the bot does is its own brain's doing.
mod flow {
    use super::*;

    const BOT: usize = 1;
    const FRAME: f32 = 1.0 / 30.0;

    fn alone(seed: u64, map: ArenaMap) -> Game {
        let mut game = Game::new(4, Entity::PLACEHOLDER, seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), map);
        for seat in (0..ARENA_SEATS).filter(|seat| *seat != BOT) {
            game.put(seat, Entity::from_bits(seat as u64 + 1), person(seat as u64 + 1), false);
        }
        fill_with_bots(&mut game);
        for seat in 0..ARENA_SEATS {
            game.stand(seat);
        }
        game.events.clear();
        game.stage = ArenaStage::Playing;
        game.left = PLAY_SECS;
        game
    }

    /// Plays `game` on for `secs`, everyone else put back where they
    /// arrived as they stand again, calling `each` every frame.
    fn run(game: &mut Game, secs: f32, mut each: impl FnMut(&Game)) {
        let stands = game.at.clone();
        let from = game.elapsed;
        while game.playing() && game.elapsed < from + secs {
            game.step(FRAME);
            for event in std::mem::take(&mut game.events) {
                if let Event::Land(seat) = event
                    && seat != BOT
                {
                    game.at[seat] = stands[seat];
                }
            }
            each(game);
        }
    }

    /// What the team's upgrades come to, step by step.
    fn steps(game: &Game) -> u32 {
        let team = game.outfits.team(BOT);
        u32::from(team.forge)
            + u32::from(team.swords)
            + u32::from(team.shields)
            + u32::from(team.heal_pool)
            + u32::from(team.traps)
            + u32::from(team.build_speed)
            + u32::from(team.laser)
    }

    /// Sapphire taken off someone of another team the bot knocked off the
    /// world (as [`Game::hand_spoils`] hands it) is spent before long, on
    /// both maps, several of the team's upgrades at the one visit (Hajun,
    /// 2026-12-14: "use the sapphire/amethyst they get, even if its from a
    /// kill ... they could buy multiple if they have enough"). (On its own
    /// island, by its stands, it goes at once, as it always did: how long
    /// one away from them holds off is `purse`'s unit tests'.)
    #[test]
    fn sapphire_from_a_kill_is_spent_before_long_several_things_at_a_visit() {
        for map in [ArenaMap::Town, ArenaMap::Mars] {
            let mut spent_at = Vec::new();
            let mut at_once = Vec::new();
            for seed in 1..=10u64 {
                let mut game = alone(seed, map);
                game.purses[0][Item::Sapphire.index()] = 12;
                game.hand_spoils(0, BOT);
                assert_eq!(game.purses[BOT][Item::Sapphire.index()], 12, "{map:?} seed {seed}: the kill's sapphire");
                let mut first = None;
                let mut most = 0;
                let mut this_visit = 0;
                let mut last = steps(&game);
                let stand = game.layout().upgrade_shops[usize::from(arena_team(BOT))];
                run(&mut game, 120.0, |game| {
                    let now = steps(game);
                    let near = game.at[BOT].xz().distance(stand) < 6.0;
                    if now > last {
                        first.get_or_insert(game.elapsed);
                        this_visit += now - last;
                        most = most.max(this_visit);
                    }
                    if !near {
                        this_visit = 0;
                    }
                    last = now;
                });
                let left = game.purses[BOT][Item::Sapphire.index()];
                println!("{map:?} seed {seed}: first bought at {first:?}, {most} at one visit, {left} sapphire left");
                if let Some(first) = first {
                    spent_at.push(first);
                    at_once.push(most);
                }
                assert!(left < 12, "{map:?} seed {seed}: none of the kill's sapphire spent in two minutes");
            }
            assert!(spent_at.len() >= 9, "{map:?}: {spent_at:?}");
            assert!(at_once.iter().filter(|most| **most >= 2).count() >= 7, "{map:?}: bought at one visit {at_once:?}");
        }
    }

    /// A bot with the amethyst for what it means to buy at the stall, out on
    /// the middle, goes and buys it there, on both maps (Hajun, 2026-12-14: "and also make them buy black market
    /// items (right now they rarely do)").
    #[test]
    fn a_bot_with_what_the_stall_takes_goes_and_buys_there() {
        for map in [ArenaMap::Town, ArenaMap::Mars] {
            let mut bought = Vec::new();
            for seed in 1..=10u64 {
                let mut game = alone(seed, map);
                game.outfits.stock = Some(roundtown_net::bridge_wars::black::Stock::of(&[Utility::Slam, Utility::Dart, Utility::Knight, Utility::Grip]));
                game.outfits.kits[BOT].sword = 3;
                // (What the stall is paid in: skulls since 2026-12-15, ten
                // halves of one; amethyst with `black::skulls::SKULLS` off.)
                let paid_in = if roundtown_net::bridge_wars::black::skulls::SKULLS { Item::Skull } else { Item::Amethyst };
                game.purses[BOT][paid_in.index()] = 10;
                // Stood on the stall's land as far from it as there is,
                // up to 30 m (on the town's map the island in the void is
                // small: a few metres; on Mars the dome's floor), with a way
                // to it, as on its way back from the amethyst there.
                let stall = game.layout().black_market;
                let stand = game.nav.grid().nearest_clear(stall, 3.5).expect("somewhere to stand at the stall");
                let from = (4..30)
                    .rev()
                    .flat_map(|away| (0..48).map(move |turn| (away, turn)))
                    .map(|(away, turn)| stall + Vec2::from_angle(turn as f32 * std::f32::consts::TAU / 48.0) * away as f32)
                    .find(|at| game.nav.walkable_at(*at) && game.nav.connected(*at, stand))
                    .unwrap_or_else(|| panic!("{map:?}: nowhere on the middle with a way to the stall"));
                let ground = game.nav.ground(from).expect("ground");
                let at = Vec3::new(from.x, ground, from.y);
                game.at[BOT] = at;
                game.squad.stand(BOT, at, 0.0, game.elapsed);
                let mut when = None;
                run(&mut game, 90.0, |game| {
                    let kit = game.outfits.kit(BOT);
                    if when.is_none() && Utility::BLACK.iter().any(|kind| kit.held(*kind) > 0) {
                        when = Some(game.elapsed);
                    }
                });
                println!("{map:?} seed {seed}: from {:.1} m, bought at the stall at {when:?}", from.distance(stand));
                if let Some(when) = when {
                    bought.push(when);
                }
            }
            assert!(bought.len() >= 6, "{map:?}: {bought:?}");
        }
    }
}
